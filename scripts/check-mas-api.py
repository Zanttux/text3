#!/usr/bin/env python3
"""Reject known private window APIs before MAS signing (#849).

Written for Text³ from the rejection in #849. This is a regression guard,
not an exhaustive Apple API compliance audit.
"""

import argparse
from pathlib import Path
import subprocess
import sys


PRIVATE_APIS = (b"CGSSetWindowBackgroundBlurRadius", b"CGSMainConnectionID")


def check(binary):
    """Inspect imports and strings; missing tools or unreadable files fail closed."""
    binary = str(Path(binary).resolve(strict=True))
    for command in (("/usr/bin/nm", "-u"), ("/usr/bin/strings", "-a")):
        result = subprocess.run((*command, binary), check=True, capture_output=True)
        found = [name.decode("ascii") for name in PRIVATE_APIS if name in result.stdout]
        if found:
            raise ValueError(f"{command[0]} found private API references: {', '.join(found)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    try:
        check(args.binary)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Mac App Store API check failed: {error}", file=sys.stderr)
        return 1
    print("Mac App Store API check passed (known private window APIs absent)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
