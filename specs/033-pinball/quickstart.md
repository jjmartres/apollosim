# Quickstart: PINBALL subset

1. **Unit and sequence tests**: `cargo test -p apollosim-agc`.
2. **Gates**: fmt, clippy, tests, layering, deny, coverage.
3. **Manual run**: `cargo run`, then `tab` and:
   - `v16n36⏎`: the clock runs in R1–R3, refreshed each second;
   - `v35⏎`: the light test, then after 5 s only KEY REL and the 8s remain;
   - `v77⏎`: OPR ERR lights; `r` (RSET) clears it;
   - `v37⏎00⏎`: PROG 00;
   - `v25n36⏎+00001⏎+00002⏎+00300⏎ v16n36⏎`: the clock shows 1 h 2 min 3 s.

## Results (2026-12-13, Linux, tmux 160×48)

| Step | Result |
| --- | --- |
| 1 | `apollosim-agc`: 53 tests pass. `simplified/*` coverage is 98.7–100% |
| 2 | All gates pass. Total coverage is 98.44% |
| 3 | `v16n36⏎`: 38 lines of the screen change (VERB/NOUN and R1–R3 lit). Over the next second, 5 lines change: the MET line and the 4 glyph rows of R3, the seconds. `v77⏎` turns OPR ERR to its lit colour, `r` returns it to dim. `q` exits 0 |
| — | The screenshots were regenerated with 0 differing pixels, so the originals are kept |
