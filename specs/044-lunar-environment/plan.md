# Implementation Plan: Lunar environment and landing radar

**Branch**: `aps-44-lunar-environment` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/044-lunar-environment/spec.md`

## Summary

Central lunar gravity as a wrapper around any force model, a seeded procedural crater terrain in
tangent-plane coordinates around the landing site, and a landing radar model (two antenna positions,
altimeter beam marched to the terrain, velocity on the antenna axes, noise, data-good, position and
low-scale bits). The computer interface gains the LR position 2 command and the antenna position
and low-scale inputs; the simulation fills the radar sensor data every step from its own random
stream, so the APS-41 golden run is untouched.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: `cargo test -p apollosim-sim -p apollosim-agc`; pinned-bits tests for terrain and
radar (CI on three OSes).

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: one radar reading under 1 ms in release (spec SC-006); terrain height a few
hundred nanoseconds.

**Constraints**: exactly rounded `f64` operations, `floor` and comparisons only (APS-41); beam and
antenna constants precomputed from the sources and checked against trigonometry in tests.

**Scale/Scope**: three new modules (`moon`, `terrain`, `radar`), small additions to
`apollosim-agc::io`, `Simulation`, ADR 0001, `docs/sources.md` (SRC-26).

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass. μ and HBEAMANT [SRC-01]; RLS and LR antenna angles [SRC-26, new]; acquisition ranges, zero-Doppler losses, antenna transit [SRC-08]; low scale [SRC-15, SRC-08]. Simplifications (non-rotating Moon, procedural terrain, assumed noise, no lock-on delay) in the spec. |
| II. Layered Architecture | Pass. Sim code in `apollosim-sim`; interface types in `apollosim-agc::io` (still no dependency on sim or tui). |
| III. Deterministic Simulation | Pass. Terrain is a pure function of point and seed; radar noise from a dedicated seeded stream, drawn once per step outside RK4; no trigonometry. Golden test unchanged. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass (SC-006 checked). |
| VI. Accessibility & Theming | N/A (no UI). |
| VII. Quality Gates | Pass. |
| VIII. Conventions | Pass. |
| IX. Portability | Pass; pinned bits run on the three CI OSes. |
| X. Code Coverage | Pass, target above 90%. |
| XI. Documentation | sim README, crate docs, CHANGELOG, ADR 0001 amendment, `docs/sources.md` (SRC-26, matrix). Not visible to the player: no site change. |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/044-lunar-environment/
├── plan.md, research.md, data-model.md, quickstart.md, tasks.md
└── contracts/environment-api.md
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/io.rs        # RadarPosition, LandingRadar.position/low_scale, Commands.radar_position2
crates/apollosim-sim/src/
├── moon.rs        # new: MU, LANDING_SITE_RADIUS, gravity(), Gravity<M> wrapper
├── terrain.rs     # new: Terrain (seeded craters), height, surface coordinates, altitude
├── radar.rs       # new: LandingRadar (antenna, geometry, limits, noise), measure
├── rng.rs         # Rng::normal (Irwin–Hall), Rng::stream (independent streams)
├── simulation.rs  # terrain + radar owned; sensors filled each step
└── lib.rs         # modules and docs
docs/adr/0001-agc-trait.md, docs/sources.md, crates/apollosim-sim/README.md, CHANGELOG.md
```

**Structure Decision**: one module per concern; the application stays on `Coast` at the origin.

## Complexity Tracking

None.
