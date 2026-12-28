"""Store submission regressions. All packages/API fixtures are original synthetic data.

No network, Microsoft credentials, package signing or publication is used.
"""

import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import urllib.error
import zipfile

SPEC = importlib.util.spec_from_file_location("ms_submit", Path(__file__).parent / "store/ms-submit.py")
store = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(store)
SAS = "https://teststore.blob.core.windows.net/incoming/packages.zip?sig=private-sas"
ENV = {"TEXT3_MS_TENANT_ID": "tenant", "TEXT3_MS_CLIENT_ID": "client", "TEXT3_MS_CLIENT_SECRET": "private-secret"}


class StoreSubmissionTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.paths = [self.package("x64"), self.package("arm64")]
        self.items = store.packages(self.paths, "0.2.5")
        self.app = {"packageIdentityName": "Text3.Test", "publisherName": "CN=Test",
                    "lastPublishedApplicationSubmission": {"id": "10"}}
        self.draft = {"id": "11", "fileUploadUrl": SAS, "status": "PendingCommit",
                      "applicationPackages": [{"fileName": "old.msix", "version": "0.2.4.0", "fileStatus": "Uploaded"}],
                      "listings": {"fi-fi": {"title": "Synthetic title", "images": [{"id": "image-1"}]}},
                      "pricing": {"priceId": "Free"}, "allowTargetFutureDeviceFamilies": {"Windows.Desktop": True},
                      "targetPublishMode": "SpecificDate", "targetPublishDate": "2027-01-01T00:00:00Z"}

    def package(self, architecture, version="0.2.5.0", publisher="CN=Test"):
        path = self.directory / f"text3-{architecture}.msix"
        manifest = (f'<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10">'
                    f'<Identity Name="Text3.Test" Publisher="{publisher}" Version="{version}" '
                    f'ProcessorArchitecture="{architecture}"/></Package>')
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("AppxManifest.xml", manifest)
            archive.writestr("text3.exe", b"synthetic package payload")
        return path

    def client(self, statuses=("CommitStarted", "PreProcessing")):
        client = mock.Mock()
        client.api.side_effect = [self.app, {"applicationPackages": self.draft["applicationPackages"], "pricing": {"priceId": "Free"}},
                                  copy.deepcopy(self.draft), {}, {}, *({"status": value} for value in statuses)]
        return client

    def test_submit_preserves_metadata_uploads_exact_packages_then_commits(self):
        client = self.client()
        original = copy.deepcopy(self.draft)

        def upload(url, archive):
            self.assertEqual(url, SAS)
            with zipfile.ZipFile(archive) as content:
                self.assertEqual(set(content.namelist()), {path.name for path in self.paths})
                for path in self.paths:
                    self.assertEqual(content.read(path.name), path.read_bytes())
        client.upload.side_effect = upload
        with mock.patch.object(store.time, "sleep") as sleep, contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(store.submit(client, "app", self.items), "PreProcessing")
        update = client.api.call_args_list[3].args[2]
        for field in ("listings", "pricing", "allowTargetFutureDeviceFamilies"):
            self.assertEqual(update[field], self.draft[field])
        self.assertEqual(update["targetPublishMode"], "Immediate")
        self.assertEqual(update["applicationPackages"][0]["fileStatus"], "PendingDelete")
        self.assertEqual([item["fileName"] for item in update["applicationPackages"][1:]], [path.name for path in self.paths])
        self.assertTrue(all(item["minimumSystemRam"] == "None" and item["minimumDirectXVersion"] == "None"
                            for item in update["applicationPackages"][1:]))
        self.assertNotIn("fileUploadUrl", update)
        self.assertEqual(self.draft, original)
        self.assertEqual([call[0] for call in client.method_calls], ["api"] * 4 + ["upload", "api", "api", "api"])
        self.assertNotIn("private-sas", output.getvalue())
        sleep.assert_called_once_with(10)

    def test_price_the_api_cannot_keep_stops_before_any_change(self):
        for pricing in ({"priceId": "Base"}, {"priceId": None}, {"priceId": ""}, {}, None):
            with self.subTest(pricing=pricing):
                client = mock.Mock()
                client.api.side_effect = [self.app, {"applicationPackages": self.draft["applicationPackages"],
                                                     "pricing": pricing}]
                with self.assertRaises(store.PriceError):
                    store.submit(client, "app", self.items)
                self.assertEqual({call.args[0] for call in client.api.call_args_list}, {"GET"})
                client.upload.assert_not_called()
        client = self.client()
        calls = list(client.api.side_effect)
        calls[2]["pricing"] = {}
        client.api.side_effect = calls
        with self.assertRaisesRegex(store.StoreError, "Draft 11 ") as raised, contextlib.redirect_stdout(io.StringIO()):
            store.submit(client, "app", self.items)
        self.assertNotIsInstance(raised.exception, store.PriceError)
        self.assertNotIn("PUT", [call.args[0] for call in client.api.call_args_list])

    def test_only_a_price_stop_has_its_own_exit_code(self):
        for error, code in ((store.PriceError("x"), 3), (store.StoreError("x"), 1), (OSError("x"), 1)):
            with mock.patch.object(store, "packages"), mock.patch.object(store, "Client"), \
                    mock.patch.object(store, "submit", side_effect=error), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(store.main(["a.msix"]), code)

    def test_hold_sets_manual_publication(self):
        client = self.client(("PendingPublication",))
        with contextlib.redirect_stdout(io.StringIO()):
            store.submit(client, "app", self.items, hold_publish=True)
        self.assertEqual(client.api.call_args_list[3].args[2]["targetPublishMode"], "Manual")

    def test_pending_draft_or_missing_first_publication_never_mutates(self):
        for app in ({**self.app, "pendingApplicationSubmission": {"id": "pending"}},
                    {"packageIdentityName": "Text3.Test", "publisherName": "CN=Test"}):
            client = mock.Mock()
            client.api.return_value = app
            with self.assertRaises(store.StoreError):
                store.submit(client, "app", self.items)
            client.api.assert_called_once_with("GET", "applications/app")
            client.upload.assert_not_called()

    def test_resume_finishes_the_named_draft_without_creating_one(self):
        client = self.client()
        calls = list(client.api.side_effect)
        app = {**self.app, "pendingApplicationSubmission": {"id": "11"}}
        client.api.side_effect = [app, {"status": "PendingCommit"}, *calls[1:]]
        with mock.patch.object(store.time, "sleep"), contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(store.submit(client, "app", self.items, resume="11"), "PreProcessing")
        self.assertEqual([call.args[:2] for call in client.api.call_args_list[:6]], [
            ("GET", "applications/app"), ("GET", "applications/app/submissions/11/status"),
            ("GET", "applications/app/submissions/10"), ("GET", "applications/app/submissions/11"),
            ("PUT", "applications/app/submissions/11"), ("POST", "applications/app/submissions/11/commit")])
        self.assertIn("Resumed submission 11", output.getvalue())

    def test_resume_refuses_any_other_state_without_changes(self):
        draft = {**self.draft, "applicationPackages": [*self.draft["applicationPackages"],
                                                      {"fileName": "new.msix", "fileStatus": "PendingUpload"}]}
        old = {"applicationPackages": self.draft["applicationPackages"], "pricing": {"priceId": "Free"}}
        pending = {**self.app, "pendingApplicationSubmission": {"id": "11"}}
        for replies in ([self.app], [{**self.app, "pendingApplicationSubmission": {"id": "12"}}],
                        [pending, {"status": "Certification"}],
                        [pending, {"status": "PendingCommit"}, old, {**self.draft, "id": "12"}],
                        [pending, {"status": "PendingCommit"}, old, draft]):
            client = mock.Mock()
            client.api.side_effect = replies
            with self.assertRaises(store.StoreError):
                store.submit(client, "app", self.items, resume="11")
            self.assertEqual({call.args[0] for call in client.api.call_args_list}, {"GET"})
            client.upload.assert_not_called()

    def test_api_refusal_says_why_without_secrets(self):
        client = store.Client(ENV)
        client.token = "private-token"
        body = json.dumps({"code": "InvalidParameterValue", "target": "listings", "data": "private-data",
                           "message": f"Bad value\nprivate-secret private-token {SAS} " + "A" * 80}).encode()
        error = urllib.error.HTTPError(store.API, 400, "", {}, io.BytesIO(body))
        with mock.patch.object(client.opener, "open", side_effect=error), self.assertRaises(store.StoreError) as raised:
            client.request("PUT", store.API + "applications/app/submissions/11")
        text = str(raised.exception)
        self.assertIn("HTTP 400 (code: InvalidParameterValue; target: listings; message: Bad value ", text)
        for hidden in ("private", "sig=", "A" * 60, "\n"):
            self.assertNotIn(hidden, text)
        for body in (b"private-secret", b"[1]", b'{"message": {"private": 1}}'):
            self.assertEqual(store.refusal(body), "")

    def test_identity_and_non_increasing_version_refused_before_create(self):
        for field, value in (("publisherName", "CN=Other"), ("packageIdentityName", "Other"), ("version", "0.2.5.0"), ("version", "1.0.0.0")):
            with self.subTest(field=field, value=value):
                app = copy.deepcopy(self.app)
                prior = copy.deepcopy(self.draft["applicationPackages"])
                if field == "version":
                    prior[0][field] = value
                else:
                    app[field] = value
                client = mock.Mock()
                client.api.side_effect = [app, {"applicationPackages": prior}]
                with self.assertRaises(store.StoreError):
                    store.submit(client, "app", self.items)
                self.assertTrue(all(call.args[0] == "GET" for call in client.api.call_args_list))

    def test_upload_failure_never_commits_or_deletes(self):
        client = self.client()
        client.upload.side_effect = store.StoreError("upload failed")
        with contextlib.redirect_stdout(io.StringIO()), self.assertRaises(store.StoreError):
            store.submit(client, "app", self.items)
        self.assertEqual(len(client.api.call_args_list), 4)
        self.assertFalse(any(call.args[0] == "DELETE" for call in client.api.call_args_list))

    def test_failed_or_unknown_status_is_safe_and_timeout_is_bounded(self):
        for status in [*store.FAILED, "untrusted-private-sas", [], {}]:
            client = mock.Mock()
            client.api.return_value = {"status": status, "statusDetails": "private-secret"}
            with self.assertRaises(store.StoreError) as error:
                store.poll(client, "app", "11")
            self.assertNotIn("private", str(error.exception))
        client.api.return_value = {"status": "CommitStarted"}
        with mock.patch.object(store.time, "sleep") as sleep, self.assertRaisesRegex(store.StoreError, "poll-only 11"):
            store.poll(client, "app", "11", attempts=3, interval=1)
        self.assertEqual(sleep.call_count, 2)

    def test_rejects_bad_package_sets_and_release_mismatch(self):
        for paths, expected in ((self.paths[:1], None), ([self.paths[0]] * 2, None), (self.paths, "0.2.6")):
            with self.assertRaises(store.StoreError):
                store.packages(paths, expected)
        self.package("arm64", version="0.2.6.0")
        with self.assertRaisesRegex(store.StoreError, "versions must match"):
            store.packages(self.paths)
        self.package("arm64", publisher="CN=Other")
        with self.assertRaisesRegex(store.StoreError, "identities"):
            store.packages(self.paths)

    def test_bounded_manifest_and_untrusted_xml(self):
        for manifest in (b"x" * (1024 * 1024 + 1), b'<!DOCTYPE Package [<!ENTITY x "a">]><Package/>'):
            with zipfile.ZipFile(self.paths[0], "w") as archive:
                archive.writestr("AppxManifest.xml", manifest)
            with self.assertRaises(store.StoreError):
                store.packages(self.paths)

    def test_auth_encoding_refresh_and_separate_upload_credentials(self):
        client = store.Client(ENV)
        with mock.patch.object(client, "request", side_effect=[{"access_token": "private-token"}, {}, {}, {"access_token": "new-token"}, {}]) as request:
            client.api("GET", "applications/app")
            client.api("GET", "applications/app")
            client.expires = 0
            client.api("GET", "applications/app")
        calls = request.call_args_list
        self.assertEqual(len(calls), 5)
        self.assertIn(b"resource=https%3A%2F%2Fmanage.devcenter.microsoft.com", calls[0].args[2])
        self.assertEqual(calls[-1].args[3]["Authorization"], "Bearer new-token")
        with mock.patch.object(client, "request") as request:
            client.upload(SAS, self.paths[0])
        headers = request.call_args.args[3]
        self.assertNotIn("Authorization", headers)
        self.assertEqual(headers["Content-Length"], str(self.paths[0].stat().st_size))
        self.assertEqual(headers["x-ms-blob-type"], "BlockBlob")
        self.assertTrue(hasattr(request.call_args.args[2], "read"))

    def test_rejects_upload_redirects_and_untrusted_hosts(self):
        client = store.Client(ENV)
        for url in (SAS.replace("https:", "http:"), SAS.replace(".net/", ".net.evil/"),
                    SAS.replace("teststore.", "teststore@"), SAS.replace("?sig=private-sas", ""),
                    SAS.replace(".net/", ".net:443/")):
            with mock.patch.object(client, "request") as request, self.assertRaises(store.StoreError):
                client.upload(url, self.paths[0])
            request.assert_not_called()
        with self.assertRaises(store.StoreError):
            store.NoRedirect().redirect_request(None, None, 302, "private-secret", {}, SAS)

    def test_network_and_json_errors_do_not_expose_secrets(self):
        client = store.Client(ENV)
        for error in (urllib.error.HTTPError(SAS, 403, "private-secret", {}, io.BytesIO(b"private-secret")),
                      urllib.error.URLError(SAS), OSError("private-secret")):
            with mock.patch.object(client.opener, "open", side_effect=error), self.assertRaises(store.StoreError) as raised:
                client.request("GET", SAS)
            self.assertNotIn("private", str(raised.exception))
        for body in (b"private-secret", json.dumps(["private-secret"]).encode(), b"x" * (store.MAX_JSON + 1)):
            response = mock.MagicMock()
            response.__enter__.return_value.read.return_value = body
            with mock.patch.object(client.opener, "open", return_value=response), self.assertRaises(store.StoreError) as raised:
                client.request("GET", SAS)
            self.assertNotIn("private", str(raised.exception))

    def test_poll_only_never_submits_and_missing_credentials_fail_closed(self):
        client = mock.Mock()
        client.api.return_value = {"status": "Published"}
        with mock.patch.object(store, "Client", return_value=client), contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(store.main(["--poll-only", "11"]), 0)
        client.api.assert_called_once_with("GET", "applications/9PN9HLX007P7/submissions/11/status")
        with self.assertRaises(store.StoreError):
            store.Client({})


if __name__ == "__main__":
    unittest.main()
