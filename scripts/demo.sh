#!/bin/sh
# Records the README's demo, assets/demo.gif (APS-93): builds apollosim, writes the demo's saved
# flight (crates/apollosim-sim/examples/demo_flight.rs) in a scratch settings folder, then plays
# demo/landing.tape with VHS. The user's own settings and saved flight are not touched.
#
# Requires vhs (with ttyd and ffmpeg) and the JetBrainsMono Nerd Font Mono font.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cargo build --quiet --release --locked -p apollosim
cargo run --quiet --release --locked -p apollosim-sim --example demo_flight > "$work/flight.txt"

# A scratch configuration folder, wherever the platform looks for it.
for dir in "$work/apollosim" "$work/Library/Application Support/apollosim"; do
  mkdir -p "$dir"
  cp "$work/flight.txt" "$dir/flight.txt"
  printf 'theme = "mocha"\n' > "$dir/settings.toml"
done
export XDG_CONFIG_HOME="$work" HOME="$work" APPDATA="$work"
export PATH="$root/target/release:$PATH"
export COLORTERM=truecolor

vhs demo/landing.tape
ls -l assets/demo.gif
