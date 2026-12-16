#!/bin/sh
# Builds the .deb and .rpm packages of apollosim from a given binary (APS-92), so that they hold
# exactly the binary of the release archive, and writes a .sha256 file beside each.
#
# Usage: scripts/linux-packages.sh <target> <binary> <output dir>
#   e.g. scripts/linux-packages.sh x86_64-unknown-linux-gnu out/apollosim dist
# Requires cargo-deb and cargo-generate-rpm.
set -eu

[ $# -eq 3 ] || { echo "usage: $0 <target> <binary> <output dir>" >&2; exit 2; }
target=$1
binary=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
mkdir -p "$3"
out=$(cd "$3" && pwd)
cd "$(dirname "$0")/.."

# Where cargo-deb and cargo-generate-rpm look for the target's release binary.
mkdir -p "target/$target/release"
if [ "$binary" != "$(pwd)/target/$target/release/apollosim" ]; then
  cp "$binary" "target/$target/release/apollosim"
fi

cargo deb -p apollosim --no-build --no-strip --target "$target" --output "$out" >/dev/null
# RPM versions cannot hold "-": a pre-release 0.1.0-rc.1 becomes 0.1.0~rc.1, which sorts before
# 0.1.0, as cargo-deb does for Debian.
version=$(cargo pkgid -p apollosim | sed 's/.*[#@]//')
rpm_version=$(echo "$version" | tr '-' '~')
cargo generate-rpm -p crates/apollosim --target "$target" -o "$out" \
  --set-metadata "version = \"$rpm_version\"" >/dev/null

cd "$out"
for package in *.deb *.rpm; do
  if command -v sha256sum >/dev/null; then sha256sum "$package" >"$package.sha256"
  else shasum -a 256 "$package" >"$package.sha256"; fi
  echo "$out/$package"
done
