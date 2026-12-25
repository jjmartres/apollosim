# Quickstart: Fast-forward to the next step

1. `cargo test -p apollosim-sim fast` and `cargo test -p apollosim fast_forward`: the steps,
   refusals and stops per phase, the keys and the header.
2. `cargo run --release`, choose Apollo 11 phase 02 (translunar injection), watch TLI, then press
   `>`: the header shows `▶▶ … −2:00`, CAPCOM's calls fill the log, and the flight returns to ×1
   two minutes before the evasive burn's PAD read-up with the notice naming it.
3. Press `>` then Space: it stops and pauses.
4. Phase 05 (descent): `>` stops at ×1 at GET 102:31:05, two minutes before PDI.
5. During a burn `>` shows "no fast-forward now: burning".
