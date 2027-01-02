#!/usr/bin/env python3
"""Build unsigned release packages for the current platform: a portable
archive (with the `text3-portable` marker) and an installer (Windows:
Inno Setup per-user setup.exe; macOS: .dmg; Linux: .deb).

Writes target/dist/text3-<version>-<os>-<arch>.(zip|tar.xz), a CycloneDX
SBOM (text3-<version>-<os>-<arch>.cdx.json) and a
.sha256 file next to it. The archive holds the program (Text³.app on
macOS), LICENSE, README.md, CHANGELOG.md and THIRD_PARTY_NOTICES.md.

Nothing is signed or published: publishing a release needs the owner's
approval and, for installers, signing certificates (docs/RELEASE.md).

Usage: scripts/package.py [--no-build]

TEXT3_CARGO_FEATURES: the app's Cargo features of the build (as for
scripts/macos-bundle.sh). With --no-build, set it as it was for the build,
so the notices and the SBOM list what the binary holds.
"""

import hashlib
import json
import os
import platform
import plistlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = ["LICENSE", "README.md", "CHANGELOG.md"]



# Libraries winit and glutin open at run time (X11, Wayland, EGL/GL).
DLOPEN_DEPENDS = [
    "libxkbcommon0",
    "libxkbcommon-x11-0",
    "libx11-6",
    "libx11-xcb1",
    "libxcursor1",
    "libxi6",
    "libegl1",
    "libwayland-client0",
    "libwayland-cursor0",
    "libwayland-egl1",
    # Mesa's drivers, software drawing included: Ubuntu 22.04's libegl1 only
    # recommends them, and without one no window opens (#1282).
    "libgl1-mesa-dri",
]

def run(*cmd):
    subprocess.run(cmd, check=True, cwd=ROOT)


# Waits between tries of a flaky command: five tries over about two
# minutes (#513).
RETRY_DELAYS = (5, 15, 30, 60)


def pause(seconds):
    """The wait between tries (replaced in tests; patching time.sleep would
    also catch subprocess's own polling)."""
    time.sleep(seconds)


def run_retrying(*cmd, delays=RETRY_DELAYS, cleanup=None, capture=False):
    """Run `cmd`, trying again after each wait in `delays`. hdiutil on CI
    runners sometimes fails with "Resource temporarily unavailable" while
    an image detached a moment ago is still busy (#513). `cleanup()` runs
    after every failed try. With `capture`, return the standard output."""
    for i in range(len(delays) + 1):
        try:
            done = subprocess.run(
                cmd, check=True, cwd=ROOT, stdout=subprocess.PIPE if capture else None,
                text=True,
            )
            return done.stdout if capture else None
        except subprocess.CalledProcessError:
            if cleanup:
                cleanup()
            if i == len(delays):
                raise
            print(
                f"{cmd[0]} {cmd[1]} failed, retry {i + 1} of {len(delays)} in {delays[i]} s",
                file=sys.stderr, flush=True,
            )
            pause(delays[i])


def run_quietly(cmd, capture=False):
    """Run a diagnostic or cleanup command that must not stop packaging:
    no check, at most 60 s. None when it timed out."""
    try:
        return subprocess.run(
            cmd, check=False, cwd=ROOT, timeout=60,
            stdout=subprocess.PIPE if capture else None,
            stderr=subprocess.PIPE if capture else None,
        )
    except subprocess.TimeoutExpired:
        print(f"{' '.join(cmd)} timed out after 60 s", file=sys.stderr, flush=True)
        return None


def hdiutil_mounts(images):
    """The disks (/dev/diskN) where any of `images` is attached. Only the
    image's own disk: detaching it also detaches the APFS container disk
    macOS adds after it."""
    out = run_quietly(["hdiutil", "info", "-plist"], capture=True)
    if out is None:
        return []
    try:
        info = plistlib.loads(out.stdout)
    except Exception:
        return []
    ours = {os.path.realpath(p) for p in images}
    devices = []
    for image in info.get("images", []):
        if os.path.realpath(image.get("image-path", "")) not in ours:
            continue
        for entity in image.get("system-entities", []):
            m = re.match(r"/dev/disk\d+", entity.get("dev-entry", ""))
            if m:
                if m.group(0) not in devices:
                    devices.append(m.group(0))
                break
    return devices


def hdiutil_cleanup(images=(), outputs=(), with_diskutil=False):
    """After a failed hdiutil (or `diskutil image`) call: log `hdiutil
    info`, flush writes, force-detach `images` (only ours; with
    `diskutil eject force` where diskutil makes the DMG, #515) and remove
    partial `outputs`. `hdiutil info` lists images either tool attached,
    and prints no deprecation warning."""
    print("hdiutil info after the failure:", file=sys.stderr, flush=True)
    info = run_quietly(["hdiutil", "info"], capture=True)
    if info is not None:
        text = (info.stdout + info.stderr).decode(errors="replace")
        print(text, file=sys.stderr, flush=True)
    subprocess.run(["sync"], check=False)
    for device in hdiutil_mounts(images) if images else []:
        if with_diskutil:
            run_quietly(["diskutil", "eject", "force", device])
        else:
            run_quietly(["hdiutil", "detach", device, "-force"])
    for path in outputs:
        if os.path.exists(path):
            os.remove(path)


def hdiutil(*args, images=(), outputs=(), capture=False):
    """`hdiutil args` with retries; `images` are the disk images the call
    may leave attached, `outputs` the files it writes."""
    return run_retrying(
        "hdiutil", *args, capture=capture,
        cleanup=lambda: hdiutil_cleanup(images, outputs),
    )


def use_diskutil():
    """Whether to make the DMG with `diskutil image` (#515): on macOS 27
    hdiutil prints deprecation warnings and points to it. Systems without
    it (older GitHub runners) keep hdiutil; TEXT3_DMG_TOOL=hdiutil or
    =diskutil chooses."""
    choice = os.environ.get("TEXT3_DMG_TOOL", "")
    if choice in ("hdiutil", "diskutil"):
        return choice == "diskutil"
    out = run_quietly(["diskutil", "image", "create", "from", "--help"], capture=True)
    return out is not None and out.returncode == 0 and b"ULMO" in out.stdout


def diskutil(*args, images=(), outputs=(), capture=False):
    """`diskutil args` with the same retries and cleanup as hdiutil's."""
    return run_retrying(
        "diskutil", *args, capture=capture,
        cleanup=lambda: hdiutil_cleanup(images, outputs, with_diskutil=True),
    )


def version():
    with open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8") as f:
        m = re.search(r'^version = "([^"]+)"', f.read(), re.M)
    if not m:
        sys.exit("version not found in Cargo.toml")
    return m.group(1)


def target_name():
    system = {"Darwin": "macos", "Windows": "windows", "Linux": "linux"}.get(
        platform.system(), platform.system().lower()
    )
    machine = platform.machine().lower()
    arch = {"amd64": "x86_64", "x64": "x86_64", "arm64": "aarch64"}.get(machine, machine)
    return system, arch


def add_tree(zf, src, arc):
    """Add a folder to a zip, keeping the executable bit (for Text³.app)."""
    for dirpath, _, files in os.walk(src):
        for name in sorted(files):
            path = os.path.join(dirpath, name)
            rel = os.path.join(arc, os.path.relpath(path, src)).replace(os.sep, "/")
            info = zipfile.ZipInfo.from_file(path, rel)
            info.compress_type = zipfile.ZIP_DEFLATED
            with open(path, "rb") as f:
                zf.writestr(info, f.read(), compresslevel=9)


def seven_zip():
    """7-Zip, or None. The CI runners of Windows and macOS have it; there
    its absence is an error, or the packages would grow unnoticed (#1176)."""
    tool = shutil.which("7z")
    if not tool and os.environ.get("CI"):
        raise SystemExit("7-Zip (7z) is not on this runner; the zip would be larger")
    return tool


def zip_with_7zip(tool, src, arc, archive):
    """The same zip as `add_tree` makes, packed harder by 7-Zip (#1150).
    Deflate still, so that Windows Explorer opens it, and names in UTF-8 for
    `Text³.app`. The result is read back: the same files with the same
    content, programs still executable, or it is an error."""
    parent = tempfile.mkdtemp(dir=os.path.dirname(archive))
    try:
        shutil.copytree(src, os.path.join(parent, arc))
        # 7-Zip adds to a zip that is there already.
        if os.path.exists(archive):
            os.remove(archive)
        subprocess.run(
            [tool, "a", "-tzip", "-mm=Deflate", "-mx=9", "-mfb=258", "-mpass=15", "-mcu=on", "-bd", archive, arc],
            check=True, cwd=parent)
    finally:
        shutil.rmtree(parent)
    wanted = {}
    for dirpath, _, files in os.walk(src):
        for name in files:
            path = os.path.join(dirpath, name)
            wanted[os.path.join(arc, os.path.relpath(path, src)).replace(os.sep, "/")] = path
    with zipfile.ZipFile(archive) as zf:
        entries = [i for i in zf.infolist() if not i.is_dir()]
        if sorted(i.filename for i in entries) != sorted(wanted):
            raise SystemExit("7-Zip packed other files than the package has")
        for entry in entries:
            if entry.compress_type not in (zipfile.ZIP_DEFLATED, zipfile.ZIP_STORED):
                raise SystemExit(f"{entry.filename}: packed in a way Windows Explorer cannot open")
            with open(wanted[entry.filename], "rb") as f:
                if f.read() != zf.read(entry):
                    raise SystemExit(f"{entry.filename}: differs from the package's file")
                # Unix permissions count only in an entry made by Unix (3).
                mode = entry.external_attr >> 16 if entry.create_system == 3 else 0
                if os.name != "nt" and os.fstat(f.fileno()).st_mode & 0o111 & ~mode:
                    raise SystemExit(f"{entry.filename}: not executable in the zip")


def checksum(path):
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            digest.update(chunk)
    base = os.path.basename(path)
    with open(path + ".sha256", "w", encoding="utf-8", newline="\n") as f:
        f.write(f"{digest.hexdigest()}  {base}\n")
    print(path)


def find_iscc():
    """Inno Setup's compiler: on PATH, in its default folder, or installed
    with Chocolatey on CI runners."""
    for c in [
        shutil.which("iscc"),
        r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
        r"C:\Program Files\Inno Setup 6\ISCC.exe",
    ]:
        if c and os.path.isfile(c):
            return c
    if os.environ.get("CI") and shutil.which("choco"):
        subprocess.run(["choco", "install", "innosetup", "-y", "--no-progress"], check=True)
        return find_iscc_installed()
    return None


def find_iscc_installed():
    for c in [r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe", r"C:\Program Files\Inno Setup 6\ISCC.exe"]:
        if os.path.isfile(c):
            return c
    return None


def windows_installer(ver, stage, dist, name):
    iscc = find_iscc()
    if not iscc:
        print("Inno Setup not found; skipping the Windows installer", file=sys.stderr)
        return None
    out = name + "-setup"
    run(
        iscc,
        f"/DAppVersion={ver}",
        f"/DSourceDir={stage}",
        f"/DOutputDir={dist}",
        f"/DOutputName={out}",
        f"/DRepoRoot={ROOT}",
        os.path.join(ROOT, "packaging", "windows", "text3.iss"),
    )
    return os.path.join(dist, out + ".exe")


APP = "Text³.app"
VOLUME = "Text³"

# Finder layout of the DMG window: 660x400 of content with the artwork
# panel on the left (packaging/macos/dmg-background.tiff) and the app and
# the Applications link on white, an arrow between them. Nothing else is
# in the window: the license and notices are inside the app bundle.
DMG_LAYOUT = """
tell application "Finder"
  tell disk "{volume}"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    try
      set pathbar visible of container window to false
    end try
    set the bounds of container window to {{200, 120, 860, {bottom}}}
    set opts to the icon view options of container window
    set arrangement of opts to not arranged
    set icon size of opts to 112
    set text size of opts to 13
    set shows item info of opts to false
    set background picture of opts to file ".background:background.tiff"
    set position of item "{app}" of container window to {{330, 190}}
    set position of item "Applications" of container window to {{550, 190}}
    -- Finder may widen the window while the view changes: set it again.
    set the bounds of container window to {{200, 120, 860, {bottom}}}
    update without registering applications
    delay 1
    close
  end tell
end tell
"""


def sign_app(app):
    """Seal `app`: ad-hoc by default (#166), or with the Developer ID in
    TEXT3_SIGN_IDENTITY, hardened runtime and a secure timestamp (#174)."""
    identity = os.environ.get("TEXT3_SIGN_IDENTITY")
    if identity:
        run("codesign", "--force", "--options", "runtime", "--timestamp",
            "--sign", identity, app)
    else:
        run("codesign", "--force", "--sign", "-", "--timestamp=none", app)
    run("codesign", "--verify", "--strict", app)


def notary_args():
    """notarytool credentials from TEXT3_NOTARY_KEY (path to the App Store
    Connect API key), TEXT3_NOTARY_KEY_ID and TEXT3_NOTARY_ISSUER, or None
    when not notarizing."""
    key = os.environ.get("TEXT3_NOTARY_KEY")
    if not key:
        return None
    return ["--key", key, "--key-id", os.environ["TEXT3_NOTARY_KEY_ID"],
            "--issuer", os.environ["TEXT3_NOTARY_ISSUER"]]


# How long Apple may take to decide about one file.
NOTARY_LIMIT = 30 * 60


def notarytool(*args):
    """Run notarytool; returns whether it succeeded and its JSON answer, {}
    when it gave none."""
    out = subprocess.run(["xcrun", "notarytool", *args, "--output-format", "json", *notary_args()],
                         capture_output=True, text=True)
    print(out.stdout, out.stderr, sep="\n", flush=True)
    try:
        return out.returncode == 0, json.loads(out.stdout)
    except ValueError:
        return False, {}


def notarize(path):
    """Submit `path` (.zip or .dmg) to Apple's notary service and wait.
    Fails the build unless Apple accepts it. A lost connection is no verdict
    (#1228): the upload is sent again, and the wait goes on for the same
    submission. A refusal fails at once."""
    status = None
    for wait in (0,) + RETRY_DELAYS:
        if wait:
            pause(wait)
        sent, answer = notarytool("submit", path)
        sub = answer.get("id")
        if sent and sub:
            break
    else:
        raise SystemExit(f"notarization of {path} failed: it could not be sent")
    deadline = time.monotonic() + NOTARY_LIMIT
    for wait in (0,) + RETRY_DELAYS:
        if wait:
            pause(wait)
        left = int(deadline - time.monotonic())
        if left <= 0:
            break
        _, answer = notarytool("wait", sub, "--timeout", f"{left}s")
        status = answer.get("status")
        if status == "Accepted":
            return
        if status in ("Invalid", "Rejected"):
            subprocess.run(["xcrun", "notarytool", "log", sub, *notary_args()], check=False)
            break
    raise SystemExit(f"notarization of {path} failed: {status or 'no answer'} (submission {sub})")


def detach_image(image, with_diskutil=False):
    """Detach `image`, looking its disk up again right before every try:
    once it is gone, macOS can give the same /dev/diskN to another disk.
    With `with_diskutil`, `diskutil eject` detaches (#515)."""
    for wait in (0,) + RETRY_DELAYS:
        if wait:
            if not hdiutil_mounts([image]):
                return
            pause(wait)
        devices = hdiutil_mounts([image])
        if not devices:
            return
        if with_diskutil:
            run_quietly(["diskutil", "eject", devices[0]], capture=True)
        else:
            run_quietly(["hdiutil", "detach", devices[0], "-quiet"])
    if hdiutil_mounts([image]):
        print(f"{image} is still attached; forcing the detach", file=sys.stderr, flush=True)
        hdiutil_cleanup(images=(image,), with_diskutil=with_diskutil)


def dmg_layout(rw, with_diskutil=False):
    """Apply the window layout to the read-write image `rw`. Needs Finder
    (a logged-in session); on failure the DMG keeps Finder's default
    layout, which still works."""
    # Captured to keep the mount listing out of the log.
    if with_diskutil:
        diskutil("image", "attach", rw, images=(rw,), capture=True)
    else:
        hdiutil(
            "attach", "-readwrite", "-noverify", "-noautoopen", rw, images=(rw,), capture=True
        )
    try:
        # 400 pt of content plus the 32 pt title bar (bounds include it).
        bottom = 120 + 432
        script = DMG_LAYOUT.format(volume=VOLUME, app=APP, bottom=bottom)
        subprocess.run(["osascript", "-e", script], check=True, timeout=60)
        return True
    except (subprocess.CalledProcessError, subprocess.TimeoutExpired, OSError) as e:
        print(f"DMG window layout skipped ({e}); default layout kept", file=sys.stderr)
        return False
    finally:
        subprocess.run(["sync"], check=False)
        detach_image(rw, with_diskutil)


def macos_dmg(stage_app, dist, name, notices):
    tmp = os.path.join(dist, name + "-dmg")
    shutil.rmtree(tmp, ignore_errors=True)
    os.makedirs(tmp)
    app = os.path.join(tmp, APP)
    shutil.copytree(stage_app, app, symlinks=True)
    os.symlink("/Applications", os.path.join(tmp, "Applications"))
    # The documents go inside the bundle, so the window shows only the app
    # and Applications; the bundle is sealed again afterwards (#166).
    res = os.path.join(app, "Contents", "Resources")
    for doc in DOCS:
        shutil.copy2(os.path.join(ROOT, doc), os.path.join(res, doc))
    shutil.copy2(notices, os.path.join(res, "THIRD_PARTY_NOTICES.md"))
    sign_app(app)
    os.makedirs(os.path.join(tmp, ".background"))
    shutil.copy2(
        os.path.join(ROOT, "packaging", "macos", "dmg-background.tiff"),
        os.path.join(tmp, ".background", "background.tiff"),
    )
    dmg = os.path.join(dist, name + ".dmg")
    rw = os.path.join(dist, name + "-rw.dmg")
    for f in (dmg, rw):
        if os.path.exists(f):
            os.remove(f)
    # The same steps with either tool: a read-write image of the folder,
    # the window layout, then the compressed image. `diskutil image`
    # (macOS 27 and later, #515) makes an APFS volume, hdiutil HFS+; both
    # open on macOS 11, which Text³ needs.
    with_diskutil = use_diskutil()
    print(f"DMG made with {'diskutil image' if with_diskutil else 'hdiutil'}", flush=True)
    if with_diskutil:
        # Output captured (the progress on standard error stays).
        diskutil(
            "image", "create", "from", "--format", "RAW", "--volumeName", VOLUME, tmp, rw,
            images=(rw,), outputs=(rw,), capture=True,
        )
    else:
        hdiutil(
            "create", "-volname", VOLUME, "-srcfolder", tmp, "-ov", "-format", "UDRW", rw,
            images=(rw,), outputs=(rw,),
        )
    if os.environ.get("TEXT3_DMG_LAYOUT", "1") != "0":
        dmg_layout(rw, with_diskutil)
    # LZMA (ULMO, macOS 10.15 and later): about a third smaller than zlib
    # (UDZO); Text³ needs macOS 11 (#310).
    if with_diskutil:
        diskutil(
            "image", "create", "from", "--format", "ULMO", rw, dmg,
            images=(rw, dmg), outputs=(dmg,), capture=True,
        )
    else:
        hdiutil(
            "convert", rw, "-format", "ULMO", "-o", dmg, "-ov", images=(rw, dmg), outputs=(dmg,)
        )
    os.remove(rw)
    shutil.rmtree(tmp)
    identity = os.environ.get("TEXT3_SIGN_IDENTITY")
    if identity:
        run("codesign", "--force", "--timestamp", "--sign", identity, dmg)
    if notary_args():
        notarize(dmg)
        run("xcrun", "stapler", "staple", dmg)
    return dmg


# Mirrors LINUX_SIZES in scripts/make-icons.py.
LINUX_ICON_SIZES = (16, 22, 24, 32, 48, 64, 128, 256, 512)


def linux_modes(root, program):
    """Set package modes explicitly, independent of source modes and umask."""
    for directory, dirs, files in os.walk(root):
        os.chmod(directory, 0o755)
        for name in dirs + files:
            path = os.path.join(directory, name)
            if os.path.islink(path):
                raise ValueError(f"unexpected symlink in Linux package: {path}")
            if name in files:
                mode = 0o755 if os.path.relpath(path, root) == program else 0o644
                os.chmod(path, mode)


def linux_archive(stage, archive, arcname):
    linux_modes(stage, "text3")
    with tarfile.open(archive, "w:xz", preset=9) as tf:
        tf.add(stage, arcname=arcname)


def linux_deb(ver, arch, dist, notices):
    deb_arch = {"x86_64": "amd64", "aarch64": "arm64"}.get(arch, arch)
    root = os.path.join(dist, "deb-root")
    shutil.rmtree(root, ignore_errors=True)
    def p(*parts):
        path = os.path.join(root, *parts)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        return path
    shutil.copy2(os.path.join(ROOT, "target", "release", "text3"), p("usr", "bin", "text3"))
    os.chmod(p("usr", "bin", "text3"), 0o755)
    # The app icon in every hicolor size scripts/make-icons.py draws, and
    # the scalable SVG. dpkg's trigger on /usr/share/icons/hicolor
    # (gtk-update-icon-cache) refreshes the icon cache after install.
    for n in LINUX_ICON_SIZES:
        shutil.copy2(
            os.path.join(ROOT, "packaging", "icons", f"text3-{n}.png"),
            p("usr", "share", "icons", "hicolor", f"{n}x{n}", "apps", "io.github.zanttux.text3.png"),
        )
    shutil.copy2(
        os.path.join(ROOT, "packaging", "icons", "text3.svg"),
        p("usr", "share", "icons", "hicolor", "scalable", "apps", "io.github.zanttux.text3.svg"),
    )
    shutil.copy2(
        os.path.join(ROOT, "packaging", "linux", "io.github.zanttux.text3.desktop"),
        p("usr", "share", "applications", "io.github.zanttux.text3.desktop"),
    )
    # What software centres show about the app (#378).
    shutil.copy2(
        os.path.join(ROOT, "packaging", "linux", "io.github.zanttux.text3.metainfo.xml"),
        p("usr", "share", "metainfo", "io.github.zanttux.text3.metainfo.xml"),
    )
    shutil.copy2(os.path.join(ROOT, "LICENSE"), p("usr", "share", "doc", "text3", "copyright"))
    shutil.copytree(os.path.join(ROOT, "assets", "fonts"), p("usr", "share", "text3", "fonts"))
    shutil.copy2(notices, p("usr", "share", "doc", "text3", "THIRD_PARTY_NOTICES.md"))
    depends = "libc6, libgcc-s1"
    if shutil.which("dpkg-shlibdeps"):
        # dpkg-shlibdeps wants a debian/control next to it.
        os.makedirs(os.path.join(root, "debian"), exist_ok=True)
        with open(os.path.join(root, "debian", "control"), "w") as f:
            f.write("Source: text3\n\nPackage: text3\nArchitecture: any\n")
        r = subprocess.run(
            ["dpkg-shlibdeps", "-O", "usr/bin/text3"], cwd=root, capture_output=True, text=True
        )
        shutil.rmtree(os.path.join(root, "debian"))
        if r.returncode == 0 and "shlibs:Depends=" in r.stdout:
            depends = r.stdout.split("shlibs:Depends=", 1)[1].strip()
    # The window library loads these with dlopen, so dpkg-shlibdeps cannot
    # see them; without them Text³ stops at start on minimal installs (#211).
    depends += ", " + ", ".join(DLOPEN_DEPENDS)
    size_kb = sum(
        os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(root) for f in fs
    ) // 1024
    with open(p("DEBIAN", "control"), "w") as f:
        f.write(
            "Package: text3\n"
            f"Version: {ver}\n"
            f"Architecture: {deb_arch}\n"
            "Maintainer: Text³ project <https://github.com/Zanttux/text3>\n"
            f"Installed-Size: {size_kb}\n"
            f"Depends: {depends}\n"
            # Print… and Export as PDF… load GTK 3 when used (#538);
            # rfd uses zenity when the portal file chooser fails (#1237).
            # Links, Show in Folder and default apps run xdg-utils (#1215).
            "Recommends: libgtk-3-0t64 | libgtk-3-0, xdg-desktop-portal-gtk, zenity, xdg-utils\n"
            "Section: editors\n"
            # Installing text3 replaces the earlier versions' package.
            "Conflicts: sanain\n"
            "Replaces: sanain\n"
            "Priority: optional\n"
            "Homepage: https://github.com/Zanttux/text3\n"
            "Description: Native text editor for text, code, Markdown and data\n"
            " Text³ is a fast, offline text editor with tabs, Markdown preview,\n"
            " data views, comparison and a log viewer for very large files.\n"
        )
    deb = os.path.join(dist, f"text3_{ver}_{deb_arch}.deb")
    # xz -9 instead of dpkg-deb's default (zstd on Ubuntu): about 30 %
    # smaller; every dpkg reads it (#310).
    linux_modes(root, os.path.join("usr", "bin", "text3"))
    run("dpkg-deb", "--root-owner-group", "-Zxz", "-z9", "--build", root, deb)
    shutil.rmtree(root)
    return deb


def cargo_features():
    """`--features` arguments for the build and the lists of its crates."""
    features = os.environ.get("TEXT3_CARGO_FEATURES", "")
    return ["--features", features] if features else []


def shipped_lists(notices, sbom, host):
    """Third-party notices and the SBOM of what was built."""
    features = cargo_features()
    run(sys.executable, "scripts/third-party-notices.py", notices, *features)
    run(sys.executable, "scripts/sbom.py", sbom, "--target", host, *features)


def main():
    build = "--no-build" not in sys.argv[1:]
    ver = version()
    system, arch = target_name()
    name = f"text3-{ver}-{system}-{arch}"
    dist = os.path.join(ROOT, "target", "dist")
    stage = os.path.join(dist, name)
    shutil.rmtree(stage, ignore_errors=True)
    os.makedirs(stage)

    if system == "macos":
        # Builds the release binary and wraps it in Text³.app.
        if not build:
            os.environ["TEXT3_NO_BUILD"] = "1"
        run("sh", "scripts/macos-bundle.sh", "release")
        shutil.copytree(
            os.path.join(ROOT, "target", "release", "Text³.app"),
            os.path.join(stage, "Text³.app"),
            symlinks=True,
        )
    else:
        if build:
            run("cargo", "build", "--release", "--locked", "-p", "text3-app", *cargo_features())
        exe = "text3.exe" if system == "windows" else "text3"
        shutil.copy2(os.path.join(ROOT, "target", "release", exe), os.path.join(stage, exe))
        # Bundled editor fonts with their licences (#176); macOS has them in
        # the bundle (scripts/macos-bundle.sh).
        shutil.copytree(os.path.join(ROOT, "assets", "fonts"), os.path.join(stage, "fonts"))

    for doc in DOCS:
        shutil.copy2(os.path.join(ROOT, doc), os.path.join(stage, doc))
    notices = os.path.join(stage, "THIRD_PARTY_NOTICES.md")
    # Software bill of materials for this platform's build, next to the
    # packages (CycloneDX JSON).
    host = next(
        line.split(":", 1)[1].strip()
        for line in subprocess.run(
            ["rustc", "-vV"], check=True, capture_output=True, text=True
        ).stdout.splitlines()
        if line.startswith("host:")
    )
    sbom = os.path.join(dist, name + ".cdx.json")
    shipped_lists(notices, sbom, host)
    checksum(sbom)

    # Installer first, from the stage without the portable marker.
    installer = None
    if system == "windows":
        installer = windows_installer(ver, stage, dist, name)
    elif system == "macos":
        installer = macos_dmg(os.path.join(stage, "Text³.app"), dist, name, notices)
    elif system == "linux" and shutil.which("dpkg-deb"):
        installer = linux_deb(ver, arch, dist, notices)
    if installer:
        checksum(installer)

    # Signed builds: notarize the app of the portable archive and staple the
    # ticket to it, so it opens offline too (the DMG has its own ticket).
    if system == "macos" and notary_args():
        app = os.path.join(stage, "Text³.app")
        submission = os.path.join(dist, name + "-notarize.zip")
        run("ditto", "-c", "-k", "--keepParent", app, submission)
        notarize(submission)
        os.remove(submission)
        run("xcrun", "stapler", "staple", app)

    # Portable archive: the marker keeps settings and data next to the app.
    with open(os.path.join(stage, "text3-portable"), "w", encoding="utf-8") as f:
        f.write(
            "This file makes Text³ portable: settings, crash recovery and local\n"
            "history are kept in the data folder next to it. Delete it to use\n"
            "your user profile instead.\n"
        )
    portable = name + "-portable"
    if system == "linux":
        # xz: about 30 % smaller than gzip; GNU tar unpacks it with plain
        # `tar xf` (#310).
        archive = os.path.join(dist, portable + ".tar.xz")
        linux_archive(stage, archive, portable)
    else:
        archive = os.path.join(dist, portable + ".zip")
        seven = seven_zip()
        if seven:
            zip_with_7zip(seven, stage, portable, archive)
        else:
            with zipfile.ZipFile(archive, "w") as zf:
                add_tree(zf, stage, portable)
    checksum(archive)
    shutil.rmtree(stage)
    return 0


if __name__ == "__main__":
    sys.exit(main())
