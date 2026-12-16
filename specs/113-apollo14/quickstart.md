# Quickstart: Apollo 14 abort-switch workaround

1. `cargo test -p apollosim-sim --test apollo14` — without the workaround both computers abort at
   ignition; with it both land nominally within 200 m; re-enabling aborts at once.
2. `cargo run` → `m` twice (Apollo 14) → Enter. Answer PRO until the flashing V99; let TIG pass;
   key `v21n01⏎1011⏎107⏎`, then `p`. After ignition key `v25n07⏎105⏎400⏎0⏎` and
   `v21n01⏎1011⏎77⏎`. Fly on as usual; the debrief shows the distance to the Fra Mauro target.
3. Repeat without the keys: PROG shows 70 at ignition and the debrief reads "Abort".
