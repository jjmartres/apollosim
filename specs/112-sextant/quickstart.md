# Quickstart: CM navigation

1. `cargo test -p apollosim-sim --test translunar` — both computers: P52 at 24:02 on Vega and
   Nunki (N05 ≤ 0.02°, residual < 0.02°), then MCC-2 within 2 ft/s and 0.6°, on course.
2. `cargo test -p apollosim-sim optics` and `stars` — geometry, limits, zeroing, catalogue.
3. `cargo test -p apollosim-agc p52` and `the_csm` — the simplified P52 and the wiring.
4. Manual: `cargo run --release`, phase 02, `j` until 24:02, `e` for the telescope, key
   `V37E52E`, at V04N06 `V22E3E` if R2 is not 00003 and PRO, ENTR at V50N25, `V21E36E`… wait for
   N92, `y` to MANUAL, centre Vega with `B`/`N`/`G`/`T` in the sextant (`e`), `M`; repeat for
   37; PRO N05, PRO N93, ENTR.
