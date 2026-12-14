# Quickstart: LGC navigation

```sh
cargo test -p apollosim-agc trig        # sin, cos against the platform; pinned bits
cargo test -p apollosim-agc navigation  # average-G cycles, epochs, matrix
cargo test -p apollosim-sim navigation  # the computer alongside the truth (SC-001 to SC-003)
cargo test && scripts/screenshots.sh    # nothing else changes
```
