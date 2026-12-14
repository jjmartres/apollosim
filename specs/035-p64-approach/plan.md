# Implementation Plan: P64 approach and Landing Point Designator redesignation

**Branch**: `aps-35-p64-approach` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/035-p64-approach/spec.md`

## Summary

The landing guidance gains a movable landing site (REDESIG), the window vector (EXBRAK, EXNORM)
handed to the autopilot, the P64 entry (DELTTFAP), P65 velocity nulling (VERTGUID), and the
redesignation time and LPD angle (TDISPSET, LOOKANGL). The autopilot learns to turn the window
about the thrust axis (FINDCDUW). BURNBABY's guidance loop drives the P64 displays (P64DISPS,
PRO enables redesignation), the hand-controller clicks (PITFALL/REDESMON), the LR antenna
position-2 command near high gate (HIGATASK) and the reasonableness test (POSUPDAT).

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: unit tests in `apollosim-agc` (redesignation geometry, LPD angle, TREDES, window
vector, DAP roll toward the window, P65 law, reasonableness); closed-loop test in
`apollosim-sim` from the pre-PDI state to P65 (SC-001 to SC-005).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: negligible (a few vector operations per pass).

**Constraints**: exactly rounded operations only (`trig::asin` for the LPD angle); agc
independent of sim.

**Scale/Scope**: `landing.rs`, `burnbaby.rs`, `dap.rs`, `mod.rs`, `nouns.rs`; sim tests; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Constants from SRC-26 (DELTTFAP, DELQFIX, V2FG, TAUVERT, TENDAPPR, TCGFAPPR) and SRC-01 (AZEACH, ELEACH, DEPRCRIT, PROJMAX/MIN, TREDES scaling); simplifications documented. |
| II. Layered Architecture | Pass. |
| III. Deterministic Simulation | Pass. Re-pinned bits. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass. |
| XI. Documentation | agc README, CHANGELOG, roadmap note on the step sizes. No site change. |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
crates/apollosim-agc/src/simplified/landing.rs   # site, window, REDESIG, LOOKANGL, TREDES, P65
crates/apollosim-agc/src/simplified/dap.rs       # window: roll about the thrust axis
crates/apollosim-agc/src/simplified/burnbaby.rs  # P64/P65 displays, clicks, HIGATASK
crates/apollosim-agc/src/simplified/mod.rs       # radar position 2, reasonableness test
crates/apollosim-agc/src/simplified/nouns.rs     # N64, N60 values
crates/apollosim-sim/src/simulation.rs           # closed loop to P65
```

## Complexity Tracking

None.
