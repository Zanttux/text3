"""Install the pinned Rust toolchain despite brief runner network failures."""

import os
from pathlib import Path
import subprocess
import sys
import time


RETRY_DELAYS = (5, 15)


def rustup_path() -> Path:
    """Use the runner's Cargo installation, never an executable in the checkout."""
    cargo_home = (
        Path(os.environ["CARGO_HOME"])
        if "CARGO_HOME" in os.environ
        else Path.home() / ".cargo"
    )
    if not cargo_home.is_absolute():
        raise ValueError("CARGO_HOME must be an absolute path")
    return cargo_home / "bin" / ("rustup.exe" if sys.platform == "win32" else "rustup")


def install() -> int:
    rustup = rustup_path()
    for attempt in range(len(RETRY_DELAYS) + 1):
        result = subprocess.run([str(rustup), "toolchain", "install"], check=False)
        if result.returncode == 0:
            return 0
        if attempt == len(RETRY_DELAYS):
            return result.returncode
        delay = RETRY_DELAYS[attempt]
        print(f"rustup failed; retrying in {delay} s", file=sys.stderr, flush=True)
        time.sleep(delay)
    raise AssertionError("unreachable")


if __name__ == "__main__":
    sys.exit(install())
