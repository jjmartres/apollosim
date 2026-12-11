# apollosim-tui

The **terminal front-end**: layout, widgets, the Catppuccin theme (`theme`) and input mapping,
built on [ratatui](https://ratatui.rs). It renders state; it contains no simulation or guidance
logic.

| | |
| --- | --- |
| Layer | front-end |
| May depend on | `apollosim-sim`, `apollosim-agc` |
| Must never depend on | `apollosim` (the application) |

Widgets (`widgets`), each a ratatui `Widget` drawn with a `Theme` and covered by snapshot tests
in the four flavors:

| Widget | What it draws |
| --- | --- |
| `Panel` | Rounded frame with an accent dot and a title |
| `Pill` | Rounded label |
| `StatusLight` | DSKY indicator: unlit, lit, lit as a warning |
| `Register` | Seven-segment digits with faint unlit segments |
| `HalfBlocks` | Canvas of two square pixels per cell (`canvas` also has `bitmap`, `overlay`, `under`) |
| `Gauge` | Labelled bar with a percentage |
| `Tape` | Scrolling scale with the current value highlighted |
| `Timeline` | Timestamped entries, coloured by `tone::Tone` |

The UI mock-ups live here as an example, built on these widgets:

```sh
cargo run --example mockup                  # ←/→ scene, t theme, q quit
cargo run --example mockup -- --html <dir>  # export scenes × flavors as HTML
```

See the [workspace layout](../../README.md#workspace-layout).
