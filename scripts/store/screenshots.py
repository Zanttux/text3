#!/usr/bin/env python3
"""Upload the store screenshot sets (#875); stdlib only, operator tool.

    python3 scripts/store/screenshots.py mas --dry-run | --upload
    python3 scripts/store/screenshots.py msstore --dry-run | --upload

Written for Text³ from the official documentation (no sample code):
https://developer.apple.com/documentation/appstoreconnectapi/uploading-assets-to-app-store-connect
https://developer.apple.com/documentation/appstoreconnectapi/app-screenshots
https://learn.microsoft.com/windows/uwp/monetize/manage-app-submissions
See docs/RELEASE.md.
"""

import argparse
import hashlib
import importlib.util
from pathlib import Path
import re
import sys
import time
import urllib.parse
import urllib.request


def sibling(name, filename):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(filename))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mas = sibling("mas_submit", "mas-submit.py")
ms = sibling("ms_submit", "ms-submit.py")
metadata = sibling("check_metadata", "check_metadata.py")

STORE = Path(__file__).resolve().parents[2] / "store"
MAX_IMAGE = 50 * 1024 * 1024
PER_SET = 10
# Version states in which App Store Connect accepts screenshot changes.
EDITABLE = {"PREPARE_FOR_SUBMISSION", "DEVELOPER_REJECTED", "REJECTED", "METADATA_REJECTED"}


def pngs(directory, error):
    """The screenshot files of one folder in upload (name) order, with their PNG facts."""
    if not directory.is_dir():
        return []
    files = sorted(p for p in directory.iterdir() if not p.name.startswith("."))
    if len(files) > PER_SET:
        raise error(f"{directory}: at most {PER_SET} screenshots")
    result = []
    for path in files:
        if (not re.fullmatch(r"[A-Za-z0-9_-]+\.png", path.name) or not path.is_file()
                or not 0 < path.stat().st_size <= MAX_IMAGE):
            raise error(f"{path}: not a usable PNG file")
        info = metadata.png_info(path.read_bytes())
        if info is None or info[4]:
            raise error(f"{path}: not a still PNG image")
        result.append((path, info))
    return result


def mas_files(root):
    found = {}
    for code in sorted(metadata.LOCALES.values()):
        files = pngs(Path(root) / code / "screenshots", mas.Failure)
        for path, (width, height, depth, alpha, _) in files:
            if (width, height) not in metadata.SHOT_SIZES or depth != 8 or alpha:
                raise mas.Failure(f"{path}: not an 8-bit opaque image of a Mac App Store size")
        if files:
            found[code] = [path for path, _ in files]
    if not found:
        raise mas.Failure("No local screenshots found; see docs/APP_STORE.md.")
    return found


def msstore_files(root):
    found = {}
    directory = Path(root)
    for folder in sorted(p for p in directory.iterdir() if p.is_dir()) if directory.is_dir() else []:
        files = pngs(folder / "screenshots", ms.StoreError)
        for path, (width, height, *_) in files:
            if max(width, height) < 1366 or min(width, height) < 768:
                raise ms.StoreError(f"{path}: smaller than 1366×768")
        if files:
            found[folder.name] = [path for path, _ in files]
    if not found:
        raise ms.StoreError("No local screenshots found")
    return found


class AppleClient(mas.Client):
    """The submission client with a longer run budget, renewed tokens and asset upload."""

    def __init__(self, sign, dry_run=True):
        self.sign = sign
        self.issued = None
        self.token = None
        super().__init__(None, dry_run)
        # 26 localizations of screenshots outlast one ten-minute token and the submit budget.
        self.deadline = time.monotonic() + 3600
        self.max_calls = 5000

    @property
    def bearer(self):
        if self.issued is None or time.monotonic() - self.issued > 480:
            self.token, self.issued = self.sign(), time.monotonic()
        return self.token

    @bearer.setter
    def bearer(self, value):
        pass  # The base class assigns it; tokens only come from sign().

    def upload(self, operation, data):
        """One reserved upload part. The URL carries its own authorization: never add ours."""
        if self.dry_run:
            raise mas.Failure("Dry run refused an upload.")
        url, method = operation.get("url"), operation.get("method")
        parsed = urllib.parse.urlsplit(url if isinstance(url, str) else "")
        if (method not in {"PUT", "POST"} or parsed.scheme != "https" or parsed.fragment
                or not re.fullmatch(r"[a-z0-9.-]+\.apple\.com", parsed.netloc)):
            raise mas.Failure("Untrusted Apple upload operation refused.")
        headers = {}
        for header in operation.get("requestHeaders") or []:
            name, value = header.get("name"), header.get("value")
            if (not isinstance(name, str) or not re.fullmatch(r"[A-Za-z0-9-]+", name)
                    or name.lower() in {"authorization", "cookie", "host"}
                    or not isinstance(value, str) or "\r" in value or "\n" in value):
                raise mas.Failure("Untrusted Apple upload header refused.")
            headers[name] = value
        request = urllib.request.Request(url, data=data, headers=headers, method=method)
        try:
            with self.opener.open(request, timeout=120) as response:
                response.read(65536)
        except mas.urllib.error.HTTPError as error:
            error.close()
            raise mas.ApiError(error.code) from None
        except (OSError, mas.http.client.HTTPException):
            raise mas.Failure("Asset upload failed; rerun the dry run.") from None


def editable_version(api, version_string=None):
    apps = api.all("/v1/apps", **{"filter[bundleId]": mas.BUNDLE_ID})
    app = mas.unique([a for a in apps if mas.attributes(a).get("bundleId") == mas.BUNDLE_ID], "Text³ app")
    versions = api.all(f"/v1/apps/{mas.rid(app)}/appStoreVersions", **{"filter[platform]": "MAC_OS"})
    return mas.unique([v for v in versions
                       if mas.attributes(v).get("platform") == "MAC_OS"
                       and mas.attributes(v).get("appStoreState") in EDITABLE
                       and version_string in (None, mas.attributes(v).get("versionString"))],
                      "editable macOS version")


def same(existing, files):
    return len(existing) == len(files) and all(
        mas.attributes(shot).get("fileName") == path.name
        and mas.attributes(shot).get("sourceFileChecksum") == hashlib.md5(path.read_bytes()).hexdigest()
        and mas.attributes(shot).get("assetDeliveryState", {}).get("state") == "COMPLETE"
        for shot, path in zip(existing, files))


def upload_shot(api, set_id, path):
    data = path.read_bytes()
    reserved = api.request("POST", "/v1/appScreenshots", mas.payload(
        "appScreenshots", attrs={"fileName": path.name, "fileSize": len(data)},
        relations={"appScreenshotSet": mas.link("appScreenshotSets", set_id)}))["data"]
    shot_id = mas.rid(reserved)
    operations = sorted(mas.attributes(reserved)["uploadOperations"], key=lambda o: o["offset"])
    end = 0
    for operation in operations:
        if operation["offset"] != end or operation["length"] <= 0:
            raise mas.Failure("Apple upload plan does not cover the file.")
        end += operation["length"]
    if end != len(data):
        raise mas.Failure("Apple upload plan does not cover the file.")
    for operation in operations:
        api.upload(operation, data[operation["offset"]:operation["offset"] + operation["length"]])
    api.request("PATCH", f"/v1/appScreenshots/{shot_id}", mas.payload("appScreenshots", shot_id, {
        "uploaded": True, "sourceFileChecksum": hashlib.md5(data).hexdigest()}))
    return shot_id


def wait_delivery(api, set_id, shot_ids, attempts=60, interval=5):
    for attempt in range(attempts):
        states = {mas.rid(s): mas.attributes(s).get("assetDeliveryState", {}).get("state")
                  for s in api.all(f"/v1/appScreenshotSets/{set_id}/appScreenshots")}
        if any(states.get(i) == "FAILED" for i in shot_ids):
            raise mas.Failure("Apple could not process a screenshot; inspect App Store Connect.")
        if all(states.get(i) == "COMPLETE" for i in shot_ids):
            return
        if attempt + 1 < attempts:
            time.sleep(interval)
    raise mas.Failure("Apple did not finish processing in time; rerun the dry run later.")


def replace_set(api, localization_id, shot_set, existing, files):
    if shot_set is None:
        set_id = mas.rid(api.request("POST", "/v1/appScreenshotSets", mas.payload(
            "appScreenshotSets", attrs={"screenshotDisplayType": "APP_DESKTOP"},
            relations={"appStoreVersionLocalization":
                       mas.link("appStoreVersionLocalizations", localization_id)}))["data"])
    else:
        set_id = mas.rid(shot_set)
    # Make room within Apple's limit first; the rest goes only after delivery,
    # so a failed run never leaves the set empty when it did not have to.
    old = sorted(existing, key=lambda s: mas.attributes(s).get("assetDeliveryState", {}).get("state") == "COMPLETE")
    excess = max(0, len(old) + len(files) - PER_SET)
    for shot in old[:excess]:
        api.request("DELETE", f"/v1/appScreenshots/{mas.rid(shot)}")
    new = [upload_shot(api, set_id, path) for path in files]
    wait_delivery(api, set_id, new)
    for shot in old[excess:]:
        api.request("DELETE", f"/v1/appScreenshots/{mas.rid(shot)}")
    api.request("PATCH", f"/v1/appScreenshotSets/{set_id}/relationships/appScreenshots",
                {"data": [{"type": "appScreenshots", "id": mas.identifier(i)} for i in new]})


def run_mas(api, local, upload=False, version_string=None):
    version = editable_version(api, version_string)
    print(f"Editable macOS version: {mas.attributes(version).get('versionString')}")
    localizations = {mas.attributes(r).get("locale"): mas.rid(r) for r in
                     api.all(f"/v1/appStoreVersions/{mas.rid(version)}/appStoreVersionLocalizations")}
    missing = sorted(set(local) - set(localizations))
    if missing:
        raise mas.Failure("Add these localizations in App Store Connect first; no writes were made: "
                          + ", ".join(missing))
    plan = []
    for code, files in sorted(local.items()):
        sets = [s for s in api.all(f"/v1/appStoreVersionLocalizations/{localizations[code]}/appScreenshotSets")
                if mas.attributes(s).get("screenshotDisplayType") == "APP_DESKTOP"]
        shot_set = mas.unique(sets, f"{code} desktop screenshot set") if sets else None
        existing = api.all(f"/v1/appScreenshotSets/{mas.rid(shot_set)}/appScreenshots") if shot_set else []
        if same(existing, files):
            print(f"{code}: unchanged ({len(files)})")
            continue
        removed = ", ".join(str(mas.attributes(s).get("fileName")) for s in existing) or "none"
        print(f"{code}: remove {removed}; add {', '.join(p.name for p in files)}")
        plan.append((code, localizations[code], shot_set, existing, files))
    skipped = sorted(set(metadata.LOCALES.values()) - set(local))
    if skipped:
        print("No local screenshots, left as they are: " + ", ".join(skipped))
    if not upload:
        print("Dry run complete: GET requests only; nothing changed.")
        return
    for code, *item in plan:
        replace_set(api, *item)
        print(f"{code}: uploaded", flush=True)


def run_msstore(client, app_id, local, upload=False, hold_publish=False, attempts=60, interval=10):
    base = f"applications/{ms.identifier(app_id)}"
    app = client.api("GET", base)
    if app.get("pendingApplicationSubmission"):
        raise ms.StoreError("A pending submission exists and was left untouched; finish or delete it in Partner Center")
    published = app.get("lastPublishedApplicationSubmission") or {}
    previous = client.api("GET", base + "/submissions/" + ms.identifier(published.get("id")))
    plan = ms.screenshot_plan(previous, local)
    for language, removed, files in plan:
        print(f"{language}: remove {', '.join(removed) or 'none'}; add {', '.join(p.name for p in files)}")
    if not upload:
        print("Dry run complete: GET requests only; nothing changed.")
        return
    # submit() re-reads the application and refuses a submission created meanwhile.
    ms.submit(client, app_id, [], hold_publish, attempts, interval, screenshots=local)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("store", choices=["mas", "msstore"])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--dry-run", action="store_true", help="list changes using GET requests only")
    mode.add_argument("--upload", action="store_true", help="replace the screenshot sets")
    parser.add_argument("--version", help="mas: only this editable version")
    parser.add_argument("--credentials-dir", default="~/.config/text3-signing")
    parser.add_argument("--app-id", default="9PN9HLX007P7", help="msstore: Store ID")
    parser.add_argument("--hold-publish", action="store_true", help="msstore: publish manually after certification")
    args = parser.parse_args(argv)
    try:
        if args.store == "mas":
            local = mas_files(STORE / "mas")
            key = mas.credentials(args.credentials_dir)
            run_mas(AppleClient(lambda: mas.token(*key), dry_run=args.dry_run), local, args.upload, args.version)
        else:
            local = msstore_files(STORE / "msstore")
            run_msstore(ms.Client(), args.app_id, local, args.upload, args.hold_publish)
        return 0
    except (mas.Failure, ms.StoreError) as error:
        print(f"screenshots: {error}", file=sys.stderr)
    except (OSError, KeyError, TypeError, AttributeError, ValueError, RecursionError):
        print("screenshots: unexpected data or local I/O failure; inspect the store before retrying.", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
