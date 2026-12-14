# Implementation Plan: LGC navigation: IMU readings and state vector

**Branch**: `aps-109-lgc-navigation` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/109-lgc-navigation/spec.md`

## Summary

The simplified LGC gains a navigation module. Every step it turns the CDU angles into the
body-to-stable-member matrix (CDUTRIG, `*NBSM*`) with new deterministic `sin`/`cos`. While a
state vector is loaded, it sums the PIPA pulses and, every 2 s of its clock from the epoch, runs
SERVICER's average-G step (CALCRVG) with the Moon's central gravity (CALCGRAV, lunar case).

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: `cargo test -p apollosim-agc` (trig, navigation); `apollosim-sim` tests fly the
computer alongside the simulation (SC-001, SC-002, SC-003).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: one navigation cycle in well under a microsecond.

**Constraints**: exactly rounded operations only (APS-41); agc stays independent of sim.

**Scale/Scope**: `apollosim-agc/src/trig.rs` (sin, cos), new
`apollosim-agc/src/simplified/navigation.rs`, `Lgc` gains `navigation`; sim tests; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. CALCRVG, CALCGRAV, READACCS 2 s, −MUDT1, KPIP1, CDUTRIG [SRC-01]; simplifications (identity REFSMMAT, average-G coasting) in the spec. |
| II. Layered Architecture | Pass. All in `apollosim-agc`; integration tests in `apollosim-sim`, which already depends on it. |
| III. Deterministic Simulation | Pass. No libm; pinned bits. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass; pinned bits on three OSes. |
| X. Code Coverage | Pass. |
| XI. Documentation | agc README, crate docs, CHANGELOG. No site change (nothing visible). |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
specs/109-lgc-navigation/  plan, research, data-model, quickstart, tasks, contracts/navigation-api.md
crates/apollosim-agc/src/trig.rs                   # + sin, cos
crates/apollosim-agc/src/simplified/navigation.rs  # new: StateVector, Navigation
crates/apollosim-agc/src/simplified/mod.rs         # Lgc.navigation, stepped each step
crates/apollosim-sim/src/simulation.rs             # tests: computer alongside the truth
crates/apollosim-agc/README.md, CHANGELOG.md
```

**Structure Decision**: navigation is part of the simplified LGC, like the executive and pinball.

## Complexity Tracking

None.
