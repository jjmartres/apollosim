# Implementation Plan: Undocking and descent orbit insertion

**Branch**: `aps-123-undock-doi` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/123-undock-doi/spec.md`

## Summary

Phase 04 of Apollo 11 becomes flyable in the lunar module, as a new `FlightPhase::Undocking` of
the LM flight (`scenario::Flight`), like the ascent and the rendezvous:

- **Start.** 100:12:00, at undocking. The start state is built backwards from phase 05's own
  start (102:23:05): coasted back to DOI's cutoff, DOI undone, coasted back to undocking. So a
  DOI flown as the PAD says ends on phase 05's start. Columbia is the target spacecraft.
- **Ground.** The LM state vector is uplinked, the DOI and PDI PADs are read up at Apollo 11's
  times; the DOI ΔV is solved over the finite burn (10% then 40%) to reach phase 05's start.
  Columbia flies its scripted separation burn. The radio is lost behind the Moon.
- **Computers.** The LM gets P30 and P40 (DPS) on both computers:
  - the simplified LGC: a new program pair built on the CMC's P30/P40 and BURNBABY's DPS
    ignition sequence;
  - Luminary099: a DOI setup and an in-flight LM state vector uplink; its own P30/P40 run.
- **Crew.** A manual throttle (the TTCA's throttle) raises the DPS from 10% to 40%.
- **Time.** `Flight` gains event jumps (recorded), as the cruise has.
- **Around it.** Outcome, score and debrief (burn vs table 7-V, end state vs phase 05's start),
  hints, mission select, docs and site.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui, crossterm (unchanged); no new crate

**Storage**: save files (`Recording` with `FlightPhase`, save name `doi`)

**Testing**: `cargo test`; full-flight test `crates/apollosim-sim/tests/undocking.rs` per computer

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (rope → agc → sim → tui → bin)

**Performance Goals**: 50 Hz steps; jumps coast analytically, so a full flight with jumps takes
under 20 s of computation with Luminary099 in the tests

**Constraints**: determinism (acts and jumps recorded by tick), trigonometry through
`apollosim_agc::trig`, no AI mention, historical sources cited

**Scale/Scope**: about 1,800 lines across agc, sim, tui and bin, plus docs

## Constitution Check

- **I. Historical fidelity**: SRC-08 1971 edition (event list, tables 7-II and 7-V, table B-1);
  new SRC-48, the AFJ for Apollo 11 day 5 (PADs, calls, LOS/AOS, the separation); SRC-01
  Luminary099 for P30/P40 and the DPS ignition (`P30-P37.agc`, `P40-P47.agc`,
  `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`). Placeholders (the separation burn's direction,
  the start state built backwards) are named in research.md.
- **II. Layered architecture**: P30/P40 in the computers; the jumps, the targeting, Columbia and
  the outcome in the simulation; the panels receive readings.
- **III. Determinism**: jumps recorded as acts and replayed.
- **IV. Test-first**: the start state's continuity, the DOI solver, the LGC P30/P40, the throttle,
  the Luminary uplink and the jumps come with tests first; the full flights are the acceptance.
- **V. Performance**: jumps coast analytically.
- **VI. Accessibility**: LOS/AOS and the throttle shown as text.
- **VII–X**: gates, conventions, portability, coverage.
- **XI. Documentation**: README, CHANGELOG, crate READMEs, `docs/sources.md` (SRC-48), roadmap,
  site, help.

Result: PASS (re-checked after design: PASS).

## Project Structure

### Documentation (this feature)

```text
specs/123-undock-doi/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/io.rs                    # Crew.throttle (manual TTCA throttle)
crates/apollosim-agc/src/simplified/p40.rs        # NEW: LGC P30/P40 (DPS), N33/N81/N42/N40/N85
crates/apollosim-agc/src/simplified/{mod,pinball,nouns}.rs  # program list, gates, nouns
crates/apollosim-agc/src/emulator/luminary.rs     # apollo11_doi setup, uplink(get, lm, csm)
crates/apollosim-sim/src/dps.rs                   # manual throttle: max(auto, manual)
crates/apollosim-sim/src/doi.rs                   # NEW: start state, plan, solve, timeline
crates/apollosim-sim/src/scenario.rs              # FlightPhase::Undocking, jumps, ground, finish
crates/apollosim-sim/src/touchdown.rs             # Outcome::DescentOrbit, NoDoi
crates/apollosim-sim/src/{capcom,events,mission,debrief,hints}.rs
crates/apollosim-sim/tests/undocking.rs           # NEW: full flight per computer
crates/apollosim-tui/src/widgets/…                # PAD panel, debrief rows
crates/apollosim/src/{app,keys}.rs                # launch, j for flights, throttle keys
README.md, CHANGELOG.md, docs/, site/index.html
```

**Structure Decision**: extend the LM flight with a phase, as the ascent and the rendezvous did;
the cockpit, recording, replay, debrief and hints come along.

## Complexity Tracking

No violation.
