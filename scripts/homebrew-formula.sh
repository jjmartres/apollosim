#!/bin/sh
# Renders the Homebrew formula of a release (APS-92) from packaging/homebrew/apollosim.rb.in and
# the .sha256 files the release workflow attaches to the macOS and Linux archives.
#
# Usage: scripts/homebrew-formula.sh <version> <dir with the .sha256 files>   > apollosim.rb
#   e.g. scripts/homebrew-formula.sh 0.2.0 dist
set -eu

[ $# -eq 2 ] || { echo "usage: $0 <version> <checksum dir>" >&2; exit 2; }
version=$1
dir=$2
root=$(cd "$(dirname "$0")/.." && pwd)

script="s/@VERSION@/$version/g"
for target in aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu; do
  file="$dir/apollosim-v$version-$target.sha256"
  [ -f "$file" ] || { echo "error: $file not found" >&2; exit 1; }
  sum=$(cut -d' ' -f1 <"$file")
  echo "$sum" | grep -Eq '^[0-9a-f]{64}$' || { echo "error: $file holds no SHA-256" >&2; exit 1; }
  script="$script;s/@SHA256_$target@/$sum/g"
done

formula=$(sed "$script" "$root/packaging/homebrew/apollosim.rb.in")
if echo "$formula" | grep -q '@[A-Z0-9_a-z-]*@'; then
  echo "error: placeholders left in the formula" >&2
  exit 1
fi
echo "$formula"
