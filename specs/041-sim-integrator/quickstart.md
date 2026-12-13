# Quickstart: Simulation clock and deterministic integrator

Run from the worktree root.

1. `cargo test -p apollosim-sim` — analytic cases (constant acceleration, oscillator order,
   constant spin, mass flow, coast), RNG reference vectors, reproducibility and the golden bits.
2. `cargo test -p apollosim` — the app loop: after N steps the MET and the computer agree; pause
   still freezes both.
3. CI: the golden test (`reference_run_bits_are_pinned`) runs on Ubuntu, macOS and Windows; all
   three must pass.
4. `cargo run`, then watch the `MET` pill: it counts as before; `Space` pauses it, `+`/`-` change
   the warp. `scripts/screenshots.sh` shows no change.
5. `scripts/check-layering.sh` stays green (sim → agc is allowed).
