#!/usr/bin/env python3
"""Check that the Windows installer and program carry the Text³ icon (#313).

Without arguments (every CI run, any platform):
  - packaging/windows/text3.iss sets SetupIconFile and UninstallDisplayIcon,
    and SetupIconFile names an .ico that exists in the repository;
  - packaging/windows/text3.rc embeds an .ico that exists;
  - every Square44x44Logo.targetsize-N.png of the MSIX has its
    _altform-unplated and _altform-lightunplated copies, all N x N px;
  - that .ico holds every size Windows 11 asks for at 100 to 200 %
    scale and at 175 %, and the taskbar's at 250 and 300 % (16, 20, 24,
    28, 30, 32, 36, 40, 42, 48, 60, 64, 72 and 256 px; without an exact
    size Windows stretches the nearest image, #321, #598), and every size below
    256 px is a classic bitmap (DIB): Windows showed no icon for the
    installer with PNG-compressed small sizes (#313), and each image is
    as large as its directory entry says.

With paths (the Package workflow, after building): each .exe, or text3.exe
inside each .zip, must hold an icon group with the same sizes, smaller
ones as bitmaps. This reads the PE resources directly, so it runs anywhere.

Usage: python3 scripts/check-windows-icon.py [setup.exe | portable.zip ...]
"""
import os
import re
import struct
import sys
import lzma
import zipfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ISS = os.path.join(ROOT, "packaging", "windows", "text3.iss")
RC = os.path.join(ROOT, "packaging", "windows", "text3.rc")
# Mirrors ICO_SIZES and MSIX_TARGET_SIZES in scripts/make-icons.py (128 px
# is in the .ico too but Windows never asks for it).
SIZES = (16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 256)
MSIX_TARGET_SIZES = (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256)
MSIX_ASSETS = os.path.join(ROOT, "packaging", "windows", "msix", "Assets")
PNG = b"\x89PNG\r\n\x1a\n"
RT_ICON, RT_GROUP_ICON = 3, 14


def image_size(data):
    """(width, height) of a PNG or a classic icon bitmap (DIB), else None."""
    if data.startswith(PNG) and len(data) >= 24:
        return struct.unpack_from(">II", data, 16)
    if data[:4] == b"\x28\0\0\0" and len(data) >= 12:
        w, h = struct.unpack_from("<ii", data, 4)
        return w, abs(h) // 2  # the height counts the AND mask too
    return None


def image_problems(images, where):
    """images: [(size, data)] -> list of problems."""
    out = []
    have = {n for n, _ in images}
    for n in SIZES:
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
        m = re.search(r'^\s*\w+\s+ICON\s+"([^"]+)"', f.read(), re.M)
    if not m:
        problems.append("text3.rc: no ICON resource")
    else:
        paths.setdefault(os.path.normpath(os.path.join(os.path.dirname(RC), m.group(1))), "text3.rc ICON")
    for path, where in paths.items():
        if not os.path.isfile(path):
            problems.append(f"{where}: {os.path.relpath(path, ROOT)} does not exist")
            continue
        with open(path, "rb") as f:
            try:
                problems += image_problems(ico_images(f.read()), os.path.relpath(path, ROOT))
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


def check_executable(data, where):
    res = pe_resources(data)
    # Explorer shows the first group: names in order, then numbers.
    groups = [k for k in res if k[0] == RT_GROUP_ICON]
    groups.sort(key=lambda k: (isinstance(k[1], int), str(k[1]).upper() if isinstance(k[1], str) else k[1]))
    if not groups:
        return [f"{where}: no icon"]
    grp = res[groups[0]]
    _, _, count = struct.unpack_from("<HHH", grp, 0)
    images = []
    for i in range(count):
        w, *_rest, nid = struct.unpack_from("<BBBBHHIH", grp, 6 + 14 * i)
        if (RT_ICON, nid) not in res:
            return [f"{where}: icon image {nid} is missing"]
        images.append((w or 256, res[(RT_ICON, nid)]))
    return image_problems(images, where)


def check_artifact(path):
    name = os.path.basename(path)
    if path.lower().endswith(".zip"):
        with zipfile.ZipFile(path) as z:
            exes = [n for n in z.namelist() if os.path.basename(n).lower() == "text3.exe"]
            if not exes:
                return [f"{name}: no text3.exe inside"]
            return check_executable(z.read(exes[0]), f"{name}:{exes[0]}")
    with open(path, "rb") as f:
        return check_executable(f.read(), name)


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
    print(f"Windows icon: OK ({len(args)} built file(s) checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
