# Quickstart: validate APS-52

1. `cargo test -p apollosim-sim terrain` and `cargo test -p apollosim-tui terrain_view` — SC-001 to
   SC-004.
2. `cargo bench -p apollosim-tui --bench half_blocks` — SC-005 (terrain view < 8 ms).
3. `cargo test`, `CI=true cargo test` — re-pinned runs; screenshots AE 0.
