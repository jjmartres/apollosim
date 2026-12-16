#!/bin/sh
# Assembles and checks the project website: one hand-written page in site/.
#
#   scripts/site.sh [check]   assemble into site/_site/, then check internal links and anchors
#   scripts/site.sh build     assemble into site/_site/ (what GitHub Pages publishes)
#   scripts/site.sh serve     assemble, then serve on http://localhost:8000 (re-run after edits)
#
# The screenshots are taken from assets/screenshots/ at assembly time: nothing is copied in git.
set -eu

cd "$(dirname "$0")/.."
mode=${1:-check}
out=site/_site

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "error: '$1' not found — $2" >&2
    exit 1
  }
}

assemble() {
  rm -rf "$out"
  mkdir -p "$out/screenshots"
  cp site/*.html site/*.css site/*.js "$out/"
  # The page shows the light (Latte) and dark (Mocha) flavors.
  cp assets/screenshots/*-latte.png assets/screenshots/*-mocha.png "$out/screenshots/"
  # The recorded demo (scripts/demo.sh).
  cp assets/demo.gif "$out/"
}

case "$mode" in
  build)
    assemble
    ;;
  check)
    need lychee "install lychee: brew install lychee, or cargo install lychee --locked"
    assemble
    lychee --offline --include-fragments --no-progress "$out"
    ;;
  serve)
    need python3 "install Python 3"
    assemble
    echo "serving $out on http://localhost:8000 (Ctrl-C to stop)"
    python3 -m http.server 8000 --directory "$out"
    ;;
  *)
    echo "usage: $0 [check|build|serve]" >&2
    exit 2
    ;;
esac
