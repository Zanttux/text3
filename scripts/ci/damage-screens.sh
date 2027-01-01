#!/bin/sh
# Three ways to draw the same: the same scripted session drawn by Text³
# itself on the processor (#292, the default without a GPU), by OpenGL with
# damage-limited frames (#742, TEXT3_RENDERER=glow) and by OpenGL with whole
# frames (TEXT3_GL_DAMAGE=0 too). The window is captured after each step and
# every capture compared with the whole frames': pixel for pixel for OpenGL,
# within 1 % of a color's range for the processor (OpenGL rounds and dithers
# differently). Linux under Xvfb with Mesa's software rasteriser; checks that
# the first run loads no OpenGL, the second draws through EGL (the back
# buffer's age is known there) and the third through GLX.
#
# Usage: scripts/ci/damage-screens.sh TEXT3_BINARY OUT_DIR
# Needs: xvfb-run, openbox, xdotool, xlogo (x11-apps), ImageMagick.
set -eu
BIN=$(realpath "$1")
OUT=$2
mkdir -p "$OUT"
DOC="$OUT/sample.txt"
i=1
: > "$DOC"
while [ $i -le 400 ]; do
  printf 'line %d: the quick brown fox jumps over the lazy dog, teh misspelt word\n' $i >> "$DOC"
  i=$((i + 1))
done
# Steps: xdotool words (commas for spaces); S:name captures the window.
STEPS="S:s00 type,hello S:s01 key,Return key,BackSpace key,BackSpace S:s02
key,shift+Right key,shift+Right key,shift+Right S:s03 key,Next key,Next S:s04
key,Up type,xy S:s05 key,ctrl+f type,the S:s06 key,Escape S:s07 cover S:s08
key,ctrl+End S:s09 key,Prior type,abc S:s10 key,ctrl+Home cover S:s11
key,alt+f S:s12 key,Escape S:s13 type,qwertyuiopasdfghjkl S:s14"

session() { # NAME ENV...
  name=$1; shift
  dir="$OUT/$name"; mkdir -p "$dir"
  home=$(mktemp -d)
  mkdir -p "$home/c"
  printf 'text3-settings 1\ncheck_updates=false\ndefault_apps_asked=true\nupdates_asked=true\nsupport_note_off=true\n' > "$home/c/settings"
  cp "$DOC" "$home/sample.txt"
  rc=0
  xvfb-run -a -s "-screen 0 1280x900x24 ${XVFB_MORE:-}" sh -s "$dir" "$home" "$BIN" "$STEPS" "$@" <<'INNER' || rc=$?
dir=$1 home=$2 bin=$3 steps=$4; shift 4
openbox >/dev/null 2>&1 &
# Window activation needs the window manager up: wait for it to answer.
wm=""
for _ in $(seq 1 40); do
  xdotool get_desktop >/dev/null 2>&1 && { wm=1; break; }
  sleep 0.25
done
if [ -z "$wm" ]; then
  echo "setup failed: the window manager did not answer in 10 s ($dir); environment not ready"
  exit 75
fi
env HOME="$home" TEXT3_CONFIG_DIR="$home/c" TEXT3_RECOVERY_DIR="$home/r" \
  TEXT3_NO_SESSION=1 TEXT3_LOCALE=en-US "$@" "$bin" "$home/sample.txt" \
  >"$dir/stdout.txt" 2>"$dir/stderr.txt" &
app=$!
w=""
for _ in $(seq 1 120); do
  w=$(xdotool search --onlyvisible --name sample.txt 2>/dev/null | tail -1) || true
  [ -n "$w" ] && break
  sleep 0.5
done
if [ -z "$w" ]; then
  echo "no window after 60 s ($dir)"
  pgrep -a text3 || echo "text3 is not running"
  for q in $(pgrep text3); do
    echo "pid $q: $(cat /proc/$q/wchan 2>/dev/null) $(grep -o 'lib\(EGL\|GLX\)_mesa[a-z_]*' /proc/$q/maps | sort -u | tr '\n' ' ')"
  done
  xwininfo -root -tree | grep -i -e text3 -e sample || true
  cat "$dir/stderr.txt"
  kill $app 2>/dev/null
  exit 1
fi
p=$(xdotool getwindowpid "$w")
grep -o 'lib\(EGL\|GLX\)_mesa[a-z_]*\.so' "/proc/$p/maps" | sort -u > "$dir/gl.txt" || true
grep -c 'memfd:text3-window' "/proc/$p/maps" > "$dir/shared.txt" || true
xdotool windowsize "$w" 1000 700
xdotool windowmove "$w" 100 100
# Input goes to the focused window, so a session that never got focus draws
# a different thing in each run. Activate until the window manager says the
# window is the active one; if it never does the environment is not ready
# (exit 75), which says nothing about the drawing and is never a pixel result.
ok=""
for _ in 1 2 3 4 5 6 7 8 9 10; do
  timeout 10 xdotool windowactivate --sync "$w" 2>/dev/null || true
  a=$(xdotool getactivewindow 2>/dev/null) || a=""
  # The window found may be a sub-window of the one that gets focus: the
  # active window counts when it is that window or belongs to the same process.
  if [ -n "$a" ] && { [ "$a" = "$w" ] || [ "$(xdotool getwindowpid "$a" 2>/dev/null)" = "$p" ]; }; then
    ok=1; break
  fi
  sleep 0.5
done
if [ -z "$ok" ]; then
  echo "setup failed: window $w could not be activated ($dir); environment not ready"
  kill $app 2>/dev/null
  exit 75
fi
sleep 1.5
xdotool key --window "$w" ctrl+Home
sleep 1
for s in $steps; do
  case $s in
    S:*) sleep 0.6; import -window "$w" "$dir/${s#S:}.png" ;;
    cover) xlogo -geometry 500x300+250+250 & c=$!; sleep 1; kill $c; sleep 0.5 ;;
    *) xdotool $(echo "$s" | tr ',' ' '); sleep 0.1 ;;
  esac
done
kill "$p"
INNER
  rm -rf "$home"
  return $rc
}

# A session that could not set up (exit 75) is run again, up to three times;
# any other failure, and every pixel comparison below, counts at once.
run_session() {
  n=1
  while :; do
    rc=0
    session "$@" || rc=$?
    { [ $rc = 75 ] && [ $n -lt 3 ]; } || break
    echo "::warning::damage-screens: session $1 setup failed (attempt $n of 3), running it again"
    n=$((n + 1))
  done
  [ $rc = 0 ] || { echo "session $1: failed ($rc)"; exit 1; }
}

run_session cpu env
# A server without shared memory: the pixels are sent through the socket.
XVFB_MORE="-extension MIT-SHM"
run_session cpu-sent env
XVFB_MORE=""
run_session damage env TEXT3_RENDERER=glow
run_session whole env TEXT3_RENDERER=glow TEXT3_GL_DAMAGE=0

rc=0
for run in cpu cpu-sent; do
  [ ! -s "$OUT/$run/gl.txt" ] || { echo "$run run: OpenGL was loaded ($(cat "$OUT/$run/gl.txt"))"; rc=1; }
done
[ "$(cat "$OUT/cpu/shared.txt")" != 0 ] || { echo "cpu run: no memory shared with the X server"; rc=1; }
[ "$(cat "$OUT/cpu-sent/shared.txt")" = 0 ] || { echo "cpu-sent run: memory shared with the X server"; rc=1; }
grep -q libEGL_mesa "$OUT/damage/gl.txt" || { echo "damage run: not drawn through EGL ($(cat "$OUT/damage/gl.txt"))"; rc=1; }
grep -q libGLX_mesa "$OUT/whole/gl.txt" || { echo "whole run: not drawn through GLX ($(cat "$OUT/whole/gl.txt"))"; rc=1; }
n=0
for run in damage cpu cpu-sent; do
  fuzz=0
  [ $run = damage ] || fuzz=1%
  for a in "$OUT"/whole/s*.png; do
    f=$(basename "$a")
    b="$OUT/$run/$f"
    n=$((n + 1))
    if [ ! -f "$b" ]; then echo "missing $b"; rc=1; continue; fi
    d=$(compare -metric AE -fuzz $fuzz "$a" "$b" "$OUT/diff-$run-$f" 2>&1 || true)
    d=${d%% *} # ImageMagick 7 prints "N (normalized)"
    if [ "$d" != 0 ]; then echo "$run $f: $d pixels differ"; rc=1; else rm -f "$OUT/diff-$run-$f"; fi
  done
done
[ "$n" -ge 45 ] || { echo "only $n captures"; rc=1; }
[ $rc = 0 ] && echo "damage-limited frames and frames drawn on the processor: $n captures the same as whole frames"
exit $rc
