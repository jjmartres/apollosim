# Contract: `apollosim-sim` public API added by APS-41

```rust
pub mod math {
    pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }   // Copy, Default, PartialEq, Debug
    impl Vec3 { pub const ZERO; pub const fn new(x, y, z); pub fn dot; pub fn cross; pub fn norm; }
    // Add, Sub, Neg, Mul<f64>
    pub struct Quat { pub w: f64, pub x: f64, pub y: f64, pub z: f64 }
    impl Quat { pub const IDENTITY; pub const fn new(w, x, y, z); pub fn conjugate;
                pub fn norm; pub fn normalized; pub fn rotate(self, v: Vec3) -> Vec3; }
    // Mul<Quat> (Hamilton product)
}
pub mod rng {
    pub struct Rng;                    // Clone, Debug, PartialEq
    impl Rng { pub fn seeded(seed: u64) -> Rng; pub fn next_u64(&mut self) -> u64;
               pub fn next_f64(&mut self) -> f64; }   // [0, 1)
}
pub mod state {
    pub struct Masses { pub dry: f64, pub descent: f64, pub ascent: f64, pub rcs: f64 }
    impl Masses { pub fn total(&self) -> f64; }
    pub struct State { pub position: Vec3, pub velocity: Vec3, pub attitude: Quat,
                       pub rates: Vec3, pub masses: Masses }   // Default: identity attitude
}
pub mod dynamics {
    pub struct Derivative { pub acceleration: Vec3, pub angular_acceleration: Vec3,
                            pub flow: Masses }
    pub trait Model { fn derivative(&self, met: Duration, state: &State) -> Derivative; }
    pub struct Coast;                  // impl Model: all zero
    pub fn rk4<M: Model + ?Sized>(model: &M, met: Duration, state: &State, dt: Duration) -> State;
}
pub mod simulation {
    pub const DEFAULT_SEED: u64;
    pub struct Simulation<M: Model = Coast>;
    impl<M: Model> Simulation<M> {
        pub fn new(state: State, model: M, seed: u64) -> Self;
        pub fn step(&mut self, agc: &mut dyn Agc);  // MET += STEP, integrate, agc.step(STEP, ..)
        pub fn met(&self) -> SimClock;
        pub fn state(&self) -> &State;
        pub fn rng(&mut self) -> &mut Rng;
        pub fn model(&self) -> &M; pub fn model_mut(&mut self) -> &mut M;
        pub fn commands(&self) -> &Commands;
    }
    impl Default for Simulation<Coast>;   // default state, Coast, DEFAULT_SEED
}
```

`rk4` guarantees: renormalised attitude, propellant masses ≥ 0; only exactly rounded f64
operations.
