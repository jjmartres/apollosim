# Implementation Plan: Lunar ascent and orbit insertion

**Branch**: `aps-102-ascent` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

## Summary

Apollo 11's phase 07 "Ascent to orbit" becomes flyable. The flight starts at 124:18:00 with Eagle
at rest at the descent scenario's landing site, P12 selected at its flashing V06N33 and the
ascent PAD's targets in N76.

- **Vehicle** (`apollosim-sim`): an ascent engine model (3,464 lbf, 309.4 s, no throttle, inhibited
  until staging) beside the descent engine; staging (ABORT STAGE in the ascent phase) drops the
  descent stage's structure and propellant; the LM is held on the surface until the ascent engine
  lifts it; the rigid body takes the ascent-stage inertia fits once staged.
- **Simplified computer** (`apollosim-agc`): P12 — V06N33, V06N76 (loadable), the ignition
  sequence of the descent's BURNBABY (blank, V99, PRO), the vertical rise to 40 ft/s, the pitch-over
  and an explicit ascent guidance to 60,000 ft, the targets' radial and horizontal velocity, and the
  cutoff on time to go.
- **Luminary099** (`apollosim-agc` emulator): its own P12, set up from the surface (pad load, LM on
  the surface, CSM state, ascent DAP); the still-Moon adaptation extended to P12; ascent engine
  and staging discretes wired (channel 30 bits 3 and 4).
- **Scenario** (`apollosim-sim`): `Options::phase` (descent or ascent), the ascent world, the end of
  the flight at cutoff (in orbit or not) or at a crash, the insertion and orbit for the debrief,
  Evans' CAPCOM calls; saved flights record the phase.
- **Front-end** (`apollosim-tui`, `apollosim`): phase 07 flyable for Apollo 11; the propulsion
  panel shows the ascent engine; the debrief shows the insertion and the ascent charts.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui; no new crates

**Storage**: saved flights gain `phase=ascent` (absent = descent)

**Testing**: cargo test; full-flight tests in `crates/apollosim-sim/tests/ascent.rs`

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (bin + libraries)

**Performance Goals**: the ascent steps like the descent (one model step, one computer step)

**Constraints**: the descent flights unchanged; determinism for replays

**Scale/Scope**: a new engine model, a new program in the simplified computer, emulator set-up
for P12, scenario, debrief, CAPCOM and front-end changes; one full-flight test file

## Constitution Check

- **I. Historical fidelity**: every number from SRC-08 (mission report) and SRC-38 (ALSJ "Return to
  Orbit", new); P12's behaviour from SRC-01 (`P12.agc`, `ASCENT_GUIDANCE.agc`). Placeholders
  (RCS at lift-off, descent stage dry mass) are named as such (research R1).
- **II. Layered architecture**: engines and staging in the simulation; P12 in the computers; the
  TUI receives values; layering script unchanged.
- **III. Determinism**: no wall-clock, `apollosim_agc::trig` in the simplified guidance.
- **IV. Test-first**: unit tests for the engine, staging, surface hold, P12 displays and guidance
  laws; full flights with both computers; debrief and save round trip.
- **V. Performance**: one extra model per step.
- **VI. Accessibility**: Catppuccin tones reused; no new colours.
- **VII–X. Gates and coverage**: fmt, clippy, tests, layering, deny, coverage > 90%, package.
- **XI. Documentation**: README, crate READMEs, CHANGELOG, roadmap, site and sources (SRC-38) in
  this PR.

No violation.

## Project Structure

```text
crates/apollosim-sim/src/aps.rs            # new: ascent engine
crates/apollosim-sim/src/simulation.rs     # engines, staging, surface hold
crates/apollosim-sim/src/attitude.rs       # ascent inertia fits
crates/apollosim-sim/src/scenario.rs       # phase, ascent world, end, insertion
crates/apollosim-sim/src/mission.rs        # phase 07 flyable, ascent data
crates/apollosim-sim/src/debrief.rs        # ascent profile and insertion
crates/apollosim-sim/src/capcom.rs         # Evans' calls
crates/apollosim-agc/src/simplified/p12.rs # new: P12 and ascent guidance
crates/apollosim-agc/src/emulator/*        # P12 set-up, staging discretes
crates/apollosim-tui/src/widgets/*         # propulsion, debrief, mission select
crates/apollosim/src/app.rs                # launching the phase
crates/apollosim-sim/tests/ascent.rs       # new: full flights
```

## Complexity Tracking

| Risk | Mitigation |
| --- | --- |
| Luminary099's P12 needs a surface set-up never exercised | spike first (research R6), adapt the still-Moon rule; document what the adapter does |
| Guidance accuracy within tolerances | explicit guidance with tgo iteration, tuned against SRC-08's insertion |
