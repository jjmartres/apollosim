# Implementation Plan: Simulation clock and deterministic integrator

**Branch**: `aps-41-sim-integrator` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/041-sim-integrator/spec.md`

## Summary

Give `apollosim-sim` the vehicle state (position, velocity, quaternion attitude, body rates,
masses), a pluggable force model, a classic RK4 step, a seedable xoshiro256** generator and a
`Simulation` that owns the mission elapsed time (the existing 20 ms `SimClock`). One
`Simulation::step` advances the MET, integrates the vehicle and steps the guidance computer through
the `Agc` trait. The application loop drives time only through the simulation.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new; `apollosim-sim` gains the internal `apollosim-agc` dependency
(for the `Agc` trait and its I/O types), which the layering rules allow.

**Storage**: N/A

**Testing**: `cargo test`; analytic cases, step-halving convergence, bit-for-bit golden test run by
the three-OS CI matrix.

**Target Platform**: Windows, macOS, Linux (x86_64, aarch64)

**Project Type**: cargo workspace (library crate + binary)

**Performance Goals**: one step (4 model evaluations) well under 1 µs; 50 steps/s at ×1, 500 at ×10.

**Constraints**: f64 only with exactly rounded operations (+ − × ÷ √); no `mul_add`, no `sin`,
`cos`, `exp`, `powf` in simulation code (tests may use them for reference values).

**Scale/Scope**: four new modules in `apollosim-sim`, the app loop rewired.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | N/A. No historical data in this story; units are SI. |
| II. Layered Architecture | Pass. Everything lives in `apollosim-sim`; it depends on `apollosim-agc` through the `Agc` trait only, as its README allows. `scripts/check-layering.sh` stays green. |
| III. Deterministic Simulation | Pass. This story implements it: fixed step, explicit seedable generator, exactly rounded arithmetic, golden test across the CI matrix. |
| IV. Test-First | Pass. The tasks write the failing tests first. |
| V. Performance Budget | Pass. A step costs a few hundred floating-point operations. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. Every gate runs before the PR. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. No platform code; the golden test guards cross-platform bits. |
| X. Code Coverage | Pass. Target above 90%. |
| XI. Documentation | sim README, crate docs, CHANGELOG. No user-visible change, so no site update is expected. |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/041-sim-integrator/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/sim-api.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/apollosim-sim/
├── Cargo.toml          # + apollosim-agc
├── README.md           # state, integrator, determinism
└── src/
    ├── lib.rs          # modules, docs
    ├── time.rs         # unchanged (SimClock = MET)
    ├── math.rs         # new: Vec3, Quat (exactly rounded ops only)
    ├── rng.rs          # new: SplitMix64 + xoshiro256**
    ├── state.rs        # new: State, Masses
    ├── dynamics.rs     # new: Model trait, Derivative, Coast, rk4 step
    └── simulation.rs   # new: Simulation (MET, state, rng, model, agc stepping)
crates/apollosim/src/app.rs   # loop drives Simulation; MET pill from it
```

**Structure Decision**: all new code in `apollosim-sim`; the binary only swaps its clock and
direct `agc.step` call for `Simulation::step`.

## Complexity Tracking

None.
