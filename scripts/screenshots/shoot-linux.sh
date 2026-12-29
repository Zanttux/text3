#!/bin/bash
# Linux screenshots for the AppStream metainfo file and the README (#900).
#
#   python3 scripts/screenshots/windows-scenes.py OUT /home/text3/shots900
#   (copy OUT there), then on Linux:
#   bash shoot-linux.sh /path/to/text3 /home/text3/shots900 [scene ...]
#
# Each scene runs in its own X server (Xvfb) under GNOME's window manager,
# mutter, which draws the title bar, with the scene's own config and
# recovery folder. Only the window is captured, with its frame. Needs
# xvfb, mutter, xdotool, imagemagick and dbus. Output: ROOT/out/<scene>.png
# With T3_THEME=light the scene is taken in that theme as <scene>-light.png.
set -eu
EXE=$1 ROOT=$2
shift 2
SCENES=${*:-"01-editor 02-markdown 08-find 04-csv 09-split 05-compare"}
W=1280 H=800
if [ -z "${T3_INNER:-}" ]; then
  mkdir -p "$ROOT/out"
  for s in $SCENES; do
    T3_INNER=1 timeout 90 xvfb-run -a -s "-screen 0 1600x1000x24" \
      dbus-run-session -- bash "$0" "$EXE" "$ROOT" "$s"
  done
  exit
fi
s=$1
scratch=$(mktemp -d "${TMPDIR:-/tmp}/text3-shot.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
cp -r "$ROOT/scenes/$s" "$scratch/run"
run=$scratch/run
name=$s
if [ -n "${T3_THEME:-}" ]; then  # the same scene in another theme
  sed -i "s/^theme *=.*/theme=$T3_THEME/" "$run/config/settings"
  name=$s-$T3_THEME
fi
export TEXT3_CONFIG_DIR=$run/config TEXT3_RECOVERY_DIR=$run/state/recovery
export TEXT3_LOCALE=en-US XDG_SESSION_TYPE=x11
unset WAYLAND_DISPLAY
xsetroot -solid '#808080' 2>/dev/null || true
mutter --x11 --sm-disable >/dev/null 2>&1 &
sleep 3
args=()
# The log scene of the other systems needs a native Open dialog.
[ "$s" = 05-compare ] && args=(--diff "$ROOT/samples/release-notes.md" "$ROOT/samples/release-notes-draft.md")
"$EXE" "${args[@]}" >"$run/log" 2>&1 &
pid=$!
id=
for _ in $(seq 100); do
  id=$(xdotool search --onlyvisible --pid $pid --name 'Text³' 2>/dev/null | tail -1) && [ -n "$id" ] && break
  sleep 0.1
done
[ -n "$id" ] || { echo "$s: no window"; cat "$run/log"; exit 1; }
sleep 3
xdotool windowmove "$id" 100 80 windowsize "$id" $W $H windowactivate --sync "$id"
xdotool mousemove 700 905 # the empty part of the status bar: no tool tip
sleep 1
key() { xdotool key --clearmodifiers "$@"; sleep "${WAIT:-0.4}"; }
key Left
key Right
case $s in
  02-markdown) WAIT=2 key ctrl+shift+v ;;
  08-find) key ctrl+f; xdotool type --delay 40 "selection"; sleep 1 ;;
  04-csv) key ctrl+shift+p; xdotool type --delay 40 "Structured View"; WAIT=1 key Return ;;
  09-split) WAIT=0.8 key F6; WAIT=0.8 key shift+F6 ;;
esac
sleep 1
# The frame mutter drew around the window, without its shadow.
at() { xwininfo -id "$id" | sed -n "s/^ *Absolute upper-left $1: *//p"; }
read -r l r t b <<<"$(xprop -id "$id" _NET_FRAME_EXTENTS | sed 's/.*= //; s/,//g')"
import -window root -crop "$((W + l + r))x$((H + t + b))+$(($(at X) - l))+$(($(at Y) - t))" \
  +repage "$ROOT/out/$name.png"
identify "$ROOT/out/$name.png"
kill $pid
