# Contract: public API

## apollosim-agc `io`

```rust
pub struct Crew { /* … */ pub mode_select_pgncs: bool }
pub struct Commands { /* … */ pub altitude_meter: Option<AltitudeMeter> }
pub struct AltitudeMeter { pub altitude: u16, pub rate: i16 }
pub const ALTITUDE_COUNT: f64; // 2.345 ft, in metres
pub const RATE_COUNT: f64;     // 0.5 ft/s, in m/s
```

## apollosim-tui `widgets`

```rust
pub enum ModeSelect { LandingRadar, #[default] Pgncs, Ags }
pub struct TapeReading { pub altitude: Option<f64>, pub rate: Option<f64>, pub source: ModeSelect }
impl TapeReading {
    pub fn select(mode: ModeSelect, radar: &io::LandingRadar, meter: Option<AltitudeMeter>) -> Self;
}
pub struct Graduation { pub step: f64, pub nautical: bool }
pub fn altitude_graduation(feet: f64) -> Graduation;
pub fn rate_graduation(feet_per_second: f64) -> Graduation;
pub const ALTITUDE_LIMIT: f64; // 400 nmi in feet
pub const RATE_LIMIT: f64;     // 700 ft/s
pub struct TapeMeter<'a>;
impl<'a> TapeMeter<'a> {
    pub fn new(theme: &'a Theme, reading: TapeReading) -> Self;
    pub fn render(&self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels);
}
```
