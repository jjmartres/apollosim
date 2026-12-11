# Contract: help overlay, footer, --help

## Keys

| Context | Keys | Action | Footer |
| --- | --- | --- | --- |
| Mission | `space` | Pause or resume the mission clock | `space pause` |
| Mission | `+` or `=` | Time warp up (×1, ×2, ×5, ×10) | `+/- warp` |
| Mission | `-` | Time warp down | — |
| View | `tab` | Window or DSKY: shown (compact) or focused (full) | `tab view` |
| View | `t` | Next colour theme, saved for the next start | `t theme` |
| General | `?` | Show or hide this help | `? help` |
| General | `q` or `Esc` | Quit (Esc closes the help first) | `q quit` |

- Footer with the help open: `?/esc close`, `q quit`.
- `--help` Keys section: one line per binding, under its context heading.

## Library

```rust
pub struct Section<'a> { pub heading: &'a str, pub rows: Vec<(&'a str, &'a str)> }
pub struct HelpOverlay<'a>;  // HelpOverlay::new(&Theme, title, &[Section]), Widget
pub struct Hint<'a> { pub key: &'a str, pub label: &'a str, pub priority: u8 }
pub struct KeyHints<'a>;     // KeyHints::new(&Theme, &[Hint]), Widget
```
