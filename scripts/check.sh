#!/usr/bin/env bash
# Fast local CI checks. Written for Text³; no external implementation used.
set -u
quick=0
full=0
for arg in "$@"; do
    case "$arg" in
        --quick) quick=1 ;;
        --full) full=1 ;;
        *) echo "Usage: scripts/check.sh [--quick] [--full]" >&2; exit 2 ;;
    esac
done
cd "$(dirname "$0")/.." || exit 1
mkdir -p target || exit 1
log_dir=$(mktemp -d target/check.XXXXXX) || exit 1
failed=0
step=0
run() {
    local label=$1
    shift
    step=$((step + 1))
    local log="$log_dir/$step.log"
    if "$@" >"$log" 2>&1; then
        printf 'PASS %s\n' "$label"
    else
        failed=1
        head -40 "$log" >&2
        printf 'FAIL %s (full output: %s)\n' "$label" "$log"
    fi
}
# Clippy for the code only Windows compiles (#1078). text3-app and
# text3-language build C code that needs the Windows SDK, so only CI can.
windows=x86_64-pc-windows-msvc
windows_clippy() {
    if [ "$(uname -s)" != Darwin ] && [ "$(uname -s)" != Linux ]; then return; fi
    case " $* " in
        *' --workspace '*) set -- text3-io text3-platform ;;
    esac
    local crate
    for crate in "$@"; do
        case "$crate" in
            text3-io | text3-platform)
                if rustup target list --installed 2>/dev/null | grep -qx "$windows"; then
                    run "clippy $crate (Windows)" cargo clippy -p "$crate" --all-targets --locked \
                        --target "$windows" -- -D warnings
                else
                    echo "SKIP clippy $crate (Windows): rustup target add $windows"
                fi ;;
            text3-app) echo 'SKIP clippy text3-app (Windows): needs the Windows SDK, runs in CI' ;;
        esac
    done
}
run 'change fragments' python3 scripts/collate-changes.py --check
run 'cargo fmt' cargo fmt --all --check
# ci.yml's bench checks: PERFORMANCE.md is what report.py writes (#490).
# (scripts/test_*.py tests this script itself, so CI runs it alone.)
run 'bench script tests' python3 -m unittest discover -s scripts/bench -p 'test_*.py'
run 'performance page current' python3 scripts/bench/report.py --check
if [ "$quick" = 1 ]; then
    echo 'SKIP clippy (--quick)'
elif [ "$full" = 1 ]; then
    run 'clippy workspace' cargo clippy --workspace --all-targets --locked -- -D warnings
    windows_clippy --workspace
else
    # Compare against the merge base, including staged, unstaged and new
    # files. Do not fetch or silently skip checks if origin/main is absent.
    select_crates() {
        cargo metadata --no-deps --format-version 1 --locked >"$log_dir/metadata.json" || return
        python3 - "$log_dir/metadata.json" >"$log_dir/crates" <<'PY'
import json
from pathlib import Path
import subprocess
import sys

metadata = json.loads(Path(sys.argv[1]).read_text())
root = Path(metadata["workspace_root"])
members = set(metadata["workspace_members"])
packages = {p["name"]: Path(p["manifest_path"]).parent.relative_to(root).as_posix()
            for p in metadata["packages"] if p["id"] in members}
def git(*args):
    return subprocess.check_output(["git", *args])
base = git("merge-base", "origin/main", "HEAD").decode().strip()
paths = set(git("diff", "--name-only", "--no-renames", "-z", base).split(b"\0"))
paths.update(git("ls-files", "--others", "--exclude-standard", "-z").split(b"\0"))
changed = {p.decode() for p in paths if p}
shared = {"Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml"}
if changed & shared or any(p.startswith(".cargo/") for p in changed):
    print("--workspace")
else:
    for name, directory in sorted(packages.items()):
        if any(p.startswith(directory + "/") for p in changed):
            print(name)
PY
    }
    run 'select changed crates' select_crates
    if [ -s "$log_dir/crates" ]; then
        while IFS= read -r crate; do
            if [ "$crate" = --workspace ]; then
                run 'clippy workspace' cargo clippy --workspace --all-targets --locked -- -D warnings
            else
                run "clippy $crate" cargo clippy -p "$crate" --all-targets --locked -- -D warnings
            fi
        done <"$log_dir/crates"
        # Crate names have no spaces: one argument each.
        # shellcheck disable=SC2046
        windows_clippy $(cat "$log_dir/crates")
    elif [ "$failed" = 0 ]; then
        echo 'SKIP clippy (no changed crates)'
    fi
fi
# ci.yml runs these consistency/formatting tests in cargo test --workspace.
run 'locale/i18n consistency' cargo test -p text3-i18n --locked
if command -v cargo-deny >/dev/null 2>&1; then
    run 'cargo deny' cargo deny --locked check
else
    echo 'SKIP cargo deny (cargo-deny is not installed)'
fi
exit "$failed"
