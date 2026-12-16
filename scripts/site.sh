#!/bin/sh
# Assembles and checks the project website: one hand-written page in site/.
#
#   scripts/site.sh [check]   assemble into site/_site/, then check internal links and anchors
#   scripts/site.sh build     assemble into site/_site/ (what GitHub Pages publishes)
#   scripts/site.sh serve     assemble, then serve on http://localhost:8000 (re-run after edits)
#
# The screenshots are taken from assets/screenshots/ at assembly time: nothing is copied in git.
# @VERSION@ in index.html becomes the latest release tag, for the download links.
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
  # Download links point at the latest release tag (pre-releases included).
  version=$(git -c versionsort.suffix=- tag --list 'v*' --sort=-v:refname | head -n 1)
  if [ -z "$version" ]; then
    echo "error: no v* tag found (in CI, check out with fetch-depth: 0)" >&2
    exit 1
  fi
  rm -rf "$out"
  mkdir -p "$out/screenshots" "$out/fonts"
  cp site/*.html site/*.css site/*.js "$out/"
  cp site/fonts/*.woff2 site/fonts/*.txt "$out/fonts/"
  sed -i.bak "s/@VERSION@/$version/g" "$out/index.html" && rm "$out/index.html.bak"
  if grep -q "@VERSION@" "$out/index.html"; then echo "error: @VERSION@ left in the page" >&2; exit 1; fi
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
