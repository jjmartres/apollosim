# Implementation Plan: Inertial measurement unit model

**Branch**: `aps-108-imu-model` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/108-imu-model/spec.md`

## Summary

A perfect IMU in the simulation: gimbal angles extracted from the attitude in the flight
software's Y-Z-X order, rounded to CDU counts, and PIPA pulses counting the non-gravitational
velocity change per step with carried fractions. Force models gain a `gravity` method so the IMU
can leave gravity out. A deterministic arctangent (Cephes rational approximation, exactly rounded
operations only) lives in `apollosim-agc::trig`, shared later by the computer. The simulation
fills `Sensors.imu` every step. The roadmap gains APS-108 to APS-110.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: `cargo test -p apollosim-agc trig`, `cargo test -p apollosim-sim imu`; pinned bits.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: one IMU reading in well under a microsecond.

**Constraints**: exactly rounded operations, floor and comparisons only (APS-41); the agc crate
stays independent of the sim.

**Scale/Scope**: new `apollosim-agc/src/trig.rs`, new `apollosim-sim/src/imu.rs`; `Model::gravity`
in `dynamics`, `moon`, `attitude`; `simulation` fills the IMU; roadmap, README, CHANGELOG.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Gimbal order [SRC-01 AX*SR*T], CDU count [SRC-01; SRC-11], PIPA pulse [SRC-01 SERVICER]; perfect-IMU assumptions in the spec. |
| II. Layered Architecture | Pass. `trig` in `apollosim-agc` (no new dependency); IMU in `apollosim-sim`. |
| III. Deterministic Simulation | Pass. No libm; pulses from floor; golden values unchanged (the IMU only reads the state). |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass; pinned bits on three OSes. |
| X. Code Coverage | Pass. |
| XI. Documentation | sim and agc READMEs, crate docs, CHANGELOG, roadmap. No site change. |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
specs/108-imu-model/  plan, research, data-model, quickstart, tasks, contracts/imu-api.md
crates/apollosim-agc/src/trig.rs      # new: atan, atan2, asin (deterministic)
crates/apollosim-agc/src/lib.rs       # pub mod trig
crates/apollosim-sim/src/imu.rs       # new: gimbal_angles, Imu (pulse fractions), measure
crates/apollosim-sim/src/dynamics.rs  # Model::gravity (default zero), pairs add
crates/apollosim-sim/src/moon.rs      # Gravity::gravity
crates/apollosim-sim/src/attitude.rs  # RigidBody forwards gravity
crates/apollosim-sim/src/simulation.rs# Imu owned; sensors.imu filled each step
docs/roadmap.md, READMEs, CHANGELOG.md
```

**Structure Decision**: one module per concern; trig in the lowest crate both sides can use.

## Complexity Tracking

None.
