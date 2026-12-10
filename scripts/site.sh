#!/bin/sh
# Builds and checks the project website (site/, mdBook).
#
#   scripts/site.sh [check]   stage inputs, build, check internal links and anchors (default)
#   scripts/site.sh build     stage inputs and build into site/book/
#   scripts/site.sh serve     stage inputs and serve with live reload (re-run to refresh
#                             the pages generated from repository files)
#
# Nothing is copied into git: the roadmap, changelog and sources pages are generated from
# docs/roadmap.md, CHANGELOG.md and docs/sources.md, and the screenshots come from
# assets/screenshots/, into git-ignored folders under site/src/.
set -eu

cd "$(dirname "$0")/.."
mode=${1:-check}
repo_url=https://github.com/jjmartres/apollosim/blob/main

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "error: '$1' not found — $2" >&2
    exit 1
  }
}

stage() {
  rm -rf site/src/generated site/src/screenshots
  mkdir -p site/src/generated site/src/screenshots
  cp assets/screenshots/*.png site/src/screenshots/
  # Links relative to the repository become links to the file on GitHub.
  python3 - "$repo_url" <<'PY'
import os, posixpath, re, sys
base = sys.argv[1]
pages = {"docs/roadmap.md": "roadmap.md", "CHANGELOG.md": "changelog.md", "docs/sources.md": "sources.md"}
link = re.compile(r"(\]\()([^)\s]+)(\))")
def fix(src):
    def sub(m):
        target = m.group(2)
        if re.match(r"^(https?:|mailto:|#)", target):
            return m.group(0)
        path, _, frag = target.partition("#")
        resolved = posixpath.normpath(posixpath.join(posixpath.dirname(src), path))
        return m.group(1) + base + "/" + resolved + ("#" + frag if frag else "") + m.group(3)
    return sub
for src, out in pages.items():
    with open(src, encoding="utf-8") as f:
        text = f.read()
    with open(os.path.join("site/src/generated", out), "w", encoding="utf-8") as f:
        f.write(link.sub(fix(src), text))
PY
}

need mdbook "install mdBook 0.5.4: brew install mdbook, or cargo install mdbook --version 0.5.4 --locked"
need python3 "install Python 3"
case "$mode" in
  build)
    stage
    mdbook build site
    ;;
  check)
    need lychee "install lychee: brew install lychee, or cargo install lychee --locked"
    stage
    mdbook build site
    # 404.html uses root-relative links to the deployed path (site-url); it is excluded.
    lychee --offline --include-fragments --no-progress --exclude-path site/book/404.html site/book
    ;;
  serve)
    stage
    mdbook serve site --open
    ;;
  *)
    echo "usage: $0 [check|build|serve]" >&2
    exit 2
    ;;
esac
