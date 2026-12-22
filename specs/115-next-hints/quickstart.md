# Quickstart: Next-action hints

## Automated

```sh
cargo test -q -p apollosim-sim hints              # the hint tables
CI=true cargo test -q --release -p apollosim-sim  # the crews, with the hint assertions
cargo test -q -p apollosim-tui next layout        # widget and layout
cargo test -q -p apollosim                        # key h, settings, --no-hints
```

Expected: all pass, and each crew test checks the hint at its decision points on both
computers.

## By hand

1. Run `cargo run --release`. On the mission select screen the footer shows `h hints`. Launch
   Apollo 11 phase 02.
2. At 2:34 GET the NEXT line says to watch TLI with V16N62E. Key it and the line follows the
   burn; after cutoff, `j` is suggested.
3. Key `V99E` on purpose: OPR ERR lights and the line becomes `FIX · … r (RSET) …`. Press `r`
   and the line returns to the procedure.
4. Press `h`: the line disappears and the screen is as before. Quit, restart, and hints are
   still off. Press `h` again.
5. Run `cargo run --release -- --no-hints`: no line. The settings file is unchanged.
6. In a terminal exactly 160×48, the NEXT text shares the key bar. At 160×49 it has its own row.
7. Fly phase 05 (descent), 07 (ascent), 08 (rendezvous) and 09 (entry) following only the line,
   on the simplified computer and on the original software (`c`). Each reaches its nominal end.
