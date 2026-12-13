# Implementation Plan: Descent propulsion system model

**Branch**: `aps-42-dps-model` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/042-dps-model/spec.md`

## Summary

Add a `dps` module to `apollosim-sim`: a `Dps` force model that reads the computer's commands once
per step (engine latch, thrust request, trim drives), moves its throttle (0.2 s delay, then
rate-limited travel) and gimbal (0.2°/s, ±6°, stand-in trim toward the centre of gravity), and
gives the integrator the thrust acceleration and the propellant flow. It exposes fuel and
oxidizer quantities, tank gauges, the latched low-level light, the centre of gravity and the engine
torque. The `Model` trait gains a once-per-step `advance` hook that `Simulation::step` calls with
the last commands before integrating.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new (`apollosim-agc` I/O types already used by the sim crate).

**Storage**: N/A

**Testing**: `cargo test -p apollosim-sim`; scenario tests over a full burn at 50 steps/s.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: a full 600 s burn (30,000 steps) in well under a second in debug tests.

**Constraints**: exactly rounded `f64` operations only (APS-41 rule); constants converted from
imperial units at compile time with exact factors (1 lbf = 4.4482216152605 N, 1 lb = 0.45359237 kg).

**Scale/Scope**: one new module (~400 lines with tests), a default method on `Model`, one line in
`Simulation::step`, sources inventory entry SRC-25.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Thrust range, FTP, gimbal range, gauges, low-level threshold [SRC-13]; loads and mixture ratio [SRC-08]; exhaust velocity, lag, throttle rate [SRC-01]; gimbal rate [SRC-25, added to `docs/sources.md`]. Simplifications (constant Isp, pure delay, placeholder c.g. positions, trim sign) are listed in the spec and the docs. |
| II. Layered Architecture | Pass. All in `apollosim-sim`; reads `apollosim-agc::io::Commands` only. |
| III. Deterministic Simulation | Pass. Commands read once per step outside RK4; no trigonometry (gimbal held as tangents); no randomness. The golden test of APS-41 is unchanged. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A (no UI). |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass, target above 90%. |
| XI. Documentation | sim README, crate docs, CHANGELOG, `docs/sources.md` (SRC-25, epic matrix). Not visible to the player: no site change. |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/042-dps-model/
├── plan.md, research.md, data-model.md, quickstart.md, tasks.md
└── contracts/dps-api.md
```

### Source Code (repository root)

```text
crates/apollosim-sim/src/
├── dps.rs          # new: Dps model, constants, gauges, gimbal, c.g.
├── dynamics.rs     # Model::advance default hook
├── simulation.rs   # step calls model.advance(STEP, &state, &commands) before rk4
└── lib.rs          # pub mod dps; docs
crates/apollosim-sim/README.md, CHANGELOG.md, docs/sources.md
```

**Structure Decision**: one module; the app is untouched (keeps `Coast`).

## Complexity Tracking

None.
