#!/bin/sh
# Enforces the crate layering of the constitution (principle II).
#
# The simulation, AGC and rope crates must stay headless: none of them may
# depend — directly or transitively, through normal, build or dev
# dependencies — on a terminal library or on a crate above them.
#
# Usage: scripts/check-layering.sh   (exit 0 = ok, 1 = violation)
set -euf  # -f: patterns below are matched with case, never expanded as globs
cd "$(dirname "$0")/.."

terminal='ratatui ratatui-* crossterm'
upper='apollosim apollosim-tui'

# crate:forbidden packages (shell patterns)
rules="
apollosim-sim:$terminal $upper
apollosim-agc:$terminal $upper apollosim-sim
apollosim-rope:$terminal $upper apollosim-sim apollosim-agc
apollosim-tui:apollosim
"

report=$(mktemp)
trap 'rm -f "$report"' EXIT

echo "$rules" | while IFS=: read -r crate forbidden; do
  [ -n "$crate" ] || continue
  # Every package reachable from the crate, excluding the crate itself.
  deps=$(cargo tree --quiet -p "$crate" -e normal,build,dev --prefix none --format '{p}' \
    | awk '{print $1}' | sort -u | grep -vx "$crate" || true)
  for dep in $deps; do
    for pattern in $forbidden; do
      # shellcheck disable=SC2254
      case "$dep" in
        $pattern)
          echo "layering: $crate must not depend on $dep"
          cargo tree --quiet -p "$crate" -e normal,build,dev -i "$dep" | sed 's/^/    /'
          echo violation
          ;;
      esac
    done
  done
done > "$report"

if grep -qx violation "$report"; then
  grep -vx violation "$report"
  exit 1
fi
echo "layering: ok"
