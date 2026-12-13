# Data Model: Simulation clock and deterministic integrator

## Vec3

`x, y, z: f64`. Add, sub, scale, dot, cross, norm (√). All exactly rounded operations.

## Quat

`w, x, y, z: f64`, Hamilton convention, body → inertial. `IDENTITY`, product, conjugate,
`rotate(Vec3)`, `normalized()`.

- Validation: after each step |q| = 1 within 1e-15 (renormalised); a zero-length quaternion never
  occurs from a unit start.

## Masses

`dry, descent, ascent, rcs: f64` (kg); `total()`. As a rate (`Derivative.flow`) the same fields in
kg/s.

- Validation: after each step `descent, ascent, rcs >= 0` (clamped); `dry` is never changed by
  the integrator clamp.

## State

| Field | Type | Unit / frame |
| --- | --- | --- |
| position | Vec3 | m, Moon-centred inertial |
| velocity | Vec3 | m/s, inertial |
| attitude | Quat | body → inertial, unit |
| rates | Vec3 | rad/s, body axes |
| masses | Masses | kg |

Default: zero vectors, identity attitude, zero masses.

## Derivative

| Field | Type | Unit |
| --- | --- | --- |
| acceleration | Vec3 | m/s², inertial |
| angular_acceleration | Vec3 | rad/s², body |
| flow | Masses | kg/s |

## Rng

xoshiro256** state `[u64; 4]`, seeded from a `u64` with SplitMix64. `next_u64()`, `next_f64()`.

## Simulation

| Field | Meaning |
| --- | --- |
| met | `SimClock`: the mission elapsed time, 20 ms steps |
| state | `State` |
| rng | `Rng` |
| model | `M: Model` (the app uses `Coast`) |
| commands | last `Commands` returned by the computer |

State transition per `step`: `met += STEP` → `state = rk4(model, met_before, state, STEP)` →
renormalise, clamp → `commands = agc.step(STEP, sensors(state))`.
