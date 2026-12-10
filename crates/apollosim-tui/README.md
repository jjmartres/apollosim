# apollosim-tui

The **terminal front-end**: layout, widgets, the Catppuccin theme (`theme`) and input mapping,
built on [ratatui](https://ratatui.rs). It renders state; it contains no simulation or guidance
logic.

| | |
| --- | --- |
| Layer | front-end |
| May depend on | `apollosim-sim`, `apollosim-agc` |
| Must never depend on | `apollosim` (the application) |

The UI mock-ups live here as an example:

```sh
cargo run --example mockup                  # ←/→ scene, t theme, q quit
cargo run --example mockup -- --html <dir>  # export scenes × flavors as HTML
```

See the [workspace layout](../../README.md#workspace-layout).
