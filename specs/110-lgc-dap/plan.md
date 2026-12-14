# Implementation Plan: LGC digital autopilot

**Branch**: `aps-110-lgc-dap` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/110-lgc-dap/spec.md`

## Summary

A digital autopilot in the simplified LGC: every 100 ms, a per-axis estimator turns the CDU
attitude matrix into errors, rates and offset accelerations relative to a target attitude; a
phase-plane law picks jet on-times for the P couples and the U/V groups of Luminary's tables;
in AUTO the target turns toward a commanded thrust direction at the maneuver rate. With thrust,
TIMEGMBL drive times trim the descent engine. Navigation keeps the LM mass (MASSMON). The
simulation's pitch-trim sign is corrected to the flight software's.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: `cargo test -p apollosim-agc dap`; closed-loop tests in `apollosim-sim` with the
real LGC flying the `Lm` model (SC-001 to SC-004).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: one DAP cycle in well under a microsecond.

**Constraints**: exactly rounded operations only (deterministic `trig`); agc independent of sim.

**Scale/Scope**: new `apollosim-agc/src/simplified/dap.rs`; `navigation.rs` (mass); `mod.rs`
(Lgc.dap, commands); `apollosim-sim/src/dps.rs` (pitch sign); sim tests; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Jet tables, deadbands, cycle, fits, ACCDOT, TIMEGMBL, DAXMAX, MASSMON [SRC-01]; gimbal rate [SRC-25]; simplified estimator and law documented. |
| II. Layered Architecture | Pass. |
| III. Deterministic Simulation | Pass. Pinned bits. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass. |
| XI. Documentation | agc and sim READMEs, CHANGELOG. No site change. |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
specs/110-lgc-dap/  plan, research, data-model, quickstart, tasks, contracts/dap-api.md
crates/apollosim-agc/src/simplified/dap.rs         # new
crates/apollosim-agc/src/simplified/navigation.rs  # mass, last Δv
crates/apollosim-agc/src/simplified/mod.rs         # Lgc.dap, jets and trim in Commands
crates/apollosim-sim/src/dps.rs                    # +pitch tilts thrust toward −Z
crates/apollosim-sim/src/simulation.rs             # closed-loop tests
```

## Complexity Tracking

None.
