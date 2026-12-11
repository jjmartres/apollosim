# apollosim-sim

The **simulation**: deterministic flight dynamics of the spacecraft (fixed time step, seedable
randomness), the lunar environment and the mission scenarios. No I/O, no terminal.

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-agc` (through the `Agc` trait) |
| Must never depend on | `apollosim`, `apollosim-tui`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`.

Today it holds **simulated time** (`time`):

- `SimClock` advances in fixed 20 ms steps.
- `TimeControl` turns the real time elapsed between frames into whole steps. It handles pause and
  time warp (×1, ×2, ×5, ×10), and caps the real time counted for one frame at 250 ms.

The application loop feeds it real time; the crate never reads the clock itself. The flight
dynamics come with epic APS-40.
