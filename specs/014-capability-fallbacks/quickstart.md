# Quickstart: Font and colour capability fallbacks

```sh
cargo run -p apollosim -- --no-nerd-font          # state pill ends are ▐ ▌; DISPLAY … plain glyphs
COLORTERM= TERM=xterm-256color cargo run -p apollosim   # DISPLAY 256 colours
COLORTERM=truecolor cargo run -p apollosim        # DISPLAY 24-bit colour
cargo run -p apollosim -- --colors 16; echo $?    # usage error, 2
cargo run -p apollosim-tui --example mockup -- --no-nerd-font --colors 256
scripts/screenshots.sh                            # regenerate the screenshots
cargo test -p apollosim-tui -p apollosim
cargo test --release -p apollosim-tui reduce_is_fast -- --ignored   # SC-005
```

## Results (2026-12-11, Linux, tmux 80×24, `TERM=tmux-256color`)

| Run | Splash |
| --- | --- |
| no option, no `COLORTERM` | `RUNNING ×1` pill; `DISPLAY 256 colours · Nerd Font` |
| `COLORTERM=truecolor` | `DISPLAY 24-bit colour · Nerd Font` |
| `--no-nerd-font --colors truecolor` | `▐ RUNNING ▌ ×1`; `DISPLAY 24-bit colour · plain glyphs` |
| file `nerd_font = false`, `colors = "256"`, with `COLORTERM=truecolor` | `▐ RUNNING ▌`; `DISPLAY 256 colours · plain glyphs` (the file wins over detection) |
| same file, `--colors=24bit` | `DISPLAY 24-bit colour · plain glyphs` (the option wins over the file) |
| file `colors = "16"` | defaults; after `q`: `warning: ignored …/settings.toml: colors must be auto, truecolor or 256` |
| `--colors 16` | `error: invalid colour mode '16' (expected auto, truecolor or 256)`, usage, exit 2 |
| `--colors 256`, escape codes captured | only `38;5;n` / `48;5;n` colour codes |

- Release timing (SC-005): `reduce 160×48: 545 µs`.
- Mock-up exports compared with the T001 baseline: the only changes are `●` → `◆` on focused
  panels and the bold removed from unlit lights.
- Screenshots regenerated; same size, about 200 pixels changed per image.
