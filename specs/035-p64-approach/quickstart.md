# Quickstart: P64 approach and LPD redesignation

```sh
cargo test -p apollosim-agc landing dap burnbaby  # geometry, window, displays, clicks
cargo test -p apollosim-sim p64                   # pre-PDI to P65 (SC-001 to SC-004)
cargo test && scripts/screenshots.sh              # nothing else changes
```
