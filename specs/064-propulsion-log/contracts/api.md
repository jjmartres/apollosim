# Contract: public API

## apollosim-sim

```rust
pub mod events {
    pub const CAPACITY: usize = 256;
    pub struct Observation { pub program: Option<u8>, pub lights: [bool; 14], pub engine_on: bool,
                             pub des_qty: bool, pub contact: bool }
    impl Observation { pub fn new(display: &Display, engine_on: bool, des_qty: bool, contact: bool) -> Self; }
    pub enum EventKind { Program(u8), Light { light: Light, on: bool }, Engine(bool), DescentQuantity, Contact }
    pub struct Event { pub met: SimClock, pub kind: EventKind }
    pub struct EventLog;
    impl EventLog { pub fn new() -> Self; pub fn observe(&mut self, met: SimClock, obs: &Observation);
                    pub fn events(&self) -> impl Iterator<Item = &Event>; pub fn len(&self) -> usize; }
}
pub mod rcs { pub fn quantity(masses: [f64; 2]) -> [f64; 2]; }
```

## apollosim-tui `widgets`

```rust
pub enum QuantityMonitor { Off, #[default] Des1, Des2 }
pub struct PropulsionReading { pub quantities: Option<[f64; 2]>, pub monitor: QuantityMonitor,
                               pub thrust: [f64; 2], pub rcs: [f64; 2], pub des_qty: bool }
impl PropulsionReading {
    pub fn new(propellant: &Propellant, monitor: QuantityMonitor, commanded: f64, actual: f64,
               rcs: [f64; 2], des_qty: bool) -> Self;
}
pub struct PropulsionPanel<'a>; // impl Widget
pub struct LogLine { pub time: String, pub text: String, pub tone: Tone }
impl LogLine { pub fn entry(&self) -> Entry<'_>; }
pub fn log_lines<'a>(events: impl IntoIterator<Item = &'a Event>) -> Vec<LogLine>;
```
