# Contract: display options

## Command line

```text
apollosim [--theme <flavor>] [--no-nerd-font] [--colors <auto|truecolor|256>]
```

- Options can come in any order, each at most once.
- `--colors=<mode>` is accepted.
- An unknown mode gives `error: invalid colour mode '<x>' (expected auto, truecolor or 256)`, the
  usage text and exit status 2.
- A missing mode gives `error: '--colors' needs a mode (auto, truecolor or 256)`.

## Settings file

```toml
theme = "mocha"
nerd_font = false     # plain glyphs instead of Nerd Font caps
colors = "256"        # auto (default), truecolor or 256
```

An invalid value gives the APS-13 warning: `warning: ignored <path>: nerd_font must be true or
false`, or `… colors must be auto, truecolor or 256`.

## Splash

- Line `DISPLAY <24-bit colour|256 colours> · <Nerd Font|plain glyphs>`.
- The run state is shown in a pill.

## Library (apollosim-tui)

- `Theme::with_nerd_font(self, bool) -> Theme`; `Theme.nerd_font`.
- `widgets::{PLAIN_CAP_L, PLAIN_CAP_R}`.
- `color::{ColorDepth, nearest_256, reduce}`.
