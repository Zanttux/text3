"""Install the pinned Rust toolchain despite brief runner network failures."""

import subprocess
import sys
import time


RETRY_DELAYS = (5, 15)


def install() -> int:
    for attempt in range(len(RETRY_DELAYS) + 1):
        result = subprocess.run(["rustup", "toolchain", "install"], check=False)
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
