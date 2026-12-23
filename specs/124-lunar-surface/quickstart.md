# Quickstart: Lunar surface

## Automated

1. `cargo test -p apollosim-agc aot p57` — the reticle geometry round trip, the LGC's P57 flow.
2. `cargo test -p apollosim-sim --test surface` — the full flight per computer: the three
   alignments flown with the AOT, the jumps, the end "Ready for lift-off" within 0.1°, the drift
   check within 0.1° of Apollo 11's torquing, every hint checked.
3. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

## Manual (160×48 terminal)

1. `apollosim`, choose phase 06, Enter: GET 102:46:00, P00; T1 and T2 come in the log.
2. `V37E57E`, PRO at V04N06, `V22E2E` and PRO at V05N06; at V01N70 load Rigel's code
   (`V21E 12E`, octal), PRO; note the detent and angles of the acquisition aid, PRO.
3. `e` for the AOT, `y` to that detent, `B`/`N` then `G`/`T` until the cursor and the spiral
   cross the star; `M` at V54N71; at V06N79 `V24E` and the two angles; PRO. Same for Navi.
4. Read V06N05 (under 0.1°) and V06N93; PRO torques; PRO at V06N89.
5. `j` through the EVA and the rest; fly the drift check (option 3, technique 3, Capella);
   N93 close to −0.70, +0.70, −0.63.
6. `j` to the PADs and the lift-off alignment: option 4, TALIGN 124:22:00, technique 3; then `j`
   to the end: the debrief says "Ready for lift-off".
