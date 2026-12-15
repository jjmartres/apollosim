# Quickstart: FDAI attitude indicator

1. `cargo test -p apollosim-agc needle` — needles from an offset attitude, zero when off.
2. `cargo test -p apollosim-tui fdai` — ball, needles, read-outs.
3. `cargo bench -p apollosim-tui -- fdai` — well under 8 ms.
4. Gates: fmt, clippy, tests, layering, deny, coverage > 90%, screenshots unchanged.
