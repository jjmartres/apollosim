# Contract: `apollosim_sim::dps` (APS-42)

```rust
pub const RATED_THRUST: f64; pub const MIN_THROTTLE: f64; pub const MAX_THROTTLEABLE: f64;
pub const FTP: f64; pub const EXHAUST_VELOCITY: f64; pub const MIXTURE_RATIO: f64;
pub const LOADED_FUEL: f64; pub const LOADED_OXIDIZER: f64; pub const LOW_LEVEL: f64;
pub const GAUGE_MAX: f64; pub const GIMBAL_LIMIT: f64; pub const GIMBAL_RATE: f64;
pub const RESPONSE_LAG: Duration; pub const THROTTLE_RATE: f64;

pub struct Gimbal { pub roll: f64, pub pitch: f64 }      // tangents of the tilt angles
pub struct MassLayout { pub dry: Vec3, pub descent: Vec3, pub ascent: Vec3, pub rcs: Vec3 }
pub struct Propellant { pub fuel: f64, pub oxidizer: f64, pub tanks: [f64; 4] }  // kg, kg, %
impl Propellant { pub fn gauges(&self) -> [f64; 4]; }     // capped at GAUGE_MAX

pub struct Dps;  // Clone, Debug, Default (off, full, auto trim on, placeholder layout)
impl Dps {
    pub fn is_on(&self) -> bool;
    pub fn thrust(&self) -> f64;              // N, actual
    pub fn gimbal(&self) -> Gimbal;
    pub fn low_level(&self) -> bool;
    pub fn auto_trim(&self) -> bool; pub fn set_auto_trim(&mut self, on: bool);
    pub fn layout(&self) -> &MassLayout; pub fn set_layout(&mut self, l: MassLayout);
    pub fn propellant(&self, state: &State) -> Propellant;
    pub fn centre_of_gravity(&self, state: &State) -> Vec3;   // body frame
    pub fn thrust_vector(&self) -> Vec3;                        // body frame, N
    pub fn torque(&self, state: &State) -> Vec3;                // about the c.g., body, N·m
    pub fn loaded() -> Masses;  // descent = LOADED_FUEL + LOADED_OXIDIZER, others 0
}
impl Model for Dps { fn derivative(..); fn advance(..); }
```

`dynamics::Model` gains `fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {}`.
