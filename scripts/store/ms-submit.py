#!/usr/bin/env python3
"""Submit Text³ updates using Microsoft Store submission API v1.0.

Original implementation from Microsoft's protocol documentation (no sample code):
https://learn.microsoft.com/windows/uwp/monetize/manage-app-submissions
https://learn.microsoft.com/windows/uwp/monetize/create-and-manage-submissions-using-windows-store-services
https://learn.microsoft.com/rest/api/storageservices/put-blob (2019-12-12)
Only commit acceptance is awaited; certification/publication remains asynchronous.
"""

import argparse
import copy
import json
import http.client
import os
from pathlib import Path
import re
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

API = "https://manage.devcenter.microsoft.com/v1.0/my/"
MAX_JSON = 8 * 1024 * 1024
MAX_PACKAGE = 512 * 1024 * 1024
MANIFEST = "{http://schemas.microsoft.com/appx/manifest/foundation/windows10}Identity"
PRICE_EXIT = 3  # the workflow reports this as "update by hand", not as a failure
ACCEPTED = {"PreProcessing", "Certification", "PendingPublication", "Publishing", "Published", "Release"}
FAILED = {"Canceled", "CommitFailed", "PreProcessingFailed", "CertificationFailed", "PublishFailed", "ReleaseFailed"}


class StoreError(Exception):
    """A safe diagnostic: never includes raw response bodies, credentials or URLs."""


class PriceError(StoreError):
    """The API cannot send this app's price back, so it cannot update the app (#1053)."""


def check_price(submission):
    """Refuse before any change unless the price survives an update.

    An update replaces the whole submission, price included. For a price set
    in Partner Center the API returns "Base" and refuses it when sent back;
    a missing priceId is accepted and silently makes the app free
    (microsoft/msstore-cli#175, #195). A price is never chosen here.
    """
    pricing = submission.get("pricing")
    price = pricing.get("priceId") if isinstance(pricing, dict) else None
    if not isinstance(price, str) or not re.fullmatch(r"Free|NotAvailable|Tier[0-9]+", price):
        raise PriceError("The price is set in Partner Center and this API cannot keep it. Nothing was changed: "
                         "make the update in Partner Center (docs/RELEASE.md)")


def identifier(value):
    if not isinstance(value, str) or not re.fullmatch(r"[A-Za-z0-9-]{1,80}", value):
        raise StoreError("Invalid application, tenant or submission identifier")
    return value


def refusal(body, secrets=()):
    """Why the Submission API refused a request: its code, target and message.

    Only for that API (it never sees the upload URL). URLs, long tokens and
    the given secrets are taken out, and the text is one short line.
    """
    try:
        data = json.loads(body)
    except ValueError:
        return ""
    if isinstance(data, dict) and isinstance(data.get("error"), dict):
        data = data["error"]
    if not isinstance(data, dict):
        return ""
    text = "; ".join(f"{key}: {data[key]}" for key in ("code", "target", "message")
                     if isinstance(data.get(key), (str, int)) and data[key] != "")
    for secret in secrets:
        text = text.replace(secret, "[removed]")
    text = re.sub(r"[A-Za-z][A-Za-z0-9+.-]*://\S+", "[URL]", text)
    text = re.sub(r"[A-Za-z0-9+/=_.~%-]{60,}", "[token]", text)
    return "".join(char if char.isprintable() else " " for char in text)[:600]


def version(value):
    if not isinstance(value, str) or not re.fullmatch(r"\d{1,5}(?:\.\d{1,5}){3}", value):
        raise StoreError("Invalid four-part package version")
    result = tuple(map(int, value.split(".")))
    if any(part > 65535 for part in result):
        raise StoreError("Package version component exceeds 65535")
    return result


def packages(paths, expected_version=None):
    if len(paths) != 2:
        raise StoreError("Exactly two MSIX files (x64 and arm64) are required")
    result = []
    for path in map(Path, paths):
        if not re.fullmatch(r"[A-Za-z0-9_.-]+\.msix", path.name) or not path.is_file():
            raise StoreError("Invalid MSIX path or file name")
        if not 0 < path.stat().st_size <= MAX_PACKAGE:
            raise StoreError("MSIX file exceeds the 512 MiB limit or is empty")
        try:
            with zipfile.ZipFile(path) as archive:
                entries = [item for item in archive.infolist() if item.filename == "AppxManifest.xml"]
                if len(entries) != 1 or entries[0].file_size > 1024 * 1024:
                    raise StoreError("MSIX must contain one bounded AppxManifest.xml")
                raw = archive.read(entries[0])
                if b"<!DOCTYPE" in raw.upper() or b"<!ENTITY" in raw.upper():
                    raise StoreError("MSIX manifest declarations are not supported")
                identity = ET.fromstring(raw).find(MANIFEST)
                if identity is None:
                    raise StoreError("MSIX identity is missing")
                values = identity.attrib
                result.append({"path": path, "name": values["Name"],
                               "publisher": values["Publisher"],
                               "version": version(values["Version"]),
                               "architecture": values["ProcessorArchitecture"]})
        except (OSError, KeyError, ValueError, ET.ParseError, zipfile.BadZipFile, RuntimeError):
            raise StoreError("Cannot read MSIX manifest") from None
    if {item["architecture"] for item in result} != {"x64", "arm64"}:
        raise StoreError("MSIX architectures must be x64 and arm64")
    if len({item["path"].name.lower() for item in result}) != 2:
        raise StoreError("MSIX archive names must be distinct")
    for field in ("name", "publisher", "version"):
        if result[0][field] != result[1][field]:
            raise StoreError("MSIX identities and versions must match")
    if expected_version:
        if not re.fullmatch(r"\d{1,5}\.\d{1,5}\.\d{1,5}", expected_version):
            raise StoreError("Expected version must be a three-part release version")
        if result[0]["version"] != version(expected_version + ".0"):
            raise StoreError("MSIX version does not match the release tag")
    return result


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise StoreError("HTTP redirects are refused")


class Client:
    def __init__(self, environment=None):
        env = os.environ if environment is None else environment
        keys = ("TEXT3_MS_TENANT_ID", "TEXT3_MS_CLIENT_ID", "TEXT3_MS_CLIENT_SECRET")
        if not all(env.get(key) for key in keys):
            raise StoreError("Required TEXT3_MS credentials are missing")
        self.tenant, self.client_id, self.secret = (env[key] for key in keys)
        identifier(self.tenant)  # Use the Entra tenant GUID, not a directory domain.
        self.opener = urllib.request.build_opener(NoRedirect())
        self.token = None
        self.expires = 0

    def request(self, method, url, data=None, headers=None, raw=False):
        try:
            request = urllib.request.Request(url, data=data, headers=headers or {}, method=method)
            with self.opener.open(request, timeout=120) as response:
                body = response.read(MAX_JSON + 1)
                if len(body) > MAX_JSON:
                    raise StoreError("HTTP response exceeds the size limit")
                if raw or not body:
                    return {}
                decoded = json.loads(body)
                if not isinstance(decoded, dict):
                    raise StoreError("Expected an object in the API response")
                return decoded
        except urllib.error.HTTPError as error:
            code, reason = error.code, ""
            if url.startswith(API):
                try:
                    reason = refusal(error.read(MAX_JSON), [value for value in (self.secret, self.token) if value])
                except (OSError, http.client.HTTPException):
                    pass
            error.close()
            raise StoreError(f"HTTP {code}{' (' + reason + ')' if reason else ''}; "
                             "inspect Partner Center before retrying") from None
        except (OSError, ValueError, urllib.error.URLError, http.client.HTTPException):
            raise StoreError("Request failed; inspect Partner Center before retrying") from None

    def api(self, method, path, body=None):
        if self.token is None or time.monotonic() >= self.expires:
            form = urllib.parse.urlencode({"grant_type": "client_credentials", "client_id": self.client_id,
                                          "client_secret": self.secret,
                                          "resource": "https://manage.devcenter.microsoft.com"}).encode()
            auth = self.request("POST", f"https://login.microsoftonline.com/{self.tenant}/oauth2/token", form,
                                {"Content-Type": "application/x-www-form-urlencoded"})
            token = auth.get("access_token")
            if not isinstance(token, str) or not token or any(ord(char) < 33 or ord(char) > 126 for char in token):
                raise StoreError("Authentication response has no valid access token")
            self.token = token
            self.expires = time.monotonic() + 3000
        data = json.dumps(body).encode() if body is not None else (b"" if method == "POST" else None)
        return self.request(method, API + path, data,
                            {"Authorization": "Bearer " + self.token, "Content-Type": "application/json"})

    def upload(self, url, archive):
        validate_upload_url(url)
        with archive.open("rb") as stream:
            self.request("PUT", url, stream, {"Content-Type": "application/zip",
                         "Content-Length": str(archive.stat().st_size), "x-ms-blob-type": "BlockBlob",
                         "x-ms-version": "2019-12-12"}, raw=True)


def validate_upload_url(url):
    if not isinstance(url, str):
        raise StoreError("Missing Azure upload URL")
    parsed = urllib.parse.urlsplit(url)
    if (parsed.scheme != "https" or not re.fullmatch(r"[a-z0-9]+\.blob\.core\.windows\.net", parsed.netloc)
            or not parsed.path or parsed.fragment or not urllib.parse.parse_qs(parsed.query).get("sig")):
        raise StoreError("Unsafe Azure upload URL")


def poll(client, app_id, submission_id, attempts=60, interval=10):
    path = f"applications/{identifier(app_id)}/submissions/{identifier(submission_id)}/status"
    for attempt in range(attempts):
        status = client.api("GET", path).get("status")
        if not isinstance(status, str):
            raise StoreError(f"Submission {submission_id}: invalid status; inspect Partner Center")
        if status in ACCEPTED:
            print(f"Submission {submission_id}: {status}; commit accepted (not a certification guarantee).")
            return status
        if status in FAILED:
            raise StoreError(f"Submission {submission_id}: {status}; inspect Partner Center")
        if status not in {"CommitStarted", "PendingCommit"}:
            raise StoreError(f"Submission {submission_id}: unexpected status; inspect Partner Center")
        if attempt + 1 < attempts:
            time.sleep(interval)
    raise StoreError(f"Submission {submission_id}: polling timed out; use --poll-only {submission_id}")


def screenshot_name(path):
    """Zip entry and fileName of <language>/screenshots/<name>.png; languages may share names."""
    return f"{path.parent.parent.name}/{path.name}"


def screenshot_plan(submission, screenshots):
    """(listing language, replaced file names, new files) for each local folder."""
    listings = submission.get("listings")
    if not isinstance(listings, dict):
        raise StoreError("Submission listing data is invalid; inspect Partner Center")
    plan = []
    for folder, files in sorted(screenshots.items()):
        language = next((key for key in listings if key.lower() == folder.lower()), None)
        if language is None:
            raise StoreError(f"No {folder} Store listing; add it in Partner Center first")
        images = listings[language]["baseListing"]["images"]
        removed = [str(image.get("fileName")) for image in images if image.get("imageType") == "Screenshot"]
        plan.append((language, removed, files))
    return plan


def submit(client, app_id, items, hold_publish=False, attempts=60, interval=10, screenshots=None, resume=None):
    """Replace the packages, the listing screenshots ({folder: [paths]}), or both.

    `resume` names a draft that an earlier run created and could not finish;
    it is used again instead of a new one.
    """
    base = f"applications/{identifier(app_id)}"
    app = client.api("GET", base)
    pending = app.get("pendingApplicationSubmission")
    if resume:
        identifier(resume)
        if not isinstance(pending, dict) or pending.get("id") != resume:
            raise StoreError("The draft to resume is not the pending submission; nothing was changed")
        if client.api("GET", f"{base}/submissions/{resume}/status").get("status") != "PendingCommit":
            raise StoreError("The pending submission is no longer a draft; nothing was changed")
    elif pending:
        raise StoreError("An existing pending submission was left untouched. Recovery: open Partner Center > Text³ > the pending submission; if it is an abandoned draft, choose Delete, then rerun the failed job; if it is a draft of a failed run, run with --resume-draft ID; if it is in certification, run with --poll-only ID")
    published = app.get("lastPublishedApplicationSubmission")
    if not isinstance(published, dict) or not published.get("id"):
        raise StoreError("A first published submission must be completed manually in Partner Center")
    if items and (items[0]["name"] != app.get("packageIdentityName")
                  or items[0]["publisher"] != app.get("publisherName")):
        raise StoreError("MSIX identity does not match the Partner Center application")
    previous = client.api("GET", base + "/submissions/" + identifier(published["id"]))
    check_price(previous)
    old_packages = previous.get("applicationPackages")
    if not isinstance(old_packages, list) or not old_packages:
        raise StoreError("Published submission has no package version to compare")
    if items and any(not isinstance(item, dict) or items[0]["version"] <= version(item.get("version"))
                     for item in old_packages):
        raise StoreError("MSIX version must exceed every published package version")
    plan = screenshot_plan(previous, screenshots) if screenshots else []
    uploads = [(item["path"].name, item["path"]) for item in items]
    uploads += [(screenshot_name(path), path) for _, _, files in plan for path in files]
    if len({name.lower() for name, _ in uploads}) != len(uploads):
        raise StoreError("Upload file names must be distinct")
    # Build first so local packaging failures cannot strand a remote draft.
    with tempfile.TemporaryDirectory(prefix="text3-store-") as temporary:
        archive = Path(temporary) / "packages.zip"
        with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_STORED) as output:
            for name, path in uploads:
                output.write(path, name)
        draft = (client.api("GET", f"{base}/submissions/{resume}") if resume
                 else client.api("POST", base + "/submissions"))
        submission_id = identifier(draft.get("id"))
        if resume and submission_id != resume:
            raise StoreError("The API returned another submission; nothing was changed")
        # A run that got past the metadata step has already listed the new files.
        if resume and any(isinstance(item, dict) and item.get("fileStatus") == "PendingUpload"
                          for item in draft.get("applicationPackages") or []):
            raise StoreError("The draft already lists new packages; finish or delete it in Partner Center")
        print(f"{'Resumed' if resume else 'Created'} submission {submission_id}; preserve this ID for recovery.", flush=True)
        try:
            check_price(draft)
        except PriceError:
            # A draft exists now, so this is a failure, not "nothing was sent".
            raise StoreError(f"Draft {submission_id} has a price this API cannot keep; nothing was sent. "
                             "Delete the draft in Partner Center and make the update there") from None
        upload_url = draft.get("fileUploadUrl")
        validate_upload_url(upload_url)
        update = copy.deepcopy(draft)
        existing = update.get("applicationPackages")
        if not isinstance(existing, list) or any(not isinstance(item, dict) for item in existing):
            raise StoreError("Draft package data is invalid; inspect Partner Center")
        if items:
            for item in existing:
                item["fileStatus"] = "PendingDelete"
        for language, _, files in screenshot_plan(update, screenshots) if screenshots else []:
            images = update["listings"][language]["baseListing"]["images"]
            old = [image for image in images if image.get("imageType") == "Screenshot"]
            for image in old:
                image["fileStatus"] = "PendingDelete"
            for position, path in enumerate(files):
                image = {"fileName": screenshot_name(path), "fileStatus": "PendingUpload", "imageType": "Screenshot"}
                if position < len(old) and old[position].get("description"):
                    image["description"] = old[position]["description"]
                images.append(image)
        existing.extend({"fileName": item["path"].name, "fileStatus": "PendingUpload",
                         "minimumDirectXVersion": "None", "minimumSystemRam": "None"} for item in items)
        update["targetPublishMode"] = "Manual" if hold_publish else "Immediate"
        # Response-only fields include a SAS credential; never send it back in metadata.
        for field in ("id", "fileUploadUrl", "friendlyName", "status", "statusDetails"):
            update.pop(field, None)
        path = base + "/submissions/" + submission_id
        client.api("PUT", path, update)
        client.upload(upload_url, archive)
        client.api("POST", path + "/commit")
    return poll(client, app_id, submission_id, attempts, interval)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("packages", nargs="*")
    parser.add_argument("--app-id", default="9PN9HLX007P7")
    parser.add_argument("--expected-version")
    parser.add_argument("--hold-publish", action="store_true", help="Require manual publication after certification")
    parser.add_argument("--poll-only", metavar="SUBMISSION_ID", help="Read an existing submission's status without changing it")
    parser.add_argument("--resume-draft", metavar="SUBMISSION_ID",
                        help="Finish this draft of a failed run instead of creating a new submission")
    parser.add_argument("--poll-attempts", type=int, default=60)
    parser.add_argument("--poll-interval", type=int, default=10)
    args = parser.parse_args(argv)
    try:
        identifier(args.app_id)
        if not 1 <= args.poll_attempts <= 180 or not 1 <= args.poll_interval <= 60:
            raise StoreError("Polling requires 1–180 attempts and a 1–60 second interval")
        if args.poll_only:
            identifier(args.poll_only)
            if args.packages or args.hold_publish or args.expected_version or args.resume_draft:
                raise StoreError("--poll-only cannot be combined with submission options")
            poll(Client(), args.app_id, args.poll_only, args.poll_attempts, args.poll_interval)
        else:
            items = packages(args.packages, args.expected_version)
            submit(Client(), args.app_id, items, args.hold_publish, args.poll_attempts, args.poll_interval,
                   resume=args.resume_draft)
        return 0
    except (StoreError, OSError):
        # OSError messages can contain sensitive URLs in lower-level networking.
        error = sys.exc_info()[1]
        print("Store submission failed: " + (str(error) if isinstance(error, StoreError) else "local I/O failed"), file=sys.stderr)
        return PRICE_EXIT if isinstance(error, PriceError) else 1


if __name__ == "__main__":
    sys.exit(main())
