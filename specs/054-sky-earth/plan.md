# Implementation Plan: Sky, Earth and lighting

**Branch**: `aps-54-sky-earth` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/054-sky-earth/spec.md`

## Summary

A new sim module `sky` ports the flown computer's LSPOS (Sun and Moon) and MOONMX (Moon-fixed
frame) with their constants, and the 37-star catalogue, and expresses Sun, Earth and stars in the
simulation frame at a mission time. `moon::sun()` becomes the ephemeris Sun at touchdown. The
terrain view draws the Earth disc and, when no ground is in view, the stars; it gains a pixel mask
so the commander's window counts only its own pixels.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Storage**: N/A

**Testing**: sim unit tests (Sun elevations vs SRC-08, Earth position and phase, catalogue);
tui tests (Earth in the window windows-up, lit side, stars rule, mask); benchmark.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace, library change

**Performance Goals**: window < 8 ms.

**Constraints**: sim code uses `apollosim_agc::trig` and exactly rounded operations only.

**Scale/Scope**: `sky.rs` (new), `moon.rs`, `terrain_view.rs`, `window.rs`, docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: ephemeris, orientation, catalogue, distances from SRC-01; epoch from SRC-26; checked against SRC-08 and SRC-06. |
| II. Layered Architecture | Pass. |
| III. Deterministic Simulation | Pass: AGC trig. |
| IV. Test-First | Pass. |
| V. Performance Budget | Pass: benchmarked. |
| VI. Accessibility & Theming | Pass: theme colours (Earth `blue`, stars `text`/glow). |
| VII–X | Pass. |
| XI. Documentation | sim and tui READMEs, sources usage lines, CHANGELOG. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-sim/src/sky.rs                   # LSPOS, MOONMX, catalogue, Sky
crates/apollosim-sim/src/moon.rs                  # sun() from the ephemeris
crates/apollosim-tui/src/widgets/terrain_view.rs  # Earth, stars, mask
crates/apollosim-tui/src/widgets/window.rs        # sky through the window
```

## Complexity Tracking

None.
