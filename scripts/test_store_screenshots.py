"""Screenshot upload regressions. Original synthetic API fixtures; no network or real keys."""

import contextlib
import copy
import hashlib
import importlib.util
import io
from pathlib import Path
import struct
import tempfile
import unittest
from unittest import mock
import zipfile
import zlib

SPEC = importlib.util.spec_from_file_location("store_screenshots", Path(__file__).parent / "store/screenshots.py")
shots = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(shots)
mas, ms = shots.mas, shots.ms

UPLOAD = "https://store-upload.apple.com/part?sig=private-upload"
SAS = "https://teststore.blob.core.windows.net/incoming/listing.zip?sig=private-sas"


def png(width, height, colour=2, seed=0):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, colour, 0, 0, 0))
            + chunk(b"IDAT", bytes([seed])) + chunk(b"IEND", b""))


def row(row_id, **attrs):
    return {"id": row_id, "attributes": attrs}


def complete(row_id, name, data):
    return row(row_id, fileName=name, sourceFileChecksum=hashlib.md5(data).hexdigest(),
               assetDeliveryState={"state": "COMPLETE"})


class FakeApple:
    def __init__(self, existing=("old-1", "old-2"), locales=("en-US", "fi")):
        self.writes, self.uploads = [], []
        self.state = "PREPARE_FOR_SUBMISSION"
        self.locales = list(locales)
        self.sets = {code: ["set-" + code] for code in locales}
        self.shots = {"set-" + code: [complete(f"{code}-{i}", f"{i}.png", b"old") for i in existing]
                      for code in locales}
        self.next = 0
        self.delivery = "COMPLETE"

    def all(self, path, **query):
        if path == "/v1/apps":
            return [row("app", bundleId=mas.BUNDLE_ID)]
        if path == "/v1/apps/app/appStoreVersions":
            return [row("version", platform="MAC_OS", versionString="0.2.7", appStoreState=self.state)]
        if path.endswith("/appStoreVersionLocalizations"):
            return [row("loc-" + code, locale=code) for code in self.locales]
        if path.endswith("/appScreenshotSets"):
            code = path.split("/")[3][4:]
            return [row(i, screenshotDisplayType="APP_DESKTOP") for i in self.sets.get(code, [])]
        if path.endswith("/appScreenshots"):
            return copy.deepcopy(self.shots.get(path.split("/")[3], []))
        raise AssertionError(path)

    def request(self, method, path, body=None):
        self.writes.append((method, path, body))
        if path == "/v1/appScreenshotSets":
            code = body["data"]["relationships"]["appStoreVersionLocalization"]["data"]["id"][4:]
            self.sets[code] = ["set-" + code]
            self.shots["set-" + code] = []
            return {"data": row("set-" + code)}
        if path == "/v1/appScreenshots":
            shot_set = body["data"]["relationships"]["appScreenshotSet"]["data"]["id"]
            assert len(self.shots[shot_set]) < 10, "Apple allows ten per set"
            self.next += 1
            attrs = body["data"]["attributes"]
            size = attrs["fileSize"]
            self.shots[shot_set].append(row(f"new-{self.next}", fileName=attrs["fileName"],
                                            assetDeliveryState={"state": "AWAITING_UPLOAD"}))
            half = size // 2
            operations = [{"method": "PUT", "url": UPLOAD, "offset": offset, "length": length,
                           "requestHeaders": [{"name": "Content-Type", "value": "image/png"}]}
                          for offset, length in ((0, half), (half, size - half))]
            return {"data": row(f"new-{self.next}", uploadOperations=operations)}
        for items in self.shots.values():
            for item in list(items):
                if path == "/v1/appScreenshots/" + item["id"]:
                    if method == "DELETE":
                        items.remove(item)
                    else:
                        item["attributes"].update(
                            sourceFileChecksum=body["data"]["attributes"]["sourceFileChecksum"],
                            assetDeliveryState={"state": self.delivery})
        return {}

    def upload(self, operation, data):
        self.uploads.append((operation["url"], data))


class Directory(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def shot(self, code, name, data):
        path = self.root / code / "screenshots" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path


class AppleTests(Directory):
    def setUp(self):
        super().setUp()
        self.first = self.shot("en-US", "1-editor.png", png(2880, 1800, seed=1))
        self.second = self.shot("en-US", "2-find.png", png(2880, 1800, seed=2))

    def run_mas(self, api, upload=True):
        output = io.StringIO()
        with contextlib.redirect_stdout(output), mock.patch.object(shots.time, "sleep"):
            shots.run_mas(api, shots.mas_files(self.root), upload=upload)
        self.assertNotIn("private", output.getvalue())
        return output.getvalue()

    def test_dry_run_lists_changes_without_writes(self):
        api = FakeApple()
        output = self.run_mas(api, upload=False)
        for text in ("0.2.7", "en-US", "old-1.png", "1-editor.png", "Dry run"):
            self.assertIn(text, output)
        self.assertEqual((api.writes, api.uploads), ([], []))

    def test_replaces_set_in_order_and_deletes_old_only_after_delivery(self):
        api = FakeApple()
        self.run_mas(api)
        left = api.shots["set-en-US"]
        self.assertEqual([x["attributes"]["fileName"] for x in left], ["1-editor.png", "2-find.png"])
        self.assertEqual(b"".join(data for _, data in api.uploads), self.first.read_bytes() + self.second.read_bytes())
        methods = [x[0] for x in api.writes]
        self.assertGreater(methods.index("DELETE"), max(i for i, m in enumerate(methods) if m == "POST"))
        self.assertEqual(api.writes[-1][1], "/v1/appScreenshotSets/set-en-US/relationships/appScreenshots")
        self.assertEqual([x["id"] for x in api.writes[-1][2]["data"]], ["new-1", "new-2"])
        # A locale without local files keeps its screenshots.
        self.assertEqual(len(api.shots["set-fi"]), 2)

    def test_identical_set_is_left_alone(self):
        api = FakeApple()
        api.shots["set-en-US"] = [complete("a", "1-editor.png", self.first.read_bytes()),
                                  complete("b", "2-find.png", self.second.read_bytes())]
        self.assertIn("unchanged", self.run_mas(api))
        self.assertEqual(api.writes, [])

    def test_full_set_makes_room_within_apple_limit(self):
        api = FakeApple(existing=[f"old-{i}" for i in range(10)])
        self.run_mas(api)
        self.assertEqual(len(api.shots["set-en-US"]), 2)

    def test_missing_set_is_created(self):
        api = FakeApple()
        api.sets["en-US"] = []
        self.run_mas(api)
        self.assertEqual(len(api.shots["set-en-US"]), 2)

    def test_failed_delivery_keeps_old_screenshots(self):
        api = FakeApple()
        api.delivery = "FAILED"
        with self.assertRaisesRegex(mas.Failure, "process"):
            self.run_mas(api)
        self.assertNotIn("DELETE", [x[0] for x in api.writes])

    def test_missing_localization_or_locked_version_stops_before_writes(self):
        self.shot("de-DE", "1-editor.png", png(2880, 1800))
        api = FakeApple()
        with self.assertRaisesRegex(mas.Failure, "de-DE"):
            self.run_mas(api)
        self.assertEqual(api.writes, [])
        api = FakeApple(locales=("en-US", "de-DE"))
        api.state = "WAITING_FOR_REVIEW"
        with self.assertRaisesRegex(mas.Failure, "editable"):
            self.run_mas(api)
        self.assertEqual(api.writes, [])

    def test_local_files_are_validated(self):
        for data in (png(100, 100), png(2880, 1800, colour=6), b"not a png"):
            self.shot("fi", "1.png", data)
            with self.assertRaises(mas.Failure):
                shots.mas_files(self.root)

    def test_all_26_locale_folders_are_read(self):
        codes = sorted(shots.metadata.LOCALES.values())
        for code in codes:
            self.shot(code, "1.png", png(1280, 800))
        self.assertEqual(sorted(shots.mas_files(self.root)), codes)
        self.assertEqual(len(codes), 26)

    def test_asset_upload_refuses_foreign_hosts_and_sends_no_token(self):
        client = shots.AppleClient(lambda: "PRIVATE-BEARER", dry_run=False)
        client.opener = mock.Mock()
        client.opener.open.return_value = io.BytesIO(b"")
        good = {"method": "PUT", "url": UPLOAD, "requestHeaders": []}
        client.upload(good, b"data")
        self.assertNotIn("Authorization", client.opener.open.call_args.args[0].headers)
        client.opener.open.reset_mock()
        for bad in ({**good, "url": "https://apple.com.evil.test/x"}, {**good, "url": UPLOAD.replace("https", "http")},
                    {**good, "method": "DELETE"},
                    {**good, "requestHeaders": [{"name": "Authorization", "value": "x"}]}):
            with self.assertRaises(mas.Failure):
                client.upload(bad, b"data")
        client.opener.open.assert_not_called()

    def test_long_runs_get_a_fresh_token(self):
        tokens = iter(["first", "second"])
        client = shots.AppleClient(lambda: next(tokens), dry_run=True)
        self.assertEqual((client.bearer, client.bearer), ("first", "first"))
        client.issued -= 600
        self.assertEqual(client.bearer, "second")

    def test_real_client_call_limits(self):
        for client, limit in ((mas.Client("token"), 1000),
                              (shots.AppleClient(lambda: "token"), 5000)):
            client.opener = mock.Mock()
            client.opener.open.side_effect = lambda *args, **kwargs: io.BytesIO(b"{}")
            for _ in range(limit):
                client.request("GET", "/v1/apps")
            with self.assertRaisesRegex(mas.Failure, "budget"):
                client.request("GET", "/v1/apps")


class MainTests(Directory):
    def run_main(self, mode):
        self.shot("mas/en-US", "1.png", png(2880, 1800))
        with mock.patch.object(shots, "STORE", self.root), mock.patch.object(shots, "run_mas") as run, \
                mock.patch.object(mas, "credentials", return_value=("key", "kid", "issuer")):
            self.assertEqual(shots.main(["mas", mode]), 0)
        return run.call_args.args

    def test_dry_run_client_is_read_only(self):
        api, _, upload, _ = self.run_main("--dry-run")
        self.assertFalse(upload)
        api.opener = mock.Mock()
        with self.assertRaisesRegex(mas.Failure, "Dry run"):
            api.request("DELETE", "/v1/appScreenshots/1")
        with self.assertRaisesRegex(mas.Failure, "Dry run"):
            api.upload({"method": "PUT", "url": UPLOAD}, b"data")
        api.opener.open.assert_not_called()

    def test_upload_client_may_write(self):
        api, _, upload, _ = self.run_main("--upload")
        self.assertTrue(upload)
        self.assertFalse(api.dry_run)


class MicrosoftTests(Directory):
    def setUp(self):
        super().setUp()
        self.paths = [self.shot("en-US", "1-editor.png", png(1920, 1080, colour=6))]
        images = [{"id": "1", "fileName": "old.png", "imageType": "Screenshot", "fileStatus": "Uploaded"},
                  {"id": "2", "fileName": "logo.png", "imageType": "Icon", "fileStatus": "Uploaded"}]
        self.published = {"applicationPackages": [{"fileName": "old.msix", "version": "0.2.6.0", "fileStatus": "Uploaded"}],
                          "listings": {"en-us": {"baseListing": {"title": "Synthetic", "images": images}}},
                          "pricing": {"priceId": "Free"}}
        self.app = {"lastPublishedApplicationSubmission": {"id": "10"}}

    def client(self):
        client = mock.Mock()
        draft = {**copy.deepcopy(self.published), "id": "11", "fileUploadUrl": SAS}
        client.api.side_effect = [self.app, self.published, self.app, self.published,
                                  draft, {}, {}, {"status": "PreProcessing"}]
        return client

    def run_ms(self, client, upload):
        with contextlib.redirect_stdout(io.StringIO()) as output:
            shots.run_msstore(client, "app", shots.msstore_files(self.root), upload=upload)
        self.assertNotIn("private", output.getvalue())
        return output.getvalue()

    def test_dry_run_only_reads(self):
        client = self.client()
        output = self.run_ms(client, upload=False)
        for text in ("old.png", "1-editor.png", "Dry run"):
            self.assertIn(text, output)
        self.assertEqual([c.args[0] for c in client.api.call_args_list], ["GET", "GET"])
        client.upload.assert_not_called()

    def test_replaces_only_screenshots_and_keeps_packages(self):
        client = self.client()

        def upload(url, archive):
            with zipfile.ZipFile(archive) as content:
                self.assertEqual(content.namelist(), ["en-US/1-editor.png"])
                self.assertEqual(content.read("en-US/1-editor.png"), self.paths[0].read_bytes())
        client.upload.side_effect = upload
        self.run_ms(client, upload=True)
        update = client.api.call_args_list[5].args[2]
        self.assertEqual(update["applicationPackages"], self.published["applicationPackages"])
        listing = update["listings"]["en-us"]["baseListing"]
        self.assertEqual(listing["title"], "Synthetic")
        self.assertEqual([(i["fileName"], i["fileStatus"]) for i in listing["images"]],
                         [("old.png", "PendingDelete"), ("logo.png", "Uploaded"), ("en-US/1-editor.png", "PendingUpload")])
        client.upload.assert_called_once()

    def test_two_languages_may_share_file_names(self):
        self.shot("fi", "1-editor.png", png(1920, 1080))
        self.published["listings"]["fi"] = {"baseListing": {"images": []}}
        client = self.client()
        names = []

        def upload(url, archive):
            with zipfile.ZipFile(archive) as content:
                names.extend(content.namelist())
        client.upload.side_effect = upload
        self.run_ms(client, upload=True)
        self.assertEqual(names, ["en-US/1-editor.png", "fi/1-editor.png"])
        listings = client.api.call_args_list[5].args[2]["listings"]
        self.assertEqual(listings["fi"]["baseListing"]["images"][-1]["fileName"], "fi/1-editor.png")

    def test_captions_are_carried_over_by_position(self):
        self.shot("en-US", "2-find.png", png(1920, 1080))
        self.published["listings"]["en-us"]["baseListing"]["images"][0]["description"] = "Editor"
        client = self.client()
        self.run_ms(client, upload=True)
        images = client.api.call_args_list[5].args[2]["listings"]["en-us"]["baseListing"]["images"]
        self.assertEqual([i.get("description") for i in images[-2:]], ["Editor", None])

    def test_missing_listing_or_pending_submission_never_writes(self):
        self.shot("fi", "1.png", png(1920, 1080))
        for app in (self.app, {**self.app, "pendingApplicationSubmission": {"id": "9"}}):
            client = mock.Mock()
            client.api.side_effect = [app, self.published]
            with self.assertRaises(ms.StoreError):
                self.run_ms(client, upload=True)
            self.assertTrue(all(c.args[0] == "GET" for c in client.api.call_args_list))

    def test_local_files_are_validated(self):
        for data in (png(800, 600), b"not a png"):
            self.shot("en-US", "2.png", data)
            with self.assertRaises(ms.StoreError):
                shots.msstore_files(self.root)


if __name__ == "__main__":
    unittest.main()
