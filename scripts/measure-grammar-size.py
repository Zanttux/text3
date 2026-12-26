#!/usr/bin/env python3
"""Size of each Tree-sitter grammar's compiled C objects (#333).

Run after `cargo build --release --locked -p text3-app`. The parse
tables of a grammar live in the `parser.o` object that its build script
compiles from C; this prints the Mach-O segment size (`size -m`) of
those objects per crate, largest first, and their share of the
release binary. Measurement only; nothing here ships.

Usage: scripts/measure-grammar-size.py [target-dir]   (macOS)
"""
import collections
import pathlib
import re
import subprocess
import sys

target = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "target")
build = target / "release" / "build"
binary = target / "release" / "text3"
sizes = collections.Counter()
for obj in build.glob("tree-sitter*/*/out/*.o"):
    crate = obj.relative_to(build).parts[0]
    out = subprocess.run(["size", "-m", str(obj)], capture_output=True, text=True, check=True).stdout
    m = re.match(r"Segment\s*:\s*(\d+)", out)
    sizes[crate] += int(m.group(1)) if m else 0
total = sum(sizes.values())
print(f"{'crate':28} {'MB':>7} {'% of binary':>12}")
bsize = binary.stat().st_size if binary.exists() else 0
for crate, s in sizes.most_common():
    pct = f"{100 * s / bsize:.1f}" if bsize else "-"
    print(f"{crate:28} {s / 1e6:7.2f} {pct:>12}")
print(f"{'total C objects':28} {total / 1e6:7.2f} {100 * total / bsize if bsize else 0:12.1f}")
print(f"binary {bsize / 1e6:.2f} MB")
