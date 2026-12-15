# Quickstart: Altitude and altitude-rate tapes

1. `cargo test -p apollosim-agc altitude_meter` — R10 output: enabling, interleave, scaling.
2. `cargo test -p apollosim-tui tape_meter` — sources, smooth scrolling, steps, pinning, OFF.
3. `cargo bench -p apollosim-tui -- tape_meter` — well under 8 ms.
4. Gates: fmt, clippy, tests, layering, deny, coverage > 90%, screenshots unchanged.
