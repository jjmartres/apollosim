# Quickstart: Undocking and descent orbit insertion

1. `cargo test -p apollosim-sim --test undocking -- --nocapture` (release): both computers fly
   DOI; the orbit within 5 × 2 n.mi. of 57.2 × 8.5, the end within 2 km and 2 m/s of phase 05's
   start.
2. `cargo test` and the gates (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`).
3. Manual: `apollosim`, choose 04 Undocking & DOI, `j` to the PAD, `V37E30E` and the loads, `j` to
   TIG − 15 min, `V37E40E`, PRO through V50N18 and V99, `]` four times 15 s after ignition, PRO at
   V16N85, `j` to the AOS and the end; read the debrief.
