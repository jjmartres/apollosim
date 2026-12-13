# Quickstart: DSKY sandbox

1. Run the gates: `cargo test`, then fmt, clippy, layering, deny and coverage.
2. Run `cargo run -- dsky` in a 120×36 terminal:
   - the full DSKY is centred, and PROG reads 00;
   - `v16n36⏎`: the clock runs;
   - `v35⏎`: the lamp test runs;
   - `v77⏎`: OPR ERR lights, and `r` clears it;
   - `tab` does nothing;
   - the footer has no tab entry;
   - `q` quits.
3. At 120×30 the compact DSKY is shown. At 100×30 the "too small" message names 61×36 and 120×26.
