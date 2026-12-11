# Quickstart: validate the application loop

From the worktree root.

1. **Gates**:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   scripts/check-layering.sh
   scripts/coverage.sh
   ```

   All pass and coverage stays above 90%.

2. **Clock runs**: `cargo run --release`, wait 10 s without touching anything. `MISSION CLOCK`
   reads `000:00:10` (±1 s) and `RUNNING ×1` is shown.
3. **Pause**: press `space`. `PAUSED` is shown and the clock stops. Wait 5 s and press `space`
   again: the clock resumes from the same second.
4. **Warp**: press `+` three times. The rate shows ×2, ×5, then ×10, and the clock advances about
   10 s per second. A fourth `+` stays at ×10. `-` four times comes back to ×1.
5. **Stall** (Unix): from another shell, run `kill -STOP $(pgrep -nx apollosim)`, wait 5 s, then
   `kill -CONT` the same pid. Ctrl+Z does not work here: in raw mode it reaches the program as a
   key. The clock does not jump by 5 s; it continues from where it stopped, plus at most 0.25 s.
6. **Quit**: press `q`. The shell prompt is normal and typed characters are echoed.
7. **Panic** (local only, never committed): add `panic!("test")` at the top of the frame loop,
   then `cargo run`. The terminal is restored and the panic report is readable. Revert the change.
