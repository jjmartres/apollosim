# Contract: public API

```rust
// apollosim-sim
pub mod capcom {
    pub struct Situation { pub observation: Observation, pub alarm: Option<u16>, pub thrust: f64 }
    pub enum Callout { GoOnThatAlarm, SameType(u16), ThrottleDown, LookingGreat(u8), GoForLanding,
                       Fuel(u8), CopyYouDown, Tranquility }
    impl Callout { pub fn text(&self) -> String; }
    pub fn latest_alarm(failreg: [u16; 3]) -> Option<u16>;
    pub struct Capcom;
    impl Capcom { pub fn new() -> Self; pub fn step(&mut self, met: SimClock, s: &Situation) -> Vec<Callout>; }
}
pub mod events { pub enum EventKind { /* … */ Capcom(Callout) } impl EventLog { pub fn record(&mut self, met: SimClock, kind: EventKind); } }
```

`apollosim-tui`: `log_lines` renders `Capcom` events as "CAPCOM: text".
