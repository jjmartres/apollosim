# Quickstart: Propulsion, caution & warning and event log

1. `cargo test -p apollosim-sim events rcs` — the log and the RCS quantity.
2. `cargo test -p apollosim-tui propulsion` — gauges, switch, light, log lines.
3. `cargo bench -p apollosim-tui -- propulsion` — well under 8 ms.
4. Gates: fmt, clippy, tests, layering, deny, coverage > 90%, screenshots unchanged.
