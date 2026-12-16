# Tasks: Apollo 11 powered descent scenario

**Input**: Design documents from `specs/072-apollo11-descent/`

**Tests**: test-first (constitution IV).

## Phase 1: Setup

- [X] T001 Register `pub mod scenario;` in crates/apollosim-sim/src/lib.rs

## Phase 2: Foundational

- [X] T002 Test then add `SimClock::at(Duration)` in crates/apollosim-sim/src/time.rs
- [X] T003 Test then add a boulder switch (`Terrain::boulders(bool)`) in crates/apollosim-sim/src/terrain.rs
- [X] T004 Test then add `Simulation::with_terrain` and `Simulation::starting_at` in crates/apollosim-sim/src/simulation.rs

## Phase 3: User Story 2 - Initial state (P1)

- [X] T005 [US2] Write tests: PDI conditions after 600 s of coast against SRC-08, masses against table B-1 less DOI (data-model.md `Options`, constants) in crates/apollosim-sim/src/scenario.rs
- [X] T006 [US2] Implement the constants, the initial state and masses in crates/apollosim-sim/src/scenario.rs

## Phase 4: User Story 1 - Fly it (P1)

- [X] T007 [US1] Write tests: `Flight::apollo11` starts at GET 102:23:05 in P63; with PRO answers only it lands within 1 km of the target (each option combination); the log holds ignition, P64, contact and CAPCOM calls in crates/apollosim-sim/src/scenario.rs
- [X] T008 [US1] Implement `Flight` (`step`, `key`, events, CAPCOM) in crates/apollosim-sim/src/scenario.rs
- [X] T009 [US1] Write app tests: launch builds the flight (GET in header, P63 on the DSKY), DSKY keys reach it, the instruments are drawn, Esc returns to the select screen in crates/apollosim/src/app.rs
- [X] T010 [US1] Implement the flight in the app: stepping, drawing (window, DSKY, FDAI, tapes + cross-pointer, propulsion, log), header in crates/apollosim/src/app.rs

## Phase 5: User Story 4 - Crew controls (P1)

- [X] T011 [US4] Write tests: crew keys change the controls the computer reads (mode control, ROD and RHC clicks once, switches, aborts), help and `--help` list them in crates/apollosim/src/keys.rs and crates/apollosim/src/app.rs
- [X] T012 [US4] Implement `Flight::crew_mut`, `rod`, `rhc` in crates/apollosim-sim/src/scenario.rs and the "Crew" bindings in crates/apollosim/src/keys.rs and crates/apollosim/src/app.rs

## Phase 6: User Story 3 - Options (P2)

- [X] T013 [US3] Write tests: options shown in the briefing; `a`, `b`, `f` change them; `--apollo11-alarms` default; V16N68 with alarms gives a 1202 in crates/apollosim-tui/src/widgets/mission_select.rs, crates/apollosim/src/app.rs and crates/apollosim-sim/src/scenario.rs
- [X] T014 [US3] Implement the options on the select screen and their application in crates/apollosim-tui/src/widgets/mission_select.rs, crates/apollosim/src/app.rs and crates/apollosim/src/main.rs

## Phase 7: Polish

- [X] T015 [P] Docs: CHANGELOG.md, README.md, crates READMEs, docs/sources.md (PDI gap), docs/roadmap.md notes (APS-72; APS-111 folded in)
- [X] T016 Gates: fmt, clippy, tests, layering, deny, coverage, screenshots, benchmark of a flying frame

## Dependencies

T001–T004 → US2 → US1 → US4 → US3 → Polish.
