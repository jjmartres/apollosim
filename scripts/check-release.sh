#!/bin/sh
# Release pre-flight: checks that a tag matches the workspace version and that CHANGELOG.md has a
# section for it, so that a mislabelled release fails before anything is built or published.
#
# Usage: scripts/check-release.sh <tag>     e.g. scripts/check-release.sh v0.1.0-rc.1
set -eu

[ $# -eq 1 ] || { echo "usage: $0 <tag>" >&2; exit 2; }
tag=$1
tag_version=${tag#v}

version=$(awk '/^\[workspace\.package\]/ { f = 1; next } /^\[/ { f = 0 }
  f && /^version *=/ { gsub(/^version *= *"|".*$/, ""); print; exit }' Cargo.toml)

status=0
if [ "$tag" != "v$version" ]; then
  echo "error: tag $tag does not match the workspace version $version (expected v$version)" >&2
  status=1
fi
if ! awk -v h="## [$tag_version]" 'index($0, h) == 1 { found = 1 } END { exit !found }' CHANGELOG.md; then
  echo "error: CHANGELOG.md has no '## [$tag_version]' section" >&2
  status=1
fi
[ $status -eq 0 ] && echo "release pre-flight: $tag ok (version $version, changelog section present)"
exit $status
