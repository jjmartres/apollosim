# Quickstart: validate APS-45

1. `cargo test -p apollosim-sim touchdown` — outcomes, light, rest, boulders (SC-002, SC-003).
2. `cargo test -p apollosim-sim --release p66` — the pre-PDI landing ends nominal with LUNAR
   CONTACT (SC-001).
3. `cargo test` and `CI=true cargo test` — pinned P63/P65 runs unchanged (SC-004);
   `scripts/screenshots.sh` then `compare -metric AE` against `HEAD` gives 0.
