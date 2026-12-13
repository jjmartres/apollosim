# apollosim-sim

The **simulation**: deterministic flight dynamics of the spacecraft (fixed time step, seedable
randomness), the lunar environment and the mission scenarios. No I/O, no terminal.

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-agc` (through the `Agc` trait) |
| Must never depend on | `apollosim`, `apollosim-tui`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`.

It holds:

- **Simulated time** (`time`): `SimClock` advances in fixed 20 ms steps; `TimeControl` turns the
  real time elapsed between frames into whole steps, with pause, time warp (×1, ×2, ×5, ×10) and a
  250 ms cap on the real time counted for one frame. The application loop feeds it real time; the
  crate never reads the clock itself.
- **Vehicle state** (`state`): position and velocity in a Moon-centred inertial frame, attitude as a
  unit quaternion (body → inertial), body angular rates and masses (dry, descent, ascent and RCS
  propellant), all in SI units.
- **Force models and integrator** (`dynamics`): a `Model` gives the acceleration, angular
  acceleration and propellant flow for a time and a state; `rk4` advances the state over one step
  with the classic fourth-order Runge–Kutta method, renormalises the attitude and stops propellants
  at zero. `Coast` (no force) is the model until the engines, RCS and gravity arrive (APS-42 to
  APS-44).
- **Descent engine** (`dps`): the DPS as a force model. It reads the computer's commands once per
  step (`Model::advance`): ENGINE ON/OFF, the thrust request (10–65% of rated, or the fixed
  throttle point at 92.5%), the gimbal trim drives. It gives the thrust and the propellant flow,
  and exposes fuel and oxidizer, the four tank gauges, the low-level light (5.6%), the centre of
  gravity and the engine torque. Every figure is cited to `docs/sources.md` in the code; the
  centre-of-gravity positions are placeholders until the LM-5 mass properties are checked.
- **Random numbers** (`rng`): xoshiro256**, seeded through SplitMix64.
- **The simulation** (`simulation`): owns the mission elapsed time (MET), the state, the generator
  and the model. `Simulation::step` integrates the vehicle, advances the MET and steps the guidance
  computer (through the `Agc` trait) by the same 20 ms: the MET is the only clock of a run.

## Determinism

The same starting state, model, seed and inputs give a bit-identical run on Windows, macOS and
Linux (constitution III). To keep it so, simulation code uses only the floating-point operations
IEEE-754 rounds exactly (`+`, `-`, `*`, `/`, `sqrt`), never `mul_add` nor library functions such as
`sin`, `cos`, `exp` or `powf`, whose last bit differs between platforms. Random numbers are drawn
once per step, outside the integrator, never inside a model. The test
`reference_run_bits_are_pinned` pins the exact bits of a 60 s reference run; the CI runs it on the
three platforms.
