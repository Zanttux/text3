#!/bin/sh
# Linux runtime smoke test (STATUS "Next"): open a CRLF file, type on a
# Finnish keyboard layout, save, open the File menu, quit; prints the bytes
# on disk and leaves screenshots in /tmp. Runs in the Linux test VM
# (docs/TESTING.md "Virtual machines") from a source copy in ~/text3 with
# a release build; needs Xvfb, openbox, xdotool and ImageMagick. TEXT3_SRC
# and TEXT3_BIN name another copy and program (the unpacked packages of
# scripts/bench/linux_machine.py). Exits non-zero when a check fails.
# No set -e: pkill and the checks below may fail and the run goes on to
# report them; only a missing source copy stops it (#439).
set -u
cd "${TEXT3_SRC:-$HOME/text3}" || exit 1
bin=${TEXT3_BIN:-./target/release/text3}
failed=0
export DISPLAY=:99
pkill -f "Xvfb :99" 2>/dev/null; sleep 0.5
Xvfb :99 -screen 0 1280x900x24 >/dev/null 2>&1 &
sleep 1
openbox >/dev/null 2>&1 &
sleep 1
setxkbmap fi
D=$(mktemp -d)
printf 'hello\r\nworld\r\n' > $D/a.txt
# No first-start offer: it would take the keys (editors.py does the same).
mkdir $D/c
printf 'text3-settings 1\ncheck_updates=false\ndefault_apps_asked=true\nupdates_asked=true\nsupport_note_off=true\n' >$D/c/settings
TEXT3_CONFIG_DIR=$D/c TEXT3_RECOVERY_DIR=$D/r TEXT3_NO_SESSION=1 TEXT3_LOCALE=en-US \
  "$bin" $D/a.txt >$D/log.txt 2>&1 &
PID=$!
WID=$(timeout 20 xdotool search --sync --onlyvisible --pid $PID 2>/dev/null | head -1)
echo "window: ${WID:-none}"
[ -z "$WID" ] && { cat $D/log.txt; exit 1; }
xdotool windowactivate --sync $WID 2>/dev/null; sleep 0.5
xdotool key --window $WID ctrl+End
xdotool type --delay 40 'äö€ test'
sleep 0.3
xdotool key ctrl+s
sleep 1
import -window root $D/edited.png
# In-window menu: open File with the mouse on its label (top left).
eval $(xdotool getwindowgeometry --shell $WID)
xdotool mousemove $((X+20)) $((Y+12)) click 1; sleep 0.5
import -window root $D/menu.png
xdotool key Escape; sleep 0.3
echo "--- bytes:"; od -c $D/a.txt | head -5
# The CRLF lines kept and the typed text saved after them.
printf 'hello\r\nworld\r\n\303\244\303\266\342\202\254 test' >$D/want
head -c "$(wc -c <$D/want)" $D/a.txt | cmp -s - $D/want || { echo "saved bytes are wrong"; failed=1; }
xdotool key ctrl+q; sleep 1.5
if kill -0 $PID 2>/dev/null; then
  echo "still running after Ctrl+Q"; kill $PID; failed=1
else
  echo "quit ok"
fi
cp $D/edited.png $D/menu.png /tmp/
echo "--- log:"; tail -5 $D/log.txt
exit $failed
