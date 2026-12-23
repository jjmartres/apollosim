# Quickstart: Lunar orbit insertion

Prerequisites: the worktree builds (`cargo build`).

1. Unit tests:
   `cargo test -p apollosim-sim lunar` (frame round trip, start state, PAD solver) and
   `cargo test -p apollosim-agc lunar` (CMC navigation about the Moon, Comanche lunar uplink).
2. Full flights:
   `cargo test --release -p apollosim-sim --test lunar_orbit`.
   - Expected: on both computers, the orbit after LOI-1 is within 5 n.mi. of 169.7 × 60.0.
   - Expected: after LOI-2 it is within 5 n.mi. of 66.1 × 54.5.
   - Expected: the firing times are within 15 s and 3 s of table 7-V.
3. In the terminal: `cargo run --release`, then choose Apollo 11 and phase 03.
   - The clock reads 075:35:00 and the LOI-1 PAD is on the panel.
   - Follow NEXT: V37E30E, then PRO through the PAD; V37E40E, then PRO at V50N18 and PRO at V99.
   - The log shows LOS at 075:41:23.
   - After cutoff, `j` goes to the LOI-2 PAD; fly it the same way.
   - The debrief compares both orbits with table 7-V.
4. Quality gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`.
