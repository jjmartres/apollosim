# Implementation Plan: Touchdown detection and landing assessment

**Branch**: `aps-45-touchdown` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/045-touchdown/spec.md`

## Summary

A new `touchdown` module of the simulation places the four footpads and three probes on the
vehicle, lights LUNAR CONTACT when a probe tip reaches the ground, and assesses the landing when the
first footpad reaches it, against the landing gear's design limits [SRC-28]. The vehicle then
rests. The terrain gains boulders, felt by the footpads and probes only. The simulation keeps the
crew's controls, so ABORT can end a descent, and ends it as fuel exhausted when the descent tanks
run dry.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**:

- Unit tests in `apollosim-sim`: boulders, footpad geometry, each outcome from a state set just
  above the ground, the light, the rest, abort and fuel exhausted.
- The closed loop from pre-PDI to a nominal P66 landing with a levelling pilot (SC-001).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: a few terrain look-ups per step: negligible.

**Constraints**: exactly rounded operations only (`sqrt`, `atan2` from the crate's math); the radar
and `Terrain::height` unchanged so the pinned runs stay bit-identical.

**Scale/Scope**: `terrain.rs` (boulders), new `touchdown.rs`, `simulation.rs` (crew, touchdown,
rest), `lib.rs`; docs: sources (SRC-28), sim README, CHANGELOG.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. Geometry, envelope, slope, attitude and rate limits from SRC-28 (added to `docs/sources.md`), Apollo 11 touchdown from SRC-08 5.4. The footpad depth is a documented placeholder (gap). |
| II. Layered Architecture | Pass: sim only; reads the agc's `Crew` type as before. |
| III. Deterministic Simulation | Pass: boulders are a pure function of seed and position. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass. |
| VI. Accessibility & Theming | N/A (no screen change). |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass. |
| X. Code Coverage | Pass. |
| XI. Documentation | Sim README, CHANGELOG, sources; the site's feature list is checked after merge. |

Post-design re-check: unchanged, all pass.

## Project Structure

```text
crates/apollosim-sim/src/terrain.rs      # boulders: Terrain::boulder, Terrain::ground
crates/apollosim-sim/src/touchdown.rs    # gear geometry, LUNAR CONTACT, assessment, outcomes
crates/apollosim-sim/src/simulation.rs   # crew controls, touchdown each step, rest after it
docs/sources.md                          # SRC-28
```

## Complexity Tracking

None.
