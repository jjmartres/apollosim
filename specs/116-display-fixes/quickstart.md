# Quickstart: validating APS-116

## Automated

```sh
cargo test -p apollosim-tui timeline
cargo test -p apollosim-tui -- aspect
cargo test -p apollosim caps
cargo test --workspace            # every snapshot unchanged
```

Expected: the wrapping tests show a long CAPCOM entry on several rows, the newest entry whole; the
art tests at a ratio of 2.57 measure discs as round; the cruise log tests read "S-IVB engine on"
and "SPS engine on".

## Manual

1. In a terminal with a large line spacing (e.g. Ghostty `adjust-cell-height = 30%`), run
   `apollosim`: the Moon and the Earth of the Earthrise art are round.
2. Launch Apollo 11 phase 02, press `j` past TLI ignition: the log reads "S-IVB engine on" and the
   CAPCOM call-outs wrap, the newest whole.
3. Resize the terminal: the art stays round.
4. In a terminal that reports no pixel size (e.g. `TERM=linux` console or tmux without pixel
   passthrough), the art looks as in v0.3.0.
