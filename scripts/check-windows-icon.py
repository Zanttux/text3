#!/usr/bin/env python3
"""Check that the Windows installer and program carry the Text³ icon (#313)
and that the program carries its application manifest (#533).

Without arguments (every CI run, any platform):
  - packaging/windows/text3.iss sets SetupIconFile and UninstallDisplayIcon,
    and SetupIconFile names an .ico that exists in the repository;
  - packaging/windows/text3.rc embeds an .ico that exists;
  - text3.rc embeds packaging/windows/text3.exe.manifest as the program's
    manifest (RT_MANIFEST 1), and that manifest asks for Common Controls 6
    (themed system dialogs, LoadIconWithScaleDown), per-monitor V2 DPI
    awareness, long paths, Windows 10/11 as supported OS and asInvoker;
  - every Square44x44Logo.targetsize-N.png of the MSIX has its
    _altform-unplated and _altform-lightunplated copies, all N x N px;
  - that .ico holds every size Windows 11 asks for at 100 to 200 %
    scale and at 175 %, and the taskbar's at 250 and 300 % (16, 20, 24,
    28, 30, 32, 36, 40, 42, 48, 60, 64, 72 and 256 px; without an exact
    size Windows stretches the nearest image, #321, #598), and every size below
    256 px is a classic bitmap (DIB): Windows showed no icon for the
    installer with PNG-compressed small sizes (#313), and each image is
    as large as its directory entry says;
  - text3.rc embeds the document icon as resource 2 (the file icon,
    DefaultIcon "text3.exe",-2, #725) from an .ico with the sizes Explorer
    shows files at (16, 20, 24, 32, 40, 48, 64 and 256 px), same rules.

With paths (the Package workflow, after building): each .exe, or text3.exe
inside each .zip or .msix, must hold an icon group with the same sizes,
smaller ones as bitmaps; a text3.exe must also hold the document icon
group 2 and a manifest with the entries above. This reads the PE resources directly, so it runs anywhere.

Usage: python3 scripts/check-windows-icon.py [setup.exe | portable.zip |
       package.msix | text3.exe ...]
"""
import os
import re
import struct
import sys
import lzma
import xml.etree.ElementTree as ET
import zipfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ISS = os.path.join(ROOT, "packaging", "windows", "text3.iss")
RC = os.path.join(ROOT, "packaging", "windows", "text3.rc")
# Mirrors ICO_SIZES and MSIX_TARGET_SIZES in scripts/make-icons.py (128 px
# is in the .ico too but Windows never asks for it).
SIZES = (16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 256)
# Mirrors DOCUMENT_ICO_SIZES in scripts/make-icons.py.
DOCUMENT_SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
DOCUMENT_ICON_ID = 2
MSIX_TARGET_SIZES = (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256)
MSIX_ASSETS = os.path.join(ROOT, "packaging", "windows", "msix", "Assets")
PNG = b"\x89PNG\r\n\x1a\n"
RT_ICON, RT_GROUP_ICON, RT_MANIFEST = 3, 14, 24
# Windows 10 and 11 in <supportedOS>.
WINDOWS_10 = "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"
ASM_V1 = "{urn:schemas-microsoft-com:asm.v1}"
ASM_V3 = "{urn:schemas-microsoft-com:asm.v3}"
COMPAT = "{urn:schemas-microsoft-com:compatibility.v1}"
SMI_2016 = "{http://schemas.microsoft.com/SMI/2016/WindowsSettings}"


def image_size(data):
    """(width, height) of a PNG or a classic icon bitmap (DIB), else None."""
    if data.startswith(PNG) and len(data) >= 24:
        return struct.unpack_from(">II", data, 16)
    if data[:4] == b"\x28\0\0\0" and len(data) >= 12:
        w, h = struct.unpack_from("<ii", data, 4)
        return w, abs(h) // 2  # the height counts the AND mask too
    return None


def image_problems(images, where, sizes=SIZES):
    """images: [(size, data)] -> list of problems."""
    out = []
    have = {n for n, _ in images}
    for n in sizes:
        if n not in have:
            out.append(f"{where}: no {n} px image")
    for n, data in images:
        if n < 256 and data.startswith(PNG):
            out.append(f"{where}: {n} px image is PNG-compressed, not a bitmap")
        elif not data.startswith(PNG) and data[:4] != b"\x28\0\0\0":
            out.append(f"{where}: {n} px image is neither a bitmap nor a PNG")
            continue
        size = image_size(data)
        if size != (n, n):
            out.append(f"{where}: {n} px entry holds a {size[0]}x{size[1]} image" if size
                       else f"{where}: {n} px image is truncated")
    return out


def manifest_problems(data, where):
    """Problems with an application manifest (bytes) -> list of str."""
    try:
        root = ET.fromstring(data.rstrip(b"\0 \r\n\t"))
    except ET.ParseError as e:
        return [f"{where}: manifest is not well-formed XML ({e})"]
    if root.tag != ASM_V1 + "assembly":
        return [f"{where}: manifest root is {root.tag}, not an assembly"]
    out = []
    # Only where Windows reads them: the dependency under
    # dependency/dependentAssembly, the settings under
    # application/windowsSettings. A second copy is an error too.
    common_controls = [
        a for a in root.findall(f"{ASM_V1}dependency/{ASM_V1}dependentAssembly/{ASM_V1}assemblyIdentity")
        if a.get("name") == "Microsoft.Windows.Common-Controls"
    ]
    if len(common_controls) > 1:
        out.append(f"{where}: Microsoft.Windows.Common-Controls is named more than once")
    elif not common_controls or common_controls[0].get("version") != "6.0.0.0" \
            or common_controls[0].get("publicKeyToken") != "6595b64144ccf1df":
        out.append(f"{where}: no dependency on Microsoft.Windows.Common-Controls 6.0.0.0")
    windows_settings = root.findall(f"{ASM_V3}application/{ASM_V3}windowsSettings")
    if len(windows_settings) > 1:
        out.append(f"{where}: more than one application/windowsSettings")
    settings = {}
    for block in windows_settings:
        for e in block:
            if e.tag.startswith(SMI_2016):
                if e.tag in settings:
                    out.append(f"{where}: {e.tag[len(SMI_2016):]} is set more than once")
                settings[e.tag] = (e.text or "").strip()
    awareness = [v.strip() for v in settings.get(SMI_2016 + "dpiAwareness", "").split(",")]
    if awareness[0] != "PerMonitorV2":
        out.append(f"{where}: dpiAwareness does not start with PerMonitorV2")
    if settings.get(SMI_2016 + "longPathAware", "").lower() != "true":
        out.append(f"{where}: longPathAware is not true")
    supported = {(e.get("Id") or "").lower() for e in root.iter(COMPAT + "supportedOS")}
    if WINDOWS_10 not in supported:
        out.append(f"{where}: Windows 10/11 is not a supportedOS")
    levels = [e.get("level") for e in root.iter(ASM_V3 + "requestedExecutionLevel")]
    if levels != ["asInvoker"]:
        out.append(f"{where}: requestedExecutionLevel is {levels or 'missing'}, not asInvoker")
    return out


def msix_problems():
    out = []
    if not os.path.isdir(MSIX_ASSETS):
        return [f"{os.path.relpath(MSIX_ASSETS, ROOT)} does not exist"]
    names = set(os.listdir(MSIX_ASSETS))
    plated = {int(m.group(1)) for m in
              (re.fullmatch(r"Square44x44Logo\.targetsize-(\d+)\.png", n) for n in names) if m}
    for n in sorted(plated | set(MSIX_TARGET_SIZES)):
        for suffix in ("", "_altform-unplated", "_altform-lightunplated"):
            name = f"Square44x44Logo.targetsize-{n}{suffix}.png"
            if name not in names:
                out.append(f"MSIX Assets: {name} is missing")
                continue
            with open(os.path.join(MSIX_ASSETS, name), "rb") as f:
                size = image_size(f.read(24))
            if size != (n, n):
                out.append(f"MSIX Assets: {name} is {'%dx%d' % size if size else 'not a PNG'}, not {n}x{n}")
    return out


def ico_images(data):
    reserved, kind, count = struct.unpack_from("<HHH", data, 0)
    if reserved != 0 or kind != 1 or count == 0:
        raise ValueError("not an icon file")
    images = []
    for i in range(count):
        w, _h, _c, _r, _p, _b, size, off = struct.unpack_from("<BBBBHHII", data, 6 + 16 * i)
        images.append((w or 256, data[off:off + size]))
    return images


def iss_setting(text, key):
    m = re.search(rf"^\s*{key}\s*=\s*(.+?)\s*$", text, re.M)
    return m.group(1) if m else None


def check_sources():
    problems = []
    with open(ISS, encoding="utf-8-sig") as f:
        iss = f.read()
    icon = iss_setting(iss, "SetupIconFile")
    if not icon:
        problems.append("text3.iss: SetupIconFile is not set")
    elif not icon.startswith("{#RepoRoot}"):
        problems.append(f"text3.iss: SetupIconFile {icon} is not under {{#RepoRoot}}")
    if not iss_setting(iss, "UninstallDisplayIcon"):
        problems.append("text3.iss: UninstallDisplayIcon is not set")
    paths = {}  # path -> where; both files may name the same .ico
    if icon and icon.startswith("{#RepoRoot}"):
        path = os.path.join(ROOT, *re.split(r"[\\/]+", icon[len("{#RepoRoot}"):].strip("\\/")))
        paths.setdefault(os.path.normpath(path), "text3.iss SetupIconFile")
    with open(RC, encoding="utf-8") as f:
        rc = f.read()
    m = re.search(r'^\s*\w+\s+ICON\s+"([^"]+)"', rc, re.M)
    doc = re.search(rf'^\s*{DOCUMENT_ICON_ID}\s+ICON\s+"([^"]+)"', rc, re.M)
    man = re.search(r'^\s*1\s+(?:24|RT_MANIFEST)\s+"([^"]+)"', rc, re.M)
    if not man:
        problems.append("text3.rc: no manifest resource (1 24 \"...\")")
    else:
        path = os.path.normpath(os.path.join(os.path.dirname(RC), man.group(1)))
        if not os.path.isfile(path):
            problems.append(f"text3.rc manifest: {os.path.relpath(path, ROOT)} does not exist")
        else:
            with open(path, "rb") as f:
                problems += manifest_problems(f.read(), os.path.relpath(path, ROOT))
    if not m:
        problems.append("text3.rc: no ICON resource")
    else:
        paths.setdefault(os.path.normpath(os.path.join(os.path.dirname(RC), m.group(1))), "text3.rc ICON")
    checks = [(path, where, SIZES) for path, where in paths.items()]
    if not doc:
        problems.append(f"text3.rc: no document icon ({DOCUMENT_ICON_ID} ICON \"...\")")
    else:
        checks.append((os.path.normpath(os.path.join(os.path.dirname(RC), doc.group(1))),
                       "text3.rc document ICON", DOCUMENT_SIZES))
    for path, where, sizes in checks:
        if not os.path.isfile(path):
            problems.append(f"{where}: {os.path.relpath(path, ROOT)} does not exist")
            continue
        with open(path, "rb") as f:
            try:
                problems += image_problems(ico_images(f.read()), os.path.relpath(path, ROOT), sizes)
            except (ValueError, struct.error) as e:
                problems.append(f"{os.path.relpath(path, ROOT)}: {e}")
    return problems + msix_problems()


def pe_resources(data):
    """{(type, name): bytes} for the resources of a PE file (first language
    of each). Types are integers; names are integers or strings (Inno
    Setup's icon group is "MAINICON")."""
    if data[:2] != b"MZ" or len(data) < 0x40:
        raise ValueError("not a Windows executable")
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        raise ValueError("not a Windows executable")
    sections, opt_size = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    opt = pe + 24
    magic = struct.unpack_from("<H", data, opt)[0]
    if magic not in (0x10B, 0x20B):  # PE32, PE32+
        raise ValueError(f"unknown optional header magic {magic:#x}")
    dirs = opt + (96 if magic == 0x10B else 112)
    if struct.unpack_from("<I", data, dirs - 4)[0] < 3:  # NumberOfRvaAndSizes
        return {}  # no resource directory
    rsrc_rva, _ = struct.unpack_from("<II", data, dirs + 8 * 2)
    table = [struct.unpack_from("<IIII", data, opt + opt_size + 40 * i + 8) for i in range(sections)]

    def offset(rva):
        for vsize, vaddr, rawsize, rawptr in table:
            if vaddr <= rva < vaddr + max(vsize, rawsize):
                return rva - vaddr + rawptr
        raise ValueError("resource outside every section")

    if not rsrc_rva:
        return {}
    base = offset(rsrc_rva)
    seen = set()

    def entries(off):
        # Each directory once: a crafted file could point back to a
        # directory and make the walk take practically forever.
        if off in seen:
            return
        seen.add(off)
        named, ids = struct.unpack_from("<HH", data, base + off + 12)
        for i in range(named + ids):
            name, target = struct.unpack_from("<II", data, base + off + 16 + 8 * i)
            yield name, target

    out = {}
    for kind, t in entries(0):
        if kind & 0x80000000 or not t & 0x80000000:
            continue
        for rid, n in entries(t & 0x7FFFFFFF):
            if not n & 0x80000000:
                continue
            if rid & 0x80000000:
                at = base + (rid & 0x7FFFFFFF)
                length = struct.unpack_from("<H", data, at)[0]
                rid = data[at + 2:at + 2 + 2 * length].decode("utf-16-le")
            for _lang, leaf in entries(n & 0x7FFFFFFF):
                if leaf & 0x80000000:
                    continue
                rva, size = struct.unpack_from("<II", data, base + leaf)
                out[(kind, rid)] = data[offset(rva):offset(rva) + size]
                break
    return out


def check_executable(data, where, program=False):
    """Icon problems; with `program` (text3.exe, not the installer) also
    manifest problems."""
    res = pe_resources(data)
    out = []
    if program:
        if (RT_MANIFEST, 1) not in res:
            out.append(f"{where}: no application manifest")
        else:
            out += manifest_problems(res[(RT_MANIFEST, 1)], f"{where} manifest")
        out += document_icon_problems(res, where)
    return out + icon_problems(res, where)


def group_images(res, grp, where):
    """[(size, data)] of an icon group resource, or a problem string."""
    _, _, count = struct.unpack_from("<HHH", grp, 0)
    images = []
    for i in range(count):
        w, *_rest, nid = struct.unpack_from("<BBBBHHIH", grp, 6 + 14 * i)
        if (RT_ICON, nid) not in res:
            return f"{where}: icon image {nid} is missing"
        images.append((w or 256, res[(RT_ICON, nid)]))
    return images


def document_icon_problems(res, where):
    """The file icon: icon group DOCUMENT_ICON_ID (DefaultIcon ",-2")."""
    grp = res.get((RT_GROUP_ICON, DOCUMENT_ICON_ID))
    if grp is None:
        return [f"{where}: no document icon (group {DOCUMENT_ICON_ID})"]
    images = group_images(res, grp, f"{where} document icon")
    if isinstance(images, str):
        return [images]
    return image_problems(images, f"{where} document icon", DOCUMENT_SIZES)


def icon_problems(res, where):
    # Explorer shows the first group: names in order, then numbers.
    groups = [k for k in res if k[0] == RT_GROUP_ICON]
    groups.sort(key=lambda k: (isinstance(k[1], int), str(k[1]).upper() if isinstance(k[1], str) else k[1]))
    if not groups:
        return [f"{where}: no icon"]
    grp = res[groups[0]]
    images = group_images(res, grp, where)
    if isinstance(images, str):
        return [images]
    return image_problems(images, where)


def check_artifact(path):
    name = os.path.basename(path)
    if path.lower().endswith((".zip", ".msix")):
        with zipfile.ZipFile(path) as z:
            exes = [n for n in z.namelist() if os.path.basename(n).lower() == "text3.exe"]
            if not exes:
                return [f"{name}: no text3.exe inside"]
            return check_executable(z.read(exes[0]), f"{name}:{exes[0]}", program=True)
    with open(path, "rb") as f:
        return check_executable(f.read(), name, program=name.lower() == "text3.exe")


def main(args):
    problems = check_sources()
    for path in args:
        try:
            problems += check_artifact(path)
        # RuntimeError: encrypted zip entry; NotImplementedError: unknown
        # compression method; zlib.error: corrupt deflate data.
        except (OSError, ValueError, struct.error, lzma.LZMAError, zipfile.BadZipFile, zipfile.LargeZipFile,
                RuntimeError, NotImplementedError, zlib.error) as e:
            problems.append(f"{os.path.basename(path)}: {e}")
    for p in problems:
        print(f"error: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"Windows icon and manifest: OK ({len(args)} built file(s) checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
