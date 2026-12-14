# Implementation Plan: Reaction control system and attitude dynamics

**Branch**: `aps-43-rcs-attitude` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/043-rcs-attitude/spec.md`

## Summary

The sixteen LM RCS jets as a force model (numbering, names, systems, quads, thrust, plume loss,
propellant drain from two systems, gauges), a torque term in every force model's derivative (the
descent engine's included), a rigid-body wrapper that turns torque into angular acceleration with
the Euler equations and the flight software's own inertia-versus-mass fits, and the sum of two
force models so the LM flies as `RigidBody<Gravity<(Dps, Rcs)>>`. The vehicle masses gain one RCS
propellant mass per system. The application keeps coasting; the APS-41 golden values are kept
(system B appended at zero).

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: `cargo test -p apollosim-sim`; pinned bits for an LM run with jets firing (CI on three
OSes).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: an RCS derivative and the rigid-body step cost a few hundred nanoseconds;
four evaluations per 20 ms step.

**Constraints**: exactly rounded `f64` operations and comparisons only (APS-41); π enters only as
the scale constant of the Luminary fits, no trigonometry.

**Scale/Scope**: two new modules (`rcs`, `attitude`), changes to `state` (RCS masses per system,
`MassLayout` moved here), `dynamics` (torque, model sum), `dps` (reports its torque), `simulation`
(`Lm` alias), `docs/sources.md` (SRC-27), sim README, CHANGELOG.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Jet numbering and channel bits [SRC-01, SRC-11]; thrust and lever arm [SRC-01 FRCS4, TORKJET1]; plume loss, loads, mixture ratio [SRC-27, new; SRC-08]; inertia fits and mass range [SRC-01, SRC-26]. Assumptions (Isp 290 s, quad height, diagonal inertia, 20 ms firing resolution) in the spec. |
| II. Layered Architecture | Pass. All in `apollosim-sim`; `apollosim-agc::io::Jets` already exists, unchanged. |
| III. Deterministic Simulation | Pass. Pure models; jet states latched in `advance`, constant over the RK4 stages; no trigonometry; golden values kept. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A (no UI). |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass; pinned bits run on the three CI OSes. |
| X. Code Coverage | Pass, target above 90%. |
| XI. Documentation | sim README, crate docs, CHANGELOG, `docs/sources.md` (SRC-27, matrix). Not visible to the player: no site change. |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/043-rcs-attitude/
├── plan.md, research.md, data-model.md, quickstart.md, tasks.md
└── contracts/rcs-attitude-api.md
```

### Source Code (repository root)

```text
crates/apollosim-sim/src/
├── state.rs       # Masses.rcs: [f64; 2] (A, B); MassLayout (moved from dps) + centre_of_gravity
├── dynamics.rs    # Derivative.torque; Derivative addition; Model for (A, B)
├── dps.rs         # derivative reports the engine torque; uses state::MassLayout
├── rcs.rs         # new: JETS table, Rcs model, quantities
├── attitude.rs    # new: inertia(mass), RigidBody<M> wrapper
├── simulation.rs  # Lm alias; golden bits extended with system B
└── lib.rs         # modules and docs
docs/sources.md, crates/apollosim-sim/README.md, CHANGELOG.md
```

**Structure Decision**: one module per concern, wrappers like `Gravity`; the application stays on
`Coast`.

## Complexity Tracking

None.
