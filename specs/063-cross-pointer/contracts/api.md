# Contract: public API

## apollosim-agc `io`

```rust
pub struct Commands { /* … */ pub cross_pointer: Option<CrossPointerDrive> }
pub struct CrossPointerDrive { pub forward: i16, pub lateral: i16 }
pub const VELOCITY_COUNT: f64; // 0.5571 ft/s, in m/s
pub const VELOCITY_LIMIT: i16; // 359
```

## apollosim-tui `widgets`

```rust
pub enum PointerScale { Hi, #[default] Lo }
impl PointerScale { pub fn full_scale(self) -> f64; }
pub struct CrossPointerReading {
    pub forward: Option<f64>, pub lateral: Option<f64>, pub source: ModeSelect, pub scale: PointerScale,
}
impl CrossPointerReading {
    pub fn select(mode: ModeSelect, scale: PointerScale, radar: &io::LandingRadar,
                  drive: Option<CrossPointerDrive>) -> Self;
}
pub fn pointer_deflection(velocity: f64, scale: PointerScale) -> f64; // −1..1
pub struct CrossPointer<'a>;
impl<'a> CrossPointer<'a> {
    pub fn new(theme: &'a Theme, reading: CrossPointerReading) -> Self;
    pub fn render(&self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels);
}
```
