#!/usr/bin/env python3
"""Build the Microsoft Store package of Text³ (#79, docs/RELEASE.md
"Microsoft Store (MSIX)"). Windows only; needs the Windows SDK (makeappx,
makepri; signtool for --test-sign).

    python scripts/make-msix.py [--target aarch64-pc-windows-msvc] [--no-build]
        [--identity-name NAME --publisher "CN=..." --publisher-display-name NAME]
        [--test-sign]

The release binary is built with the `store` feature (no update check, no
default-app offer or shell registration; the package declares the file
types instead). The package is unsigned: the Store signs it when it is
submitted. The identity values come from the owner's Partner Center
account (Product identity), from the options or TEXT3_MSIX_IDENTITY_NAME,
TEXT3_MSIX_PUBLISHER and TEXT3_MSIX_PUBLISHER_DISPLAY_NAME. Without them
the script uses placeholders that only work for a local test install.

--test-sign makes a throwaway self-signed certificate for the publisher
name, signs the package with it and writes the certificate (.cer, public
part only) next to the package; the private key is deleted. To install
that test package, trust the .cer once in Local Machine › Trusted People
(Import-Certificate -CertStoreLocation Cert:\\LocalMachine\\TrustedPeople),
then Add-AppxPackage. Never use it for anything but local testing.

Output: target/dist/text3-<version>-windows-<arch>.msix (+ .sha256).
"""

import argparse
import glob
import hashlib
import os
import platform
import re
import secrets
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MSIX = os.path.join(ROOT, "packaging", "windows", "msix")
PLACEHOLDER_NAME = "Text3.LocalTest.Placeholder"
PLACEHOLDER_PUBLISHER = "CN=Text3-Local-Test-Placeholder"
PLACEHOLDER_DISPLAY = "Text3 local test (placeholder)"
DOCS = ["LICENSE", "README.md", "PRIVACY.md"]
GROUPS = {"PlainText": "text", "Markdown": "markdown", "Code": "code", "Data": "data", "Web": "web"}


def run(*cmd, **kw):
    print("+", " ".join(str(c) for c in cmd), flush=True)
    subprocess.run([str(c) for c in cmd], check=True, cwd=ROOT, **kw)


def version():
    with open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8") as f:
        m = re.search(r'^version = "(\d+)\.(\d+)\.(\d+)', f.read(), re.M)
    if not m:
        sys.exit("version not found in Cargo.toml")
    # The Store needs four parts with the last one 0.
    return ".".join(m.groups()), ".".join(m.groups()) + ".0"


def arch_of(target):
    t = (target or platform.machine()).lower()
    if t.startswith(("aarch64", "arm64")):
        return "arm64", "aarch64"
    if t.startswith(("x86_64", "amd64", "x64")):
        return "x64", "x86_64"
    sys.exit(f"unsupported architecture: {t}")


def sdk_tool(name):
    """The newest Windows SDK copy of `name` for this machine."""
    if shutil.which(name):
        return shutil.which(name)
    host = "arm64" if platform.machine().lower() in ("arm64", "aarch64") else "x64"
    roots = [os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"),
             os.environ.get("ProgramFiles", r"C:\Program Files")]
    found = []
    for r in roots:
        for h in (host, "x64", "x86"):
            found += glob.glob(os.path.join(r, "Windows Kits", "10", "bin", "10.*", h, name))
    if not found:
        sys.exit(f"{name} not found: install the Windows SDK")

    def key(p):
        ver = re.search(r"\\(10\.[\d.]+)\\", p)
        return tuple(int(x) for x in ver.group(1).split(".")) if ver else ()
    return max(found, key=key)


def extensions():
    """The file types of text3_app::defaults, group by group."""
    with open(os.path.join(ROOT, "crates", "text3-app", "src", "defaults.rs"), encoding="utf-8") as f:
        src = f.read()
    body = src[src.index("pub fn extensions(self)"):]
    body = body[:body.index("\n    }\n")]
    out = {}
    for group, items in re.findall(r"Group::(\w+) => &\[(.*?)\]", body, re.S):
        out[GROUPS[group]] = re.findall(r'"([a-z0-9]+)"', items)
    if set(out) != set(GROUPS.values()) or not all(out.values()):
        sys.exit(f"could not read the file types from defaults.rs: {out}")
    return out


def manifest(ident, publisher, display, ver4, arch):
    with open(os.path.join(MSIX, "AppxManifest.xml"), encoding="utf-8") as f:
        text = f.read()
    langs = sorted(d for d in os.listdir(os.path.join(ROOT, "locales"))
                   if os.path.isfile(os.path.join(ROOT, "locales", d, "main.ftl")))
    # en-US first: the package's default language.
    langs.sort(key=lambda l: l != "en-US")
    lang_xml = "\n".join(f'    <Resource Language="{l}" />' for l in langs)
    types = []
    for name, exts in extensions().items():
        ft = "\n".join(f"              <uap:FileType>.{e}</uap:FileType>" for e in exts)
        types.append(
            f'        <uap:Extension Category="windows.fileTypeAssociation">\n'
            f'          <uap:FileTypeAssociation Name="text3{name}">\n'
            f"            <uap:DisplayName>Text³</uap:DisplayName>\n"
            f"            <uap:Logo>Assets\\DocumentLogo.png</uap:Logo>\n"
            f"            <uap:SupportedFileTypes>\n{ft}\n            </uap:SupportedFileTypes>\n"
            f"          </uap:FileTypeAssociation>\n"
            f"        </uap:Extension>")
    esc = lambda s: s.replace("&", "&amp;").replace("<", "&lt;").replace('"', "&quot;")
    for k, v in {"IDENTITY_NAME": esc(ident), "PUBLISHER": esc(publisher),
                 "PUBLISHER_DISPLAY_NAME": esc(display), "VERSION": ver4, "ARCH": arch,
                 "LANGUAGES": lang_xml, "FILE_TYPES": "\n".join(types)}.items():
        text = text.replace(f"@{k}@", v)
    if "@" in re.sub(r"<!--.*?-->", "", text, flags=re.S):
        sys.exit("unfilled value in the manifest")
    return text


def test_sign(msix_path, publisher):
    """Sign with a throwaway self-signed certificate (local tests only)."""
    signtool = sdk_tool("signtool.exe")
    with tempfile.TemporaryDirectory() as tmp:
        pfx = os.path.join(tmp, "test.pfx")
        cer = os.path.splitext(msix_path)[0] + "-test.cer"
        pw = secrets.token_hex(16)
        ps = (
            "$ErrorActionPreference='Stop';"
            f"$c = New-SelfSignedCertificate -Type Custom -Subject '{publisher}' "
            "-KeyUsage DigitalSignature -FriendlyName 'Text3 MSIX local test' "
            "-CertStoreLocation Cert:\\CurrentUser\\My "
            "-TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3','2.5.29.19={text}');"
            f"$p = ConvertTo-SecureString -String $env:T3PW -Force -AsPlainText;"
            f"Export-PfxCertificate -Cert $c -FilePath '{pfx}' -Password $p | Out-Null;"
            f"Export-Certificate -Cert $c -FilePath '{cer}' | Out-Null;"
            "Remove-Item -Path ('Cert:\\CurrentUser\\My\\' + $c.Thumbprint)"
        )
        env = dict(os.environ, T3PW=pw)
        run("powershell", "-NoProfile", "-Command", ps, env=env)
        print(f"+ {signtool} sign /fd SHA256 /f <throwaway pfx> /p <random> {msix_path}", flush=True)
        subprocess.run([signtool, "sign", "/fd", "SHA256", "/f", pfx, "/p", pw, msix_path],
                       check=True, cwd=ROOT)
    print(cer)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--target", help="Rust target triple (default: this machine)")
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--identity-name", default=os.environ.get("TEXT3_MSIX_IDENTITY_NAME"))
    ap.add_argument("--publisher", default=os.environ.get("TEXT3_MSIX_PUBLISHER"))
    ap.add_argument("--publisher-display-name",
                    default=os.environ.get("TEXT3_MSIX_PUBLISHER_DISPLAY_NAME"))
    ap.add_argument("--test-sign", action="store_true")
    a = ap.parse_args()
    if platform.system() != "Windows":
        sys.exit("make-msix.py runs on Windows (it needs the Windows SDK)")

    ver, ver4 = version()
    arch, rust_arch = arch_of(a.target)
    ident = a.identity_name or PLACEHOLDER_NAME
    publisher = a.publisher or PLACEHOLDER_PUBLISHER
    display = a.publisher_display_name or PLACEHOLDER_DISPLAY
    if ident == PLACEHOLDER_NAME:
        print("note: no Partner Center identity given; placeholder values (local tests only)",
              file=sys.stderr)

    target_dir = os.path.join(ROOT, "target", a.target, "release") if a.target else \
        os.path.join(ROOT, "target", "release")
    if not a.no_build:
        cmd = ["cargo", "build", "--release", "--locked", "-p", "text3-app", "--features", "store"]
        if a.target:
            cmd += ["--target", a.target]
        run(*cmd)
    exe = os.path.join(target_dir, "text3.exe")
    if not os.path.isfile(exe):
        sys.exit(f"{exe} not found")

    dist = os.path.join(ROOT, "target", "dist")
    stage = os.path.join(ROOT, "target", "msix", arch)
    shutil.rmtree(stage, ignore_errors=True)
    os.makedirs(stage)
    os.makedirs(dist, exist_ok=True)
    shutil.copy2(exe, os.path.join(stage, "text3.exe"))
    shutil.copytree(os.path.join(ROOT, "assets", "fonts"), os.path.join(stage, "fonts"))
    shutil.copytree(os.path.join(MSIX, "Assets"), os.path.join(stage, "Assets"))
    for d in DOCS:
        shutil.copy2(os.path.join(ROOT, d), os.path.join(stage, d))
    notices = os.path.join(stage, "THIRD_PARTY_NOTICES.md")
    run(sys.executable, "scripts/third-party-notices.py", notices, "--features", "store")
    with open(os.path.join(stage, "AppxManifest.xml"), "w", encoding="utf-8") as f:
        f.write(manifest(ident, publisher, display, ver4, arch))

    # Resource index: picks the logo for each scale and target size.
    makepri = sdk_tool("makepri.exe")
    with tempfile.TemporaryDirectory() as tmp:
        cfg = os.path.join(tmp, "priconfig.xml")
        run(makepri, "createconfig", "/cf", cfg, "/dq", "en-US", "/pv", "10.0.0", "/o")
        run(makepri, "new", "/pr", stage, "/cf", cfg, "/mn", os.path.join(stage, "AppxManifest.xml"),
            "/of", os.path.join(stage, "resources.pri"), "/o")

    out = os.path.join(dist, f"text3-{ver}-windows-{rust_arch}.msix")
    run(sdk_tool("makeappx.exe"), "pack", "/d", stage, "/p", out, "/o")
    if a.test_sign:
        test_sign(out, publisher)
    h = hashlib.sha256()
    with open(out, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    with open(out + ".sha256", "w", encoding="utf-8", newline="\n") as f:
        f.write(f"{h.hexdigest()}  {os.path.basename(out)}\n")
    print(out)


if __name__ == "__main__":
    main()
