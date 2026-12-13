# Contract: `apollosim_agc::simplified` additions

```rust
/// The recurring work the computer carries.
pub enum Workload { Idle, Descent }              // Default: Idle

/// Computer time stolen by counter interrupts.
pub enum CycleSteal { None, RendezvousRadar }    // Default: None; percent(): 0 or 15

impl Lgc {
    /// Apollo 11's alarms: the descent workload with the rendezvous radar stealing 15%.
    pub fn apollo11_alarms() -> Lgc;
    pub fn set_workload(&mut self, w: Workload);
    pub fn set_cycle_steal(&mut self, s: CycleSteal);
    /// Read-only view of the executive.
    pub fn executive(&self) -> &Executive;
}

impl Executive {
    pub fn core_sets_used(&self) -> usize;   // 0..=7
    pub fn vac_areas_used(&self) -> usize;   // 0..=5
    pub fn tasks(&self) -> usize;            // 0..=9
    pub fn restarts(&self) -> u32;
    pub fn workload(&self) -> Workload;
    pub fn cycle_steal(&self) -> CycleSteal;
}

pub const CORE_SETS: usize = 7;
pub const VAC_AREAS: usize = 5;
pub const WAITLIST: usize = 9;
```

The `Agc` trait does not change. Alarms remain visible through `Lgc.alarms` (N09), the PROG lamp
and COMP ACTY in `display()`.
