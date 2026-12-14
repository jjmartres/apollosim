# Implementation Plan: P63 braking phase guidance

**Branch**: `aps-34-p63-braking` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/034-p63-braking/spec.md`

## Summary

P63 in the simplified LGC. A new `landing` module carries Luminary's lunar landing guidance:
the ignition algorithm (IGNALG: coasting state at TIG + ZOOMTIME, Newton step DDUM on the
Apollo 11 ignition criterion), the guidance frame (CGCALC), the time to go (cubic, Newton),
quadratic guidance with the lead-time coefficients of QUADGUID, the thrust-acceleration limit
(AFCCALC), the throttle control with hysteresis (THROTTLE_CONTROL_ROUTINES) and the phase
switch at TENDBRAK. A `burnbaby` module sequences the ignition from the clock (TIG−35 blank,
TIG−30 V06N62, ullage, V99N62, PRO, ignition, ullage off, ZOOM). Navigation gains a coasting
predictor, a cycle counter and the LR altitude update (POSUPDAT). PINBALL gains P63/P64, V99
handling (PRO/V34) and nouns 61 and 62; nouns 63 and 68 get their values.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: unit tests in `apollosim-agc` (ignition algorithm, frame, time to go, guidance
coefficients, throttle hysteresis, sequencing, nouns, LR update); closed-loop test in
`apollosim-sim` flying the real LGC on the `Lm` model from a pre-PDI state through high gate
(SC-001 to SC-004, SC-006) and an LR update test (SC-005).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: IGNALG runs once per P63 selection (a few hundred 2-s coasting steps per
iteration, a handful of iterations); a guidance pass is a few hundred flops every 2 s.

**Constraints**: exactly rounded operations only (sqrt allowed); agc independent of sim.

**Scale/Scope**: new `simplified/landing.rs`, `simplified/burnbaby.rs`; `navigation.rs`,
`pinball.rs`, `nouns.rs`, `mod.rs`; sim closed-loop tests; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Every constant from SRC-26 (pad load) or SRC-01; equations from LUNAR_LANDING_GUIDANCE_EQUATIONS, THE_LUNAR_LANDING, BURN_BABY_BURN, THROTTLE_CONTROL_ROUTINES, SERVICER; simplifications listed in research.md and the README. |
| II. Layered Architecture | Pass. All in agc; sim only in tests. |
| III. Deterministic Simulation | Pass. Pinned bits for the closed-loop run. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A. |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass (> 90 %). |
| XI. Documentation | agc README, CHANGELOG, roadmap note. No site change (nothing visible by default). |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
specs/034-p63-braking/  plan, research, data-model, quickstart, tasks, contracts/p63-api.md
crates/apollosim-agc/src/simplified/landing.rs     # new: IGNALG, CG, TTF, QUADGUID, throttle
crates/apollosim-agc/src/simplified/burnbaby.rs    # new: ignition sequence
crates/apollosim-agc/src/simplified/navigation.rs  # coast, cycle count, LR altitude update
crates/apollosim-agc/src/simplified/pinball.rs     # P63/P64, V99 PRO and V34
crates/apollosim-agc/src/simplified/nouns.rs       # N61, N62, N63/N68 values
crates/apollosim-agc/src/simplified/mod.rs         # wiring, commands
crates/apollosim-sim/src/simulation.rs             # closed-loop braking-phase tests
```

## Complexity Tracking

None.
