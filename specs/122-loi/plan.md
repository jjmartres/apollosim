# Implementation Plan: Lunar orbit insertion

**Branch**: `aps-122-loi` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/122-loi/spec.md`

## Summary

Phase 03 of Apollo 11 becomes flyable. It reuses the command module flight of phases 02 and 09
(`cruise::Cruise`) with a new `FlightPhase::LunarOrbit`:

- **Start.** The phase opens at 075:35:00, docked, on a state coasted back from table 7-II's
  LOI-1 ignition state, which is placed in a Moon-fixed frame on the simulation's ephemeris.
- **Ground.** Two lunar PADs keep Apollo 11's time of ignition and ΔV direction. The ground
  scales each one, by flying the finite burn the computers fly, to reach SRC-08 table 7-V's
  orbit. The radio is lost behind the Moon.
- **Computers.** Both computers navigate about the Moon:
  - the simplified CMC gets a primary body;
  - Comanche055 gets its lunar state vector, MOONFLAG and the B27/B5 scaling.
- **Around it.** The map is centred on the Moon, the debrief compares both burns and orbits, the
  hints come from the existing PAD/P30/P40 flow, and the mission select, docs and site are
  updated.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**: ratatui, crossterm (unchanged); no new crate

**Storage**: save files (`Recording` with `FlightPhase`), settings unchanged

**Testing**: `cargo test` (unit tests in the crates, full-flight integration test
`crates/apollosim-sim/tests/lunar_orbit.rs` per computer)

**Target Platform**: Linux, macOS, Windows terminals

**Project Type**: Cargo workspace (rope → agc → sim → tui → bin)

**Performance Goals**:
- 50 Hz steps as in phase 02.
- The ground's finite-burn targeting stays under 50 ms per PAD (a 6 min burn at 1 s is 360
  steps per secant iteration).

**Constraints**: determinism (acts recorded by tick), trigonometry through
`apollosim_agc::trig`, no AI mention, historical sources cited

**Scale/Scope**: about 1,200 lines across sim, agc, tui and bin, plus docs

## Constitution Check

- **I. Historical fidelity**:
  - SRC-08 1971 edition: tables 7-II and 7-V (LOI states, burns and orbits) and table B-1.
  - New SRC-47, the AFJ for Apollo 11 day 4: the LOI-1 and LOI-2 PADs, LOS and AOS, the bank A
    remark.
  - SRC-02 for the lunar state vector, MOONFLAG, CMOONFLG, RTX1/RTX2, CALCGRAV and the B27/B5
    scaling.
  - Placeholders are named in research.md: the Moon-fixed frame (pole and prime meridian) and the
    propellant left.
- **II. Layered architecture**: the Moon-fixed frame and lunar targeting live in the simulation.
  The navigation about the Moon lives in the computers. The panels receive readings.
- **III. Determinism**: pure functions of the state and the time; jumps and keys recorded.
- **IV. Test-first**: these tests come before the code:
  - the frame (round trip of table 7-II's state);
  - the start state;
  - the lunar PAD solver;
  - the CMC's lunar navigation and N42;
  - the Comanche lunar uplink.

  The full flights serve as acceptance tests.
- **V. Performance**: no new force per step. Lunar gravity is already the third-body term.
- **VI. Accessibility**: Catppuccin roles; LOS/AOS shown as text in the log.
- **VII–X**: the gates, conventions, portability and coverage as usual.
- **XI. Documentation**: these are updated in the PR:
  - README, CHANGELOG, the crate READMEs;
  - `docs/sources.md` (SRC-47, coverage and gaps);
  - the roadmap (APS-122 delivered);
  - the site (phase 03 flyable) and the help.

Result: PASS (re-checked after design: PASS).

## Project Structure

### Documentation (this feature)

```text
specs/122-loi/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/requirements.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
crates/apollosim-agc/src/simplified/cmc.rs       # primary body: Moon navigation, P30 axes, N42
crates/apollosim-agc/src/emulator/comanche.rs    # lunar uplink: MOONFLAG, CMOONFLG, B27/B5, RTX
crates/apollosim-sim/src/scenario.rs             # FlightPhase::LunarOrbit, save name "loi"
crates/apollosim-sim/src/mission.rs              # phase 03 flyable
crates/apollosim-sim/src/cruise/lunar.rs         # NEW: Moon-fixed frame, start state, LOI plans,
                                                 #      lunar PAD solver, orbit (apsides), LOS/AOS
crates/apollosim-sim/src/cruise/world.rs         # World::lunar_orbit
crates/apollosim-sim/src/cruise/flight.rs        # phase branch: ground, jumps, finish, outcome
crates/apollosim-sim/src/capcom.rs               # LOS/AOS, LOI PAD calls
crates/apollosim-sim/src/hints.rs                # LunarOrbit context (reuses the PAD flow)
crates/apollosim-sim/tests/lunar_orbit.rs        # NEW: full flight per computer
crates/apollosim-tui/src/widgets/cruise.rs       # Moon-centred map
crates/apollosim-tui/src/widgets/cruise_debrief  # (in the debrief view) orbits vs table 7-V
crates/apollosim/src/app.rs                      # launch, save name, map, debrief
README.md, CHANGELOG.md, docs/, site/index.html
```

**Structure Decision**: extend the existing command module flight (`cruise`) with a new phase,
as the entry did, rather than a new flight type. The panels, the recording, the replay, the
debrief and the hints come along.

## Complexity Tracking

No violation.
