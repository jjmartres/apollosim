# Quickstart: validate APS-54

1. `cargo test -p apollosim-sim sky` — SC-001, SC-002 (sim part).
2. `cargo test -p apollosim-tui` — SC-002 (window), SC-003.
3. `cargo bench -p apollosim-tui --bench half_blocks`; screenshots AE 0 — SC-004.
