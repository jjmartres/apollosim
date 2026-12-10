#!/bin/sh
# Regenerates the mock-up screenshots (every scene in every Catppuccin flavor)
# in assets/screenshots/.
# Requires: google-chrome (headless), ImageMagick (`magick`) and a Nerd Font
# (JetBrainsMono Nerd Font Mono) installed locally.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$root/assets/screenshots"
cargo run --quiet --manifest-path "$root/Cargo.toml" -p apollosim-tui --example mockup -- --html "$work" >/dev/null
for html in "$work"/*.html; do
  name=$(basename "$html" .html)
  google-chrome --headless=new --disable-gpu --hide-scrollbars \
    --window-size=1700,1150 --screenshot="$work/$name-raw.png" "file://$html" 2>/dev/null
  magick "$work/$name-raw.png" -fuzz 2% -trim +repage "$root/assets/screenshots/$name.png"
  echo "assets/screenshots/$name.png"
done
