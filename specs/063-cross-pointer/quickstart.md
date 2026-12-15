# Quickstart: Cross-pointer horizontal velocity indicator

1. `cargo test -p apollosim-agc cross_pointer` — R10's forward and lateral velocities.
2. `cargo test -p apollosim-tui cross_pointer` — sources, scales, pinning, OFF.
3. `cargo bench -p apollosim-tui -- cross_pointer` — well under 8 ms.
4. Gates: fmt, clippy, tests, layering, deny, coverage > 90%, screenshots unchanged.
