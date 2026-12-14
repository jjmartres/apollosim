# Quickstart: P66 and P68

```sh
cargo test -p apollosim-agc rod dap p68   # law, selection, stick, landing confirmation
cargo test -p apollosim-sim p66           # pre-PDI to the surface and P68
cargo test && scripts/screenshots.sh      # nothing else changes
```
