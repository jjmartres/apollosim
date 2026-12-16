#!/bin/sh
# Checks that `cargo binstall apollosim` resolves to the archives the release workflow uploads
# (APS-91): the archive name pattern of .github/workflows/release.yml, `.tar.gz` everywhere but
# Windows (`.zip`), against the binstall metadata of crates/apollosim/Cargo.toml.
#
# Usage: scripts/check-binstall.sh
set -eu
cd "$(dirname "$0")/.."

status=0
fail() { echo "error: $*" >&2; status=1; }

grep -q 'archive: \$bin-\$tag-\$target$' .github/workflows/release.yml ||
  fail "release.yml no longer names archives \$bin-\$tag-\$target"
grep -q 'bin: apollosim$' .github/workflows/release.yml ||
  fail "release.yml no longer uploads the apollosim binary"

manifest=crates/apollosim/Cargo.toml
unix='pkg-url = "{ repo }/releases/download/v{ version }/{ name }-v{ version }-{ target }.tar.gz"'
windows='pkg-url = "{ repo }/releases/download/v{ version }/{ name }-v{ version }-{ target }.zip"'
grep -qF "$unix" "$manifest" || fail "$manifest: binstall pkg-url is not the .tar.gz archive"
grep -qF "$windows" "$manifest" || fail "$manifest: no .zip pkg-url for Windows"
grep -qF '[package.metadata.binstall.overrides.x86_64-pc-windows-msvc]' "$manifest" ||
  fail "$manifest: no Windows override"
grep -qF 'bin-dir = "{ bin }{ binary-ext }"' "$manifest" ||
  fail "$manifest: binstall bin-dir is not the archive root"
# Every Windows target the release builds has the override.
for target in $(grep -o 'target: [a-z0-9_-]*windows[a-z0-9_-]*' .github/workflows/release.yml | sort -u | cut -d' ' -f2); do
  grep -qF "[package.metadata.binstall.overrides.$target]" "$manifest" ||
    fail "$manifest: no binstall override for $target"
done

[ $status -eq 0 ] && echo "binstall: ok"
exit $status
