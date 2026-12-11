# Quickstart: DSKY keypad input

```sh
cargo run -p apollosim
# v 1 6 n 3 6 Enter: each key flashes pressed on the keypad
# + : time warp up (window focus); tab, then + : the DSKY + key flashes, warp unchanged
# click ENTR with the mouse: ENTR flashes
# ? : the help has a DSKY section
```

## Results (2026-12-11, Linux, tmux)

| Step | Result |
| --- | --- |
| `tab` | Footer: `v verb   n noun   0-9 ± keys   ⏎ entr   p pro   r rset   tab view   ? help   q quit` |
| `v` | VERB pill turns to the pressed colour (text background), back to lavender after 150 ms |
| `+` with the DSKY focused | Warp stays ×1 (the sign key is pressed instead) |
| Click (SGR mouse sequence) on ENTR at column 150, row 33 | ENTR pressed (text background), back to green after 150 ms |
| `?` | Help has a DSKY section (v, n, 0-9, + and - with "when the DSKY has the focus", Enter, c, p, k, r) |
| `q` | Quits, exit 0; the shell's mouse mode is back to normal |
