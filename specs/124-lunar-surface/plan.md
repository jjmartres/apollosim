# Implementation Plan: Lunar surface

**Branch**: `aps-124-lunar-surface` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/124-lunar-surface/spec.md`

## Summary

Phase 06 of Apollo 11 becomes flyable in the lunar module, as a new `FlightPhase::Surface` of the
LM flight (`scenario::Flight`), like the ascent, the rendezvous and the undocking:

- **Start.** 102:46:00, Eagle at rest at the landing site with phase 07's masses, the computer in
  P00, the platform on the landing orientation with a small misalignment.
- **Platform.** The LM's IMU gains an inertial stable member: its orientation is kept in the
  basic reference frame and turned into the site's frame with `sky::Local` at each step, so the
  site turns under it as the Moon does; a constant gyro drift (Apollo 11's) and the computer's
  gyro torquing act on it. The CDUs and the PIPAs read against it. Every other phase keeps the
  stable member fixed to the simulation frame, as today.
- **AOT.** A new instrument: six detents (Luminary's pad-loaded azimuths and elevations), a 60°
  field, the reticle's cursor and spiral turned by the player, MARK X, MARK Y and MARK REJECT,
  the stars (catalogue and bright stars) in the sky at the site. The reticle geometry (Luminary's
  OANB, R59 and SURFSTAR) is shared by the simulation and the simplified LGC.
- **Computers.** Both fly P57 options 3 and 4, techniques 2 and 3:
  - the simplified LGC: a new `p57` module on Luminary's display flow (V04N06, V05N06, V06N34,
    V06N04, V01N70, V06N79 acquisition aid, V01N71, V54N71, V06N79, V06N05, V06N93, V06N89),
    with gravity from the PIPAs, star vectors from the catalogue and the Moon's turn from the
    scenario;
  - Luminary099: a surface setup (the REFSMMAT of the real basic-to-site turn, SURFFLAG, WM and
    RLS as pad-loaded), the LM's MARK X/Y/REJECT on channel 16 bits 3–5 with MARKRUPT, and gyro
    torquing (GYROCMD) for the LM; its own P57 runs.
- **Ground.** CAPCOM's calls and the timeline's events (T1, T2, T3, uplinks, EVA, rest, PADs) at
  Apollo 11's times; jumps between them, stopping before each alignment still to fly.
- **Around it.** Outcome (Ready for lift-off, Not aligned), score, debrief (each P57 against
  Apollo 11's), hints, mission select, AOT view and keys, docs and site.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui, crossterm (unchanged); no new crate

**Storage**: save files (`Recording` with `FlightPhase`, save word `surface`)

**Testing**: `cargo test`; full-flight test `crates/apollosim-sim/tests/surface.rs` per computer

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (rope → agc → sim → tui → bin)

**Performance Goals**: 50 Hz steps; the jumps skip the 21 hours (the LM is at rest: only the
platform, the clocks and the computer's state move), so a full flight takes under 30 s of
computation with Luminary099 in the tests

**Constraints**: determinism (acts and jumps recorded by tick), trigonometry through
`apollosim_agc::trig`, no AI mention, historical sources cited

**Scale/Scope**: about 2,500 lines across agc, sim, tui and bin, plus docs

## Constitution Check

- **I. Historical fidelity**: SRC-01/SRC-02 Luminary099 (`P51-P53.agc` P57, R59, S50;
  `AOTMARK.agc` surface marks, OANB, SURFSTAR; `INTERRUPT_LEAD_INS.agc` MARKRUPT; pad load
  AOTAZ/AOTEL, RLS); SRC-08 (P57 times and results, the IMU drift); new SRC-49, the ALSJ surface
  pages (calls, times, the alignments' stars and torquing angles). Placeholders (the initial
  misalignment, the drift's split over time) are named in research.md.
- **II. Layered architecture**: P57 in the computers; the platform, the AOT, the timeline and the
  outcome in the simulation; the panels receive readings.
- **III. Determinism**: jumps recorded as acts and replayed; the AOT's reticle moves are crew
  acts.
- **IV. Test-first**: the platform's turn and drift, the reticle geometry (round trip with R59),
  the LGC P57, the MARK wiring, the Luminary setup and the jumps come with tests first; the full
  flights are the acceptance.
- **V. Performance**: jumps skip time analytically.
- **VI. Accessibility**: the AOT shows its angles and the star nearest the reticle as text.
- **VII–X**: gates, conventions, portability, coverage.
- **XI. Documentation**: README, CHANGELOG, crate READMEs, `docs/sources.md` (SRC-49), roadmap,
  site, help.

Result: PASS (re-checked after design: PASS).

## Project Structure

### Documentation (this feature)

```text
specs/124-lunar-surface/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/keys.md
├── checklists/requirements.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/simplified/aot.rs         # NEW: detents, OANB, R59 aid, SURFSTAR
crates/apollosim-agc/src/simplified/p57.rs         # NEW: LGC P57 (options 3/4, techniques 2/3)
crates/apollosim-agc/src/simplified/{mod,pinball,nouns}.rs  # program list, PRO/ENTR, nouns
crates/apollosim-agc/src/io.rs                     # AOT marks (X, Y, reject) in the inputs
crates/apollosim-agc/src/emulator/{spacecraft,luminary}.rs  # LM MARKRUPT, LM gyro, surface setup
crates/apollosim-sim/src/imu.rs                    # the stable member (platform) and its drift
crates/apollosim-sim/src/aot.rs                    # NEW: the AOT (detent, reticle, field)
crates/apollosim-sim/src/surface.rs                # NEW: start, timeline, ground, alignments
crates/apollosim-sim/src/{simulation,scenario,touchdown,capcom,mission,debrief,hints}.rs
crates/apollosim-sim/tests/surface.rs              # NEW: full flight per computer
crates/apollosim-tui/src/widgets/aot.rs            # NEW: the AOT view
crates/apollosim-tui/src/widgets/{debrief,propulsion,mission_select}.rs
crates/apollosim/src/{app,keys}.rs                 # launch, AOT keys, jumps
README.md, CHANGELOG.md, docs/, site/index.html
```

**Structure Decision**: extend the LM flight with a phase, as APS-102, APS-103 and APS-123 did;
the cockpit, recording, replay, debrief, hints and jumps come along.

## Complexity Tracking

No violation.
