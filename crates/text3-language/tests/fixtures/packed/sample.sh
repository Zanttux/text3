#!/usr/bin/env bash
# Heredocs, regexes and expansions use the external scanner.
set -euo pipefail
readonly DIR="${1:-$HOME/work}"
declare -A sizes=([small]=1 [large]=10)

greet() {
  local name=$1 count=${#name}
  cat <<EOT
Hello ${name}, $((count * 2)) times
  $(date +%Y)
EOT
  cat <<-'RAW'
	not $expanded
	RAW
}

for f in "$DIR"/*.txt; do
  if [[ $f =~ ^(.*)/([a-z]+)\.txt$ && -r $f ]]; then
    greet "${BASH_REMATCH[2]}" >> out.log 2>&1
  elif [[ ${f##*/} == *.txt ]]; then
    continue
  fi
done
case "${2:-}" in
  start|stop) echo "$2" | tr a-z A-Z ;;
  *) echo "${sizes[small]}" >&2 ;;
esac
