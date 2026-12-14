# Quickstart: validate APS-51

1. `cargo test -p apollosim-tui canvas` — SC-001.
2. `cargo bench -p apollosim-tui --bench half_blocks` — SC-002: both paths below 8 ms.
3. `cargo deny check`; `scripts/screenshots.sh` then `compare -metric AE` against `HEAD` — SC-003.
