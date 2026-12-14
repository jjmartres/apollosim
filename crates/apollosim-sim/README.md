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
  at zero. `Coast` is the model with no force.
- **Descent engine** (`dps`): the DPS as a force model. It reads the computer's commands once per
  step (`Model::advance`): ENGINE ON/OFF, the thrust request (10–65% of rated, or the fixed
  throttle point at 92.5%), the gimbal trim drives. It gives the thrust and the propellant flow,
  and exposes fuel and oxidizer, the four tank gauges, the low-level light (5.6%), the centre of
  gravity and the engine torque. Every figure is cited to `docs/sources.md` in the code; the
  centre-of-gravity positions are placeholders until the LM-5 mass properties are checked.
- **The Moon** (`moon`): the frame (Moon-centred, non-rotating, X through the landing site, Z
  downrange, Y cross-range), the flight software's gravitational parameter, the landing-site radius
  loaded in LM-5's computer, and `Gravity<M>`, which adds central gravity to any force model.
- **Terrain** (`terrain`): a seeded crater field above the landing-site sphere, in tangent-plane
  coordinates around the site, with a flat disc of 200 m at the site. Heights are a pure function
  of the point and the seed, for the radar now and the window view later.
- **Landing radar** (`radar`): slant range along the altimeter beam, marched to the terrain, and
  velocity on the antenna axes, with noise; antenna positions 1 and 2 as loaded in LM-5's computer,
  5 s of travel between them; data good within 44,000 ft (range) and 28,000 ft (velocity, lost at
  zero Doppler); low scale below 2,500 ft.
- **Random numbers** (`rng`): xoshiro256**, seeded through SplitMix64; independent streams per
  subsystem; approximately normal draws by sums of uniforms.
- **The simulation** (`simulation`): owns the mission elapsed time (MET), the state, the generator,
  the model, the terrain and the radar. `Simulation::step` integrates the vehicle, advances the MET,
  reads the radar and steps the guidance computer (through the `Agc` trait) with that sensor data,
  by the same 20 ms: the MET is the only clock of a run.

## Determinism

The same starting state, model, seed and inputs give a bit-identical run on Windows, macOS and
Linux (constitution III). To keep it so, simulation code uses only the floating-point operations
IEEE-754 rounds exactly (`+`, `-`, `*`, `/`, `sqrt`), never `mul_add` nor library functions such as
`sin`, `cos`, `exp` or `powf`, whose last bit differs between platforms. Random numbers are drawn
once per step, outside the integrator, never inside a model, each subsystem from its own stream. The test
`reference_run_bits_are_pinned` pins the exact bits of a 60 s reference run; the CI runs it on the
three platforms.
