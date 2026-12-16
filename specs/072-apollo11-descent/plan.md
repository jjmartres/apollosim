# Implementation Plan: Apollo 11 powered descent scenario

**Branch**: `aps-72-apollo11-descent` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/072-apollo11-descent/spec.md`

## Summary

A new simulation module `scenario` builds the Apollo 11 descent (`Flight::apollo11(Options)`): the
LM on the orbit through the sourced PDI point, 600 s before it, with the LM-5 masses, the
simplified computer in P63, the event log and CAPCOM; `Flight::step` advances it all. The terrain
gains a boulder switch; the clock can start at a GET; the simulation can be built with a given
terrain and clock. The application builds a `Flight` at launch, steps it, draws every instrument
from it and binds the crew's controls; the select screen offers the three options.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: none new.

**Testing**: sim tests: PDI conditions against SRC-08, masses, options, a full no-input landing
(PRO answers only) within 1 km for each option combination, alarms with V16N68; app tests: launch,
log, keys reaching the crew controls, Esc back, options on the select screen; snapshots for the
briefing options.

**Target Platform**: Windows, macOS, Linux

**Project Type**: cargo workspace

**Performance Goals**: a flying cockpit frame within 8 ms at 160×48 (window ≈ 1.5 ms, instruments
< 0.5 ms); simulation steps at ×10 warp (500 steps/s) well within a frame.

**Constraints**: deterministic; the cockpit opened directly keeps its pre-flight behaviour.

**Scale/Scope**: sim `scenario.rs` (new), `terrain.rs`, `time.rs`, `simulation.rs`; tui
`mission_select.rs` (options), layout unchanged; app `app.rs`, `keys.rs`, `main.rs`; docs.

## Constitution Check

| Principle | Status |
| --- | --- |
| I. Historical Fidelity | Pass: PDI, target, masses from SRC-08 tables; derived values and gaps documented in sources.md. |
| II. Layered Architecture | Pass: the scenario in sim (headless, uses the agc crate), drawing in tui, keys in the binary. |
| III. Deterministic Simulation | Pass: fixed seed, fixed step. |
| IV. Test-First | Pass. |
| V–X | Pass: coverage held, gates unchanged. |
| XI. Documentation | CHANGELOG, READMEs (controls), sources.md (PDI gap closed), roadmap notes; the site's controls. |

Post-design re-check: unchanged.

## Project Structure

```text
crates/apollosim-sim/src/{scenario,terrain,time,simulation,lib}.rs
crates/apollosim-tui/src/widgets/mission_select.rs
crates/apollosim/src/{app,keys,main,cli}.rs
```

## Complexity Tracking

None.
