# Contract: `apollosim_sim::time`

```text
pub const STEP: Duration                     // 20 ms
pub const MAX_CATCH_UP: Duration             // 250 ms of real time per advance

pub struct SimClock                          // Default: 0 steps
  fn step(&mut self)
  fn steps(&self) -> u64
  fn elapsed(&self) -> Duration              // steps × STEP
  impl Display → "hhh:mm:ss" (e.g. "000:01:05"); hours wrap never (u64)

pub enum Warp { X1, X2, X5, X10 }            // Default X1
  fn factor(self) -> u32
  fn faster(self) -> Warp / fn slower(self) -> Warp   // saturating
  impl Display → "×1" … "×10"

pub struct TimeControl                       // Default: running, ×1, empty backlog
  fn advance(&mut self, real: Duration) -> u64   // steps to take now
  fn toggle_pause(&mut self) / fn is_paused(&self) -> bool
  fn warp(&self) -> Warp / fn faster(&mut self) / fn slower(&mut self)
```

Guarantees:
- **G1 (split invariance)**: if no frame exceeds `MAX_CATCH_UP`, the total number of steps from
  `advance` over a sequence of durations depends only on their sum, the warp and the pause state.
- **G2 (pause)**: while paused, `advance` returns 0, and resuming causes no jump.
- **G3 (warp)**: at warp k, real time T yields ⌊k·T/STEP⌋ steps (with the backlog carried over).
- **G4 (bound)**: one `advance` never returns more than `k · MAX_CATCH_UP / STEP` + 1 steps.
