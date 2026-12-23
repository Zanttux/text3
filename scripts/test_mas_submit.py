"""Original synthetic Apple API fixtures; no real keys or network access."""

import base64
import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import Mock, patch
import urllib.error

SPEC = importlib.util.spec_from_file_location("mas_submit", Path(__file__).parent / "store/mas-submit.py")
mas = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(mas)


def row(row_id, **attrs):
    return {"id": row_id, "attributes": attrs}


def item(version="version"):
    return {"id": "item", "relationships": {"appStoreVersion": mas.link("appStoreVersions", version)}}


class FakeApi:
    def __init__(self):
        self.writes = []
        self.app = row("app", bundleId=mas.BUNDLE_ID, primaryLocale="en-US")
        self.version = row("version", platform="MAC_OS", versionString="0.2.5",
                           appStoreState="PREPARE_FOR_SUBMISSION", releaseType="AFTER_APPROVAL")
        self.build = row("build", processingState="VALID", expired=False,
                         uploadedDate="2026-12-01T10:00:00Z")
        self.lists = {
            "/v1/apps": [self.app], "/v1/apps/app/appStoreVersions": [self.version],
            "/v1/apps/app/reviewSubmissions": [],
            "/v1/preReleaseVersions": [row("train", platform="MAC_OS", version="0.2.5")],
            "/v1/builds": [self.build],
            "/v1/apps/app/appInfos": [row("info", appStoreState="PREPARE_FOR_SUBMISSION")],
            "/v1/appInfos/info/appInfoLocalizations": [row("privacy", locale="en-US", privacyPolicyUrl="https://example.test/privacy")],
            "/v1/appPriceSchedules/price/manualPrices": [row("price-row", startDate=None, endDate=None)],
            "/v2/appAvailabilities/availability/territoryAvailabilities": [row("territory", available=True)],
            "/v1/appStoreVersions/version/appStoreVersionLocalizations": [row("locale", locale="en-US")],
            "/v1/appStoreVersionLocalizations/locale/appScreenshotSets": [row("set", screenshotDisplayType="APP_DESKTOP")],
            "/v1/appScreenshotSets/set/appScreenshots": [row("shot", assetDeliveryState={"state": "COMPLETE"})],
            "/v1/reviewSubmissions/submission/items": [],
        }
        self.ones = {
            "/v1/apps/app/appPriceSchedule": row("price"),
            "/v1/apps/app/appAvailabilityV2": row("availability"),
            "/v1/appStoreVersions/version/appStoreReviewDetail": row("contact", **dict.fromkeys(
                ["contactFirstName", "contactLastName", "contactEmail", "contactPhone"], "PRIVATE-CONTACT")),
            "/v1/appStoreVersions/version/relationships/build": None,
            "/v1/appStoreVersions/version": self.version,
        }

    def all(self, path, **query):
        if path.endswith("/items"):
            assert query.get("include") == "appStoreVersion"
        if path == "/v1/builds":
            assert query.get("filter[app]") == "app"
            assert query.get("filter[preReleaseVersion]") == "train"
            assert query.get("filter[processingState]") == "VALID"
        return copy.deepcopy(self.lists[path])

    def one(self, path, optional=False):
        return copy.deepcopy(self.ones[path])

    def request(self, method, path, body):
        self.writes.append((method, path, body))
        if path == "/v1/appStoreVersions/version":
            self.version["attributes"].update(body["data"]["attributes"])
        elif path.endswith("/relationships/build"):
            self.ones[path] = body["data"]
        elif path == "/v1/reviewSubmissions":
            self.lists["/v1/apps/app/reviewSubmissions"] = [row("submission", platform="MAC_OS", state="READY_FOR_REVIEW")]
            return {"data": row("submission")}
        elif path == "/v1/reviewSubmissionItems":
            self.lists["/v1/reviewSubmissions/submission/items"] = [item()]
        elif path == "/v1/reviewSubmissions/submission":
            self.version["attributes"]["appStoreState"] = "WAITING_FOR_REVIEW"
        return {}


class SubmissionTests(unittest.TestCase):
    def invoke(self, api, submit=False):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            mas.run(api, "0.2.5", submit)
        self.assertNotIn("PRIVATE-CONTACT", output.getvalue())
        return output.getvalue()

    def test_dry_run_checklist_has_no_writes(self):
        api = FakeApi()
        output = self.invoke(api)
        self.assertIn("Dry run complete", output)
        self.assertIn("screenshots", output)
        self.assertEqual(api.writes, [])

    def test_submit_orders_manual_build_item_then_submit_and_rerun_stops(self):
        api = FakeApi()
        self.invoke(api, True)
        self.assertEqual([x[:2] for x in api.writes], [
            ("PATCH", "/v1/appStoreVersions/version"),
            ("PATCH", "/v1/appStoreVersions/version/relationships/build"),
            ("POST", "/v1/reviewSubmissions"), ("POST", "/v1/reviewSubmissionItems"),
            ("PATCH", "/v1/reviewSubmissions/submission")])
        self.assertEqual(api.writes[0][2]["data"]["attributes"], {"releaseType": "MANUAL"})
        self.assertEqual(api.writes[-1][2]["data"]["attributes"], {"submitted": True})
        count = len(api.writes)
        with self.assertRaises(mas.Failure):
            self.invoke(api, True)
        self.assertEqual(len(api.writes), count)

    def test_each_missing_prerequisite_stops_before_writes(self):
        cases = ["/v1/builds", "/v1/appInfos/info/appInfoLocalizations",
                 "/v1/appPriceSchedules/price/manualPrices",
                 "/v2/appAvailabilities/availability/territoryAvailabilities",
                 "/v1/appScreenshotSets/set/appScreenshots"]
        for path in cases:
            with self.subTest(path=path):
                api = FakeApi()
                api.lists[path] = []
                with self.assertRaisesRegex(mas.Failure, "checklist"):
                    self.invoke(api, True)
                self.assertEqual(api.writes, [])
        api = FakeApi()
        api.ones["/v1/appStoreVersions/version/appStoreReviewDetail"] = None
        with self.assertRaisesRegex(mas.Failure, "checklist"):
            self.invoke(api, True)
        self.assertEqual(api.writes, [])

    def test_selects_newest_valid_matching_mac_train(self):
        api = FakeApi()
        api.lists["/v1/builds"] += [
            row("new", processingState="VALID", expired=False, uploadedDate="2026-12-02T10:00:00Z"),
            row("bad", processingState="PROCESSING", expired=False, uploadedDate="2026-12-03T10:00:00Z"),
            row("expired", processingState="VALID", expired=True, uploadedDate="2026-12-04T10:00:00Z"),
            row("internal", processingState="VALID", expired=False, buildAudienceType="INTERNAL_ONLY", uploadedDate="2026-12-05T10:00:00Z")]
        self.assertEqual(mas.newest_build(api, "app", "0.2.5")["id"], "new")
        for platform, version in [("IOS", "0.2.5"), ("MAC_OS", "1.0")]:
            api.lists["/v1/preReleaseVersions"] = [row("wrong", platform=platform, version=version)]
            self.assertIsNone(mas.newest_build(api, "app", "0.2.5"))

    def test_resume_existing_item_only_submits_and_refuses_other_items(self):
        api = FakeApi()
        api.lists["/v1/apps/app/reviewSubmissions"] = [row("submission", platform="MAC_OS", state="READY_FOR_REVIEW")]
        api.lists["/v1/reviewSubmissions/submission/items"] = [item()]
        api.ones["/v1/appStoreVersions/version/relationships/build"] = {"type": "builds", "id": "build"}
        api.version["attributes"]["releaseType"] = "MANUAL"
        self.invoke(api, True)
        self.assertEqual(len(api.writes), 1)
        api.version["attributes"]["appStoreState"] = "READY_FOR_REVIEW"
        api.lists["/v1/reviewSubmissions/submission/items"].append(item("other-version"))
        api.writes.clear()
        with self.assertRaisesRegex(mas.Failure, "unrelated"):
            self.invoke(api, True)
        self.assertEqual(api.writes, [])

    def test_empty_draft_reused_without_duplicate_submission(self):
        api = FakeApi()
        api.lists["/v1/apps/app/reviewSubmissions"] = [row("submission", platform="MAC_OS", state="READY_FOR_REVIEW")]
        self.invoke(api, True)
        self.assertNotIn(("POST", "/v1/reviewSubmissions"), [x[:2] for x in api.writes])

    def test_existing_item_changed_build_stops(self):
        api = FakeApi()
        api.lists["/v1/apps/app/reviewSubmissions"] = [row("submission", platform="MAC_OS", state="READY_FOR_REVIEW")]
        api.lists["/v1/reviewSubmissions/submission/items"] = [item()]
        with self.assertRaisesRegex(mas.Failure, "differs"):
            self.invoke(api, True)
        self.assertEqual(api.writes, [])

    def test_final_recheck_refuses_concurrent_build_release_or_item_change(self):
        for changed in ("build", "release", "items"):
            with self.subTest(changed=changed):
                api = FakeApi()
                original = api.request

                def change_after_item(method, path, body):
                    result = original(method, path, body)
                    if path == "/v1/reviewSubmissionItems":
                        if changed == "build":
                            api.ones["/v1/appStoreVersions/version/relationships/build"] = {"type": "builds", "id": "other"}
                        elif changed == "release":
                            api.version["attributes"]["releaseType"] = "AFTER_APPROVAL"
                        else:
                            api.lists["/v1/reviewSubmissions/submission/items"].append(item("other"))
                    return result

                api.request = change_after_item
                with self.assertRaisesRegex(mas.Failure, "changed"):
                    self.invoke(api, True)
                self.assertNotIn(("PATCH", "/v1/reviewSubmissions/submission"), [x[:2] for x in api.writes])

    def test_lost_item_response_is_reconciled_without_duplicate_write(self):
        api = FakeApi()
        original = api.request

        def fail_after_item(method, path, body):
            result = original(method, path, body)
            if path == "/v1/reviewSubmissionItems":
                raise mas.Failure("simulated lost response")
            return result

        api.request = fail_after_item
        with self.assertRaisesRegex(mas.Failure, "lost response"):
            self.invoke(api, True)
        api.request = original
        api.writes.clear()
        self.invoke(api, True)
        self.assertEqual([x[:2] for x in api.writes], [("PATCH", "/v1/reviewSubmissions/submission")])


class TransportTests(unittest.TestCase):
    def client(self):
        client = mas.Client("TEST-BEARER")
        client.opener = Mock()
        return client

    def test_pagination_traverses_and_refuses_loop(self):
        client = self.client()
        client.request = Mock(side_effect=[{"data": [row("a")], "links": {"next": "/v1/apps?cursor=two"}}, {"data": [row("b")]}])
        self.assertEqual([x["id"] for x in client.all("/v1/apps")], ["a", "b"])
        client.request = Mock(return_value={"data": [], "links": {"next": "/v1/apps?limit=200"}})
        with self.assertRaisesRegex(mas.Failure, "loop"):
            client.all("/v1/apps")

    def test_no_writes_or_credentials_to_external_url(self):
        client = self.client()
        for path in ["https://evil.test/v1/apps", "http://api.appstoreconnect.apple.com/v1/apps", "//evil.test/v1/apps", "https://api.appstoreconnect.apple.com:443/v1/apps"]:
            with self.subTest(path=path), self.assertRaises(mas.Failure):
                client.request("GET", path)
        with self.assertRaisesRegex(mas.Failure, "Dry run"):
            client.request("POST", "/v1/apps", {})
        client.opener.open.assert_not_called()
        with self.assertRaisesRegex(mas.Failure, "redirect"):
            mas.NoRedirect().redirect_request(None, None, 302, "", {}, "https://evil.test/")

    def test_errors_redact_body_and_auth_and_never_retry(self):
        for status in (401, 403, 409, 422, 429, 500):
            client = self.client()
            client.opener.open.side_effect = urllib.error.HTTPError("SECRET-URL", status, "SECRET-MESSAGE", {}, io.BytesIO(b"TEST-BEARER PRIVATE-CONTACT"))
            with self.assertRaises(mas.ApiError) as error:
                client.request("GET", "/v1/apps")
            self.assertNotIn("SECRET", str(error.exception))
            self.assertNotIn("TEST-BEARER", str(error.exception))
            self.assertEqual(client.opener.open.call_count, 1)

    def test_response_size_json_and_deadline_limits(self):
        for data in [b"x" * (mas.MAX_BODY + 1), b"not JSON", b"[]"]:
            client = self.client()
            client.opener.open.return_value = io.BytesIO(data)
            with self.assertRaises(mas.Failure):
                client.request("GET", "/v1/apps")
        client = self.client()
        client.deadline = 0
        with self.assertRaisesRegex(mas.Failure, "budget"):
            client.request("GET", "/v1/apps")
        client.opener.open.assert_not_called()


@unittest.skipUnless(Path("/usr/bin/openssl").exists(), "requires system openssl (Mac/Linux operator tool)")
class CredentialTests(unittest.TestCase):
    def test_jwt_signature_verified_with_generated_disposable_key(self):
        key = mas.openssl(["genpkey", "-algorithm", "EC", "-pkeyopt", "ec_paramgen_curve:P-256", "-pkeyopt", "ec_param_enc:named_curve"], b"")
        jwt = mas.token("TESTKEY001", "00000000-0000-0000-0000-000000000000", key)
        header, claims, signature = jwt.split(".")
        decode = lambda value: base64.urlsafe_b64decode(value + "=" * (-len(value) % 4))
        parsed = json.loads(decode(claims))
        self.assertEqual(parsed["exp"] - parsed["iat"], 600)
        self.assertEqual(parsed["aud"], "appstoreconnect-v1")
        self.assertEqual(json.loads(decode(header))["alg"], "ES256")
        raw = decode(signature)
        self.assertEqual(len(raw), 64)
        integers = []
        for value in (raw[:32], raw[32:]):
            value = value.lstrip(b"\0") or b"\0"
            if value[0] & 128:
                value = b"\0" + value
            integers.append(b"\x02" + bytes([len(value)]) + value)
        body = b"".join(integers)
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            (directory / "pub.pem").write_bytes(mas.openssl(["pkey", "-pubout"], key))
            (directory / "sig.der").write_bytes(b"\x30" + bytes([len(body)]) + body)
            result = subprocess.run(["/usr/bin/openssl", "dgst", "-sha256", "-verify", str(directory / "pub.pem"), "-signature", str(directory / "sig.der")], input=(header + "." + claims).encode(), capture_output=True)
            self.assertEqual(result.returncode, 0)

    def test_credentials_modes_symlink_and_path_traversal(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            config = directory / "mas-api-key.json"
            key = directory / "test.p8"
            key.write_bytes(b"synthetic-key-not-for-signing")
            key.chmod(0o600)
            settings = {"key_id": "TESTKEY001", "issuer_id": "00000000-0000-0000-0000-000000000000", "private_key": "test.p8"}
            config.write_text(json.dumps(settings))
            config.chmod(0o600)
            self.assertEqual(mas.credentials(directory)[2], key.read_bytes())
            key.chmod(0o644)
            with self.assertRaises(mas.Failure):
                mas.credentials(directory)
            key.chmod(0o600)
            settings["private_key"] = "../test.p8"
            config.write_text(json.dumps(settings))
            with self.assertRaises(mas.Failure):
                mas.credentials(directory)
            config.unlink()
            config.symlink_to(key)
            with self.assertRaises(mas.Failure):
                mas.credentials(directory)

    def test_der_rejects_trailing_negative_nonminimal_or_oversized_integer(self):
        for der in [b"", b"\x30\x06\x02\x01\x80\x02\x01\x01", b"\x30\x07\x02\x02\0\x01\x02\x01\x01", b"\x30\x06\x02\x01\x01\x02\x01\x01x"]:
            with self.assertRaises(mas.Failure):
                mas.jose_signature(der)


if __name__ == "__main__":
    unittest.main()
