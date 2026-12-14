# Quickstart: LGC digital autopilot

```sh
cargo test -p apollosim-agc dap        # fits, jet groups, U/V split, trim, maneuver target
cargo test -p apollosim-sim autopilot  # hold, maneuver, trimmed burn, OFF (SC-001 to SC-004)
cargo test && scripts/screenshots.sh   # nothing else changes
```
