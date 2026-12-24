#!/usr/bin/env python3
"""Owner-operated Mac App Store submission; stdlib + /usr/bin/openssl only.

Protocol sources: Apple's App Store Connect API documentation (2026-12-21),
RFC 7515/7518 section 3.4 (ES256), and X.690 DER. See docs/APP_STORE.md.
No external implementation or fixtures were used.
"""

import argparse
import base64
import datetime as dt
import json
import http.client
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

ORIGIN = "https://api.appstoreconnect.apple.com"
BUNDLE_ID = "io.github.zanttux.text3"
MAX_BODY = 4 * 1024 * 1024
MAX_PAGES = 100


class Failure(Exception):
    """An operator-safe error; never contains response bodies or credentials."""


class ApiError(Failure):
    def __init__(self, status):
        self.status = status
        hint = {
            401: "check the team key, issuer, expiration and system clock",
            403: "owner must provision an App Manager (or Admin) key with app access",
            409: "state conflict; inspect App Store Connect, then rerun the dry run",
            422: "Apple rejected the submission data; inspect App Store Connect",
            429: "rate limited; wait before running again",
        }.get(status, "inspect App Store Connect before retrying")
        super().__init__(f"Apple HTTP {status}: {hint}. No automatic retry was made.")


def identifier(value):
    if not isinstance(value, str) or not re.fullmatch(r"[A-Za-z0-9._-]{1,200}", value):
        raise Failure("Invalid resource identifier in configuration or API response.")
    return value


def private_file(path):
    """Read only owner-owned regular files; do not follow the final symlink."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as stream:
            info = os.fstat(stream.fileno())
            if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid()
                    or info.st_mode & 0o077 or info.st_size > 16384):
                raise Failure("Credential files must be owner-owned, mode 600, and at most 16 KiB.")
            return stream.read(16385)
    except OSError:
        raise Failure("Cannot read credential file; check its location and permissions.") from None


def credentials(directory):
    directory = Path(directory).expanduser()
    try:
        info = directory.lstat()
        if (not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid()
                or info.st_mode & 0o077):
            raise Failure("Signing directory must be owner-owned, mode 700, and not a symlink.")
        config = json.loads(private_file(directory / "mas-api-key.json"))
        key_id = config["key_id"]
        issuer = config["issuer_id"]
        name = config["private_key"]
        if not re.fullmatch(r"[A-Z0-9]{10}", key_id):
            raise ValueError()
        if not re.fullmatch(r"[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}", issuer):
            raise ValueError()
        if not re.fullmatch(r"[A-Za-z0-9_-]+\.p8", name):
            raise ValueError()
        key = private_file(directory / name)
        if len(key) > 16384:
            raise ValueError()
        return key_id, issuer, key
    except (OSError, ValueError, KeyError, TypeError):
        raise Failure("Invalid submission key configuration; see docs/APP_STORE.md.") from None


def openssl(args, data):
    try:
        result = subprocess.run(["/usr/bin/openssl", *args], input=data,
                                capture_output=True, timeout=15, check=False)
        if result.returncode:
            raise Failure("OpenSSL could not use the submission key; check its format and curve.")
        return result.stdout
    except (OSError, subprocess.TimeoutExpired):
        raise Failure("OpenSSL is unavailable or timed out.") from None


def jose_signature(der):
    # P-256 signatures have a short DER SEQUENCE of two positive INTEGERs.
    if len(der) < 8 or der[:1] != b"\x30" or der[1] != len(der) - 2:
        raise Failure("Invalid ES256 signature from OpenSSL.")
    pos, parts = 2, []
    for _ in range(2):
        if pos + 2 > len(der) or der[pos] != 2:
            raise Failure("Invalid ES256 signature from OpenSSL.")
        size = der[pos + 1]
        integer = der[pos + 2:pos + 2 + size]
        if (not 1 <= size <= 33 or len(integer) != size or integer[0] & 128
                or (size > 1 and integer[0] == 0 and not integer[1] & 128)):
            raise Failure("Invalid ES256 signature from OpenSSL.")
        value = int.from_bytes(integer, "big")
        if not 0 < value < 2 ** 256:
            raise Failure("Invalid ES256 signature from OpenSSL.")
        parts.append(value.to_bytes(32, "big"))
        pos += 2 + size
    if pos != len(der):
        raise Failure("Invalid ES256 signature from OpenSSL.")
    return b"".join(parts)


def b64(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=")


def token(key_id, issuer, key):
    # Key goes over stdin, never argv, a temporary file, or diagnostics.
    public = openssl(["pkey", "-pubout", "-outform", "DER"], key)
    prefix = bytes.fromhex("3059301306072a8648ce3d020106082a8648ce3d03010703420004")
    if len(public) != 91 or not public.startswith(prefix):
        raise Failure("Submission key must be an unencrypted P-256 private key.")
    now = int(time.time())
    header = {"alg": "ES256", "kid": key_id, "typ": "JWT"}
    claims = {"iss": issuer, "iat": now, "exp": now + 600, "aud": "appstoreconnect-v1"}
    message = b".".join(b64(json.dumps(x, separators=(",", ":")).encode())
                        for x in (header, claims))
    # dgst takes the key from stdin and the message from a pipe descriptor.
    read_fd, write_fd = os.pipe()
    try:
        os.write(write_fd, message)
        os.close(write_fd)
        write_fd = None
        try:
            signed = subprocess.run(
                ["/usr/bin/openssl", "dgst", "-sha256", "-sign", "/dev/stdin",
                 f"/dev/fd/{read_fd}"], input=key, capture_output=True,
                pass_fds=(read_fd,), timeout=15, check=False)
            if signed.returncode:
                raise Failure("OpenSSL could not sign the API token.")
        except (OSError, subprocess.TimeoutExpired):
            raise Failure("OpenSSL signing failed or timed out.") from None
    finally:
        os.close(read_fd)
        if write_fd is not None:
            os.close(write_fd)
    return (message + b"." + b64(jose_signature(signed.stdout))).decode("ascii")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise Failure("Apple API redirect refused; no credentials were forwarded.")


class Client:
    def __init__(self, bearer, dry_run=True):
        self.bearer = bearer
        self.dry_run = dry_run
        self.deadline = time.monotonic() + 480
        self.calls = 0
        self.max_calls = 1000
        self.opener = urllib.request.build_opener(NoRedirect())

    def request(self, method, path, body=None):
        if self.dry_run and method != "GET":
            raise Failure("Dry run refused an API write.")
        url = urllib.parse.urljoin(ORIGIN, path)
        parsed = urllib.parse.urlsplit(url)
        if (parsed.scheme != "https" or parsed.netloc != "api.appstoreconnect.apple.com"
                or not parsed.path.startswith(("/v1/", "/v2/")) or parsed.fragment
                or any(ord(c) < 32 for c in url)):
            raise Failure("Untrusted Apple API URL refused.")
        self.calls += 1
        remaining = self.deadline - time.monotonic()
        if self.calls > self.max_calls or remaining <= 0:
            raise Failure("API request budget exhausted; rerun the dry run.")
        req = urllib.request.Request(url, method=method,
            data=None if body is None else json.dumps(body).encode(),
            headers={"Authorization": "Bearer " + self.bearer,
                     "Content-Type": "application/json", "Accept": "application/json"})
        try:
            with self.opener.open(req, timeout=min(30, remaining)) as response:
                chunks, size = [], 0
                while True:
                    if time.monotonic() > self.deadline:
                        raise Failure("API time budget exhausted; inspect state before retrying.")
                    chunk = response.read1(min(65536, MAX_BODY + 1 - size))
                    if not chunk:
                        break
                    chunks.append(chunk)
                    size += len(chunk)
                    if size > MAX_BODY:
                        raise Failure("Apple API response exceeds the size limit.")
                raw = b"".join(chunks)
                result = json.loads(raw) if raw else {}
                if not isinstance(result, dict):
                    raise Failure("Malformed Apple API response.")
                return result
        except urllib.error.HTTPError as error:
            error.close()
            raise ApiError(error.code) from None
        except (OSError, urllib.error.URLError, http.client.HTTPException):
            raise Failure("API transport failed; a write may have succeeded. Rerun the dry run before retrying.") from None
        except (ValueError, RecursionError):
            raise Failure("Malformed Apple API JSON response.") from None

    def one(self, path, optional=False):
        try:
            return self.request("GET", path)["data"]
        except ApiError as error:
            if optional and error.status == 404:
                return None
            raise

    def all(self, path, **query):
        path += ("&" if "?" in path else "?") + urllib.parse.urlencode({"limit": 200, **query})
        seen, rows = set(), []
        for _ in range(MAX_PAGES):
            if path in seen:
                raise Failure("Apple API pagination loop refused.")
            seen.add(path)
            response = self.request("GET", path)
            data = response.get("data")
            if not isinstance(data, list):
                raise Failure("Expected an Apple API resource list.")
            rows.extend(data)
            path = response.get("links", {}).get("next")
            if not path:
                return rows
            if not isinstance(path, str):
                raise Failure("Malformed Apple API pagination link.")
        raise Failure("Apple API pagination limit reached.")


def rid(row):
    return identifier(row["id"])


def attributes(row):
    return row.get("attributes", {})


def relationship(row, name):
    return row.get("relationships", {}).get(name, {}).get("data")


def link(kind, row_id):
    return {"data": {"type": kind, "id": identifier(row_id)}}


def payload(kind, row_id=None, attrs=None, relations=None):
    data = {"type": kind}
    if row_id is not None:
        data["id"] = identifier(row_id)
    if attrs is not None:
        data["attributes"] = attrs
    if relations is not None:
        data["relationships"] = relations
    return {"data": data}


def unique(rows, label):
    if len(rows) != 1:
        raise Failure(f"Expected exactly one {label}; found {len(rows)}. Resolve this in App Store Connect.")
    return rows[0]


def newest_build(api, app_id, version):
    trains = api.all("/v1/preReleaseVersions", **{
        "filter[app]": app_id, "filter[platform]": "MAC_OS", "filter[version]": version})
    candidates = []
    for train in trains:
        if attributes(train).get("platform") != "MAC_OS" or attributes(train).get("version") != version:
            continue
        for build in api.all("/v1/builds", **{
                "filter[app]": app_id, "filter[preReleaseVersion]": rid(train),
                "filter[processingState]": "VALID", "sort": "-uploadedDate"}):
            attrs = attributes(build)
            if (attrs.get("processingState") == "VALID" and attrs.get("expired") is False
                    and attrs.get("buildAudienceType") != "INTERNAL_ONLY"):
                try:
                    uploaded = dt.datetime.fromisoformat(attrs["uploadedDate"].replace("Z", "+00:00"))
                    if uploaded.tzinfo is None:
                        raise ValueError()
                except (KeyError, ValueError, TypeError):
                    raise Failure("Valid build has no usable upload timestamp.") from None
                candidates.append((uploaded, rid(build), build))
    if not candidates:
        return None
    return max(candidates, key=lambda row: (row[0], row[1]))[2]


def readiness(api, app, version):
    """Checks existence/readiness, not legal declarations or Apple's final validation."""
    app_id, version_id = rid(app), rid(version)
    primary = attributes(app).get("primaryLocale")
    infos = api.all(f"/v1/apps/{app_id}/appInfos")
    editable = [r for r in infos if attributes(r).get("appStoreState") in
                {"PREPARE_FOR_SUBMISSION", "DEVELOPER_REJECTED", "REJECTED", "METADATA_REJECTED"}]
    info = unique(editable if editable else infos, "app information record")
    privacy = api.all(f"/v1/appInfos/{rid(info)}/appInfoLocalizations")
    privacy_ok = any(attributes(r).get("locale") == primary
                     and valid_web_url(attributes(r).get("privacyPolicyUrl")) for r in privacy)
    schedule = api.one(f"/v1/apps/{app_id}/appPriceSchedule", optional=True)
    prices = api.all(f"/v1/appPriceSchedules/{rid(schedule)}/manualPrices") if schedule else []
    today = dt.date.today().isoformat()
    price_ok = any((not attributes(r).get("startDate") or attributes(r)["startDate"] <= today)
                   and (not attributes(r).get("endDate") or attributes(r)["endDate"] > today)
                   for r in prices)
    availability = api.one(f"/v1/apps/{app_id}/appAvailabilityV2", optional=True)
    territories = api.all(f"/v2/appAvailabilities/{rid(availability)}/territoryAvailabilities") if availability else []
    available = any(attributes(r).get("available") is True for r in territories)
    detail = api.one(f"/v1/appStoreVersions/{version_id}/appStoreReviewDetail", optional=True)
    contact = bool(detail) and all(isinstance(attributes(detail).get(k), str)
                                  and attributes(detail)[k].strip() for k in
                                  ("contactFirstName", "contactLastName", "contactPhone", "contactEmail"))
    localizations = api.all(f"/v1/appStoreVersions/{version_id}/appStoreVersionLocalizations")
    screenshots = False
    for locale in localizations:
        if attributes(locale).get("locale") != primary:
            continue
        sets = api.all(f"/v1/appStoreVersionLocalizations/{rid(locale)}/appScreenshotSets")
        for shot_set in sets:
            if attributes(shot_set).get("screenshotDisplayType") != "APP_DESKTOP":
                continue
            shots = api.all(f"/v1/appScreenshotSets/{rid(shot_set)}/appScreenshots")
            screenshots |= bool(shots) and all(
                attributes(s).get("assetDeliveryState", {}).get("state") == "COMPLETE" for s in shots)
    return [("Privacy policy URL in primary locale", privacy_ok),
            ("Current manual price configured (owner verifies 4.99 EUR tier)", price_ok),
            ("At least one available territory", available),
            ("Review contact fields present (values withheld)", contact),
            ("Primary-locale Mac screenshots uploaded and complete", screenshots)]


def valid_web_url(value):
    if not isinstance(value, str):
        return False
    try:
        parsed = urllib.parse.urlsplit(value)
        return parsed.scheme == "https" and bool(parsed.hostname) and not parsed.username
    except ValueError:
        return False


def draft_submission(api, app_id, version_id):
    drafts = []
    for submission in api.all(f"/v1/apps/{app_id}/reviewSubmissions"):
        attrs = attributes(submission)
        if attrs.get("state") in {"COMPLETE", "CANCELED"}:
            continue
        items = api.all(f"/v1/reviewSubmissions/{rid(submission)}/items", include="appStoreVersion")
        target = [item for item in items if relationship(item, "appStoreVersion") ==
                  {"type": "appStoreVersions", "id": version_id}]
        if target and attrs.get("state") in {"WAITING_FOR_REVIEW", "IN_REVIEW"}:
            raise Failure("This version is already submitted; no writes were made.")
        if attrs.get("platform") not in {None, "MAC_OS"} and not target:
            continue
        if attrs.get("state") != "READY_FOR_REVIEW" or (items and len(target) != len(items)):
            raise Failure("An active or unrelated review submission needs manual attention; no writes were made.")
        if len(items) > 1:
            raise Failure("Multiple review items need manual attention; no writes were made.")
        drafts.append((submission, bool(target)))
    if len(drafts) > 1:
        raise Failure("Multiple draft submissions need manual attention; no writes were made.")
    return drafts[0] if drafts else (None, False)


def run(api, version_string, submit=False):
    identifier(version_string)
    apps = api.all("/v1/apps", **{"filter[bundleId]": BUNDLE_ID})
    app = unique([a for a in apps if attributes(a).get("bundleId") == BUNDLE_ID], "Text³ app")
    versions = api.all(f"/v1/apps/{rid(app)}/appStoreVersions", **{
        "filter[platform]": "MAC_OS", "filter[versionString]": version_string})
    version = unique([v for v in versions if attributes(v).get("platform") == "MAC_OS"
                      and attributes(v).get("versionString") == version_string], "matching macOS store version")
    state = attributes(version).get("appStoreState")
    if state not in {"PREPARE_FOR_SUBMISSION", "READY_FOR_REVIEW", "DEVELOPER_REJECTED", "REJECTED", "METADATA_REJECTED"}:
        raise Failure("Version is not editable or is already submitted; no writes were made.")
    submission, has_item = draft_submission(api, rid(app), rid(version))
    build = newest_build(api, rid(app), version_string)
    checks = [("Valid, unexpired macOS build matching the requested version", build is not None)]
    checks += readiness(api, app, version)
    for label, ok in checks:
        print(f"{'OK' if ok else 'MISSING'}: {label}")
    print("MANUAL: owner must verify privacy answers, age rating, agreements, price and listing accuracy in App Store Connect.")
    if not all(ok for _, ok in checks):
        raise Failure("Readiness checklist is incomplete; no writes were made.")
    print(f"Plan: attach build {rid(build)} to version {version_string}; set MANUAL release; submit for review.")
    if not submit:
        print("Dry run complete: GET requests only; nothing changed.")
        return
    version_id = rid(version)
    # Do not silently replace a build in an existing review item after a partial run.
    attached = api.one(f"/v1/appStoreVersions/{version_id}/relationships/build")
    if has_item and (attached != {"type": "builds", "id": rid(build)}
                     or attributes(version).get("releaseType") != "MANUAL"):
        raise Failure("Existing review item differs from this plan; resolve it manually before submitting.")
    if not has_item:
        api.request("PATCH", f"/v1/appStoreVersions/{version_id}",
                    payload("appStoreVersions", version_id, {"releaseType": "MANUAL"}))
        api.request("PATCH", f"/v1/appStoreVersions/{version_id}/relationships/build", link("builds", rid(build)))
    if submission is None:
        submission = api.request("POST", "/v1/reviewSubmissions", payload("reviewSubmissions",
            attrs={"platform": "MAC_OS"}, relations={"app": link("apps", rid(app))}))["data"]
    submission_id = rid(submission)
    if not has_item:
        api.request("POST", "/v1/reviewSubmissionItems", payload("reviewSubmissionItems", relations={
            "reviewSubmission": link("reviewSubmissions", submission_id),
            "appStoreVersion": link("appStoreVersions", version_id)}))
    # Re-read immediately before the final write; never submit someone else's added item.
    items = api.all(f"/v1/reviewSubmissions/{submission_id}/items", include="appStoreVersion")
    if len(items) != 1 or relationship(items[0], "appStoreVersion") != {"type": "appStoreVersions", "id": version_id}:
        raise Failure("Review items changed; submission stopped. Inspect App Store Connect.")
    current = api.one(f"/v1/appStoreVersions/{version_id}")
    current_build = api.one(f"/v1/appStoreVersions/{version_id}/relationships/build")
    if (attributes(current).get("releaseType") != "MANUAL"
            or current_build != {"type": "builds", "id": rid(build)}):
        raise Failure("Release setting or attached build changed; submission stopped.")
    api.request("PATCH", f"/v1/reviewSubmissions/{submission_id}",
                payload("reviewSubmissions", submission_id, {"submitted": True}))
    print("Review submission sent. Release is MANUAL; the owner publishes after approval.")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, help="exact store and uploaded marketing version")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--dry-run", action="store_true", help="authenticated GET-only readiness check")
    mode.add_argument("--submit", action="store_true", help="owner-authorized submission; never publishes")
    parser.add_argument("--credentials-dir", default="~/.config/text3-signing")
    args = parser.parse_args(argv)
    try:
        identifier(args.version)
        bearer = token(*credentials(args.credentials_dir))
        run(Client(bearer, dry_run=args.dry_run), args.version, submit=args.submit)
        return 0
    except Failure as error:
        print(f"mas-submit: {error}", file=sys.stderr)
    except (KeyError, TypeError, AttributeError, ValueError, RecursionError):
        print("mas-submit: unexpected API data; stopped without retry. Inspect App Store Connect.", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
