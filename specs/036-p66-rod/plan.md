# Implementation Plan: P66 rate-of-descent and P68 landing confirmation

**Branch**: `aps-36-p66-rod` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/036-p66-rod/spec.md`

## Summary

BURNBABY's guidance pass gains R13 (GUILDENSTERN): ATT HOLD and a ROD click start P66. P66
runs its own rate-of-descent law every second (RODCOMP): it extrapolates the velocity with the
accelerometer pulses since the last navigation cycle, then sets the thrust command. The
autopilot gains the hand-controller rate command in ATT HOLD. P68 (LANDJUNK) ends the burn and
flashes V06N43, which uses a new degrees format for the latitude and longitude.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**:

- Unit tests in `apollosim-agc`: the ROD law, R13 selection, the RHC rate law and the DAP turn,
  P68 and N43, and the degrees format.
- A closed-loop test in `apollosim-sim`, from pre-PDI through P65, P66 and the surface to P68
  (SC-001 to SC-005).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: negligible.

**Constraints**: exactly rounded operations only (`trig::asin` and `atan2` for N43); agc
independent of sim.

**Scale/Scope**:

- `io.rs`: crew RHC deflection.
- `simplified/{burnbaby, landing, dap, navigation, nouns, pinball}.rs`.
- `reference.rs`: the degrees format.
- Sim `Pilot` and its test; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Constants from SRC-26 (RODSCALE, TAUROD, LAG/TAU, MINFORCE, MAXFORCE, RLS) and SRC-01 (R13, RODCOMP, RHC law, LANDJUNK). Interpretations are documented. |
| II. Layered Architecture | Pass. |
| III. Deterministic Simulation | Pass. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass. |
| XI. Documentation | The agc README, the CHANGELOG and the roadmap note are updated. The site's APS-30 "coming" line is removed once the epic is complete (site PR, user validation). |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
crates/apollosim-agc/src/io.rs                   # Crew.rhc: deflection counts
crates/apollosim-agc/src/reference.rs            # Format::Degrees
crates/apollosim-agc/src/simplified/landing.rs   # ROD law, Phase::Rod, N43 coordinates
crates/apollosim-agc/src/simplified/navigation.rs# velocity now (pulses since the cycle)
crates/apollosim-agc/src/simplified/burnbaby.rs  # R13, P66 every second, P68
crates/apollosim-agc/src/simplified/dap.rs       # RHC rate command in ATT HOLD
crates/apollosim-agc/src/simplified/{nouns,pinball}.rs  # N43, P66/P68 programs
crates/apollosim-sim/src/simulation.rs           # closed loop to P68
```

## Complexity Tracking

None.
