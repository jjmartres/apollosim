# Quickstart: Agc trait and I/O contract

1. **Library tests**: `cargo test -p apollosim-agc`. These cover:
   - the type defaults and `Jets`;
   - the mock recording;
   - two implementations driven by the same function through `&mut dyn Agc`.
2. **App tests**: `cargo test -p apollosim`. These cover:
   - keys reach the mock in order;
   - 1 s at ×1 gives 50 steps of 20 ms with neutral sensors;
   - pausing stops the steps;
   - the panel shows the mock's display.
3. **Layering**: `scripts/check-layering.sh`. `apollosim-agc` still has no dependency.
4. **Manual run**: `cargo run`, then `tab` and type `v16n36⏎`. The DSKY still shows PROG 00,
   with the keys shown pressed, and `q` quits.
5. **Screenshots**: `scripts/screenshots.sh` produces no diff.

## Results (2026-12-13, Linux)

| Step | Result |
| --- | --- |
| 1 | `apollosim-agc`: 17 tests pass. `io.rs`, `lib.rs` and `mock.rs` are 100% covered |
| 2 | `apollosim`: 79 tests pass. Steps: one per clock step, all 20 ms with neutral sensors. None while paused. The panel draws the mock's V16 N36 |
| 3 | `layering: ok` |
| 4 | tmux at 160×48: `tab v16n36⏎` runs, the DSKY still shows the idle stand-in, the clock runs, `q` exits 0 |
| 5 | The 12 screenshots are regenerated with 0 differing pixels (`compare -metric AE`). Only the PNG bytes differ, so the originals are kept |
