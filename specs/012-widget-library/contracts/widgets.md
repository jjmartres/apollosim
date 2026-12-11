# Contract: `apollosim_tui::widgets` and `apollosim_tui::tone`

```text
pub enum Tone { Normal, Good, Info, Warn, Alarm }   fn color(self, &Theme) -> Color

pub struct Panel<'a>       Panel::new(&Theme, title) .accent(Color) .focused(bool) .block() -> Block
pub struct Pill<'a>        Pill::new(&Theme, text) .fg(Color) .bg(Color) .outside(Color) .width() -> u16
pub struct StatusLight<'a> StatusLight::new(&Theme, label) .lit(bool) .warning(bool) .width(u16)
pub struct Register<'a>    Register::new(&Theme, text) .background(Color) .width() -> u16
pub struct HalfBlocks<'a, F: Fn(f64, f64) -> Color>  HalfBlocks::new(&Theme, F)
pub struct Gauge<'a>       Gauge::new(&Theme, label, ratio) .color(Color)
pub struct Tape<'a>        Tape::new(&Theme, value, step, unit) .accent(Color)
pub struct Timeline<'a>    Timeline::new(&Theme, &[Entry]);  pub struct Entry<'a> { time, text, tone }

pub mod canvas { fn bitmap(buf, x, y, w, h, Fn(usize, usize) -> Color);
                 fn under(&Buffer, x, y) -> Color; fn overlay(buf, x, y, text, fg, bold) }
```

All implement `Widget` and draw only inside `area ∩ buf.area`.
