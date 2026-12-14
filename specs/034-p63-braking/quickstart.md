# Quickstart: P63 braking phase guidance

```sh
cargo test -p apollosim-agc landing burnbaby  # IGNALG, frame, TTF, guidance, throttle, sequence
cargo test -p apollosim-sim braking           # pre-PDI to high gate (SC-001 to SC-004, SC-006)
cargo test -p apollosim-sim radar_update      # V57 altitude update (SC-005)
cargo test && scripts/screenshots.sh          # nothing else changes
```
