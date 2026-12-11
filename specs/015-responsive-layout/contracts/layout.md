# Contract: layout API and screen

## apollosim_tui::layout

```rust
pub const MIN: Size;   // 120×36
pub const FULL: Size;  // 160×48
pub enum Mode { Full, Compact, TooSmall }
impl Mode { pub fn of(size: Size) -> Mode }
pub enum View { Window, Dsky }       // Default: Window
impl View { pub fn toggle(self) -> View; pub fn name(self) -> &'static str }
pub struct Cockpit { pub mode, pub header, pub window, pub dsky, pub fdai, pub tapes,
                     pub propulsion, pub log, pub footer }
pub fn cockpit(area: Rect, view: View) -> Option<Cockpit>
pub struct TooSmall<'a> { .. }  // TooSmall::new(&Theme), Widget
```

## Keys

| Key | Action |
| --- | --- |
| `tab` | Compact: show the window or the DSKY. Full: move the focus between them |

## Screen

| Size | Screen |
| --- | --- |
| ≥ 160×48 | full cockpit |
| ≥ 120×36 | compact cockpit (header shows `WINDOW` or `DSKY`) |
| smaller | "Terminal too small", current size, 120×36, 160×48, "q to quit" |
