#!/bin/bash
# Installs the .deb in a minimal system (a container image), opens a file in
# a window, types, saves, and removes the package again (#1282).
# Usage: deb-install.sh <package.deb> <image> <display number>
# The X server and xdotool run outside the container, so that nothing but the
# package's own dependencies can provide a library Text³ needs.
set -euo pipefail
deb=$(realpath "$1") image=$2 d=$3
c=text3-deb-$d
fail() { echo "FAILED ($image): $*" >&2; docker exec $c cat /tmp/log >&2 || true; exit 1; }
in_c() { docker exec $c "$@"; }

Xvfb ":$d" -screen 0 1280x900x24 -nolisten tcp -noreset -ac >/dev/null 2>&1 &
x=$!
wm=
trap 'docker rm -f $c >/dev/null 2>&1 || true; kill $wm $x 2>/dev/null || true' EXIT
sleep 2
export DISPLAY=:$d
openbox >/dev/null 2>&1 &
wm=$!

# Three tries: a registry or mirror fails now and then.
docker pull -q "$image" || { sleep 15; docker pull -q "$image"; } || { sleep 45; docker pull -q "$image"; }
# The host's IPC: X clients share memory with the server.
docker run -d --name $c --ipc=host -v /tmp/.X11-unix:/tmp/.X11-unix -v "$deb:/text3.deb:ro" \
  -e DISPLAY -e DEBIAN_FRONTEND=noninteractive "$image" sleep 1800 >/dev/null
in_c apt-get -o Acquire::Retries=3 update -qq
in_c sh -c 'dpkg-query -W -f "\${Package}\n" | sort >/tmp/before'
in_c apt-get -o Acquire::Retries=3 install -y -qq --no-install-recommends /text3.deb >/tmp/apt-$d.log 2>&1 \
  || { tail -20 /tmp/apt-$d.log; fail "the package does not install"; }
in_c text3 --version || fail "text3 --version"
# The images leave documentation out (dpkg's path-exclude), not the package.
differ=$(in_c dpkg --verify text3 | grep -v '^missing .*/usr/share/doc/' || true)
[ -z "$differ" ] || fail "installed files differ from the package: $differ"
! in_c sh -c 'ldd /usr/bin/text3' | grep "not found" || fail "a library is missing"

# As an ordinary user; no first-start offers, they would take the keys.
in_c sh -c 'useradd -m u && mkdir /home/u/c && printf "hello\r\n" >/home/u/a.txt &&
  printf "text3-settings 1\ncheck_updates=false\ndefault_apps_asked=true\nupdates_asked=true\nsupport_note_off=true\n" >/home/u/c/settings &&
  chown -R u /home/u'
docker exec -d -u u -e HOME=/home/u -e TEXT3_CONFIG_DIR=/home/u/c -e TEXT3_RECOVERY_DIR=/home/u/r \
  -e TEXT3_NO_SESSION=1 -e TEXT3_LOCALE=en-US $c sh -c 'text3 /home/u/a.txt >/tmp/log 2>&1'
w=$(timeout 60 xdotool search --sync --onlyvisible --name 'a\.txt' | head -1) || true
[ -n "$w" ] || fail "no window"
xdotool windowactivate --sync "$w"
sleep 2
xdotool key ctrl+End
xdotool type --delay 80 'typed'
sleep 1
xdotool key ctrl+s
for _ in $(seq 20); do
  got=$(in_c od -An -c /home/u/a.txt | tr -d ' \n')
  [ "$got" = 'hello\r\ntyped' ] && break
  sleep 0.5
done
[ "$got" = 'hello\r\ntyped' ] || fail "the saved file holds $got"
xdotool key ctrl+q
for _ in $(seq 20); do in_c sh -c 'grep -qx text3 /proc/[0-9]*/comm 2>/dev/null' || break; sleep 0.5; done
! in_c sh -c 'grep -qx text3 /proc/[0-9]*/comm 2>/dev/null' || fail "Text³ did not quit"

new=$(in_c sh -c 'dpkg-query -W -f "\${Package}\n" | sort | comm -13 /tmp/before - | wc -l')
in_c apt-get purge -y -qq text3 >/dev/null 2>&1 || fail "the package is not removed"
left=$(in_c find /usr /etc /opt /var/lib -iname '*text3*')
[ -z "$left" ] || fail "left behind: $left"
echo "OK ($image): installed with $((new - 1)) other packages, opened, typed, saved, quit, removed"
