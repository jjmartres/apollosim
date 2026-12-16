# Tasks: Lunar ascent and orbit insertion

**Input**: design documents in `specs/102-ascent/` (plan, research, data model, UI contract)

**Tests**: test-first (constitution IV): each implementation task is preceded by, or carries, its
failing test.

## Phase 1: Setup

- [X] T001 Add SRC-38 (ALSJ "Return to Orbit") and the ascent usage of SRC-08 to docs/sources.md

## Phase 2: Foundational (vehicle)

- [X] T002 [P] Ascent engine model with tests (thrust, flow, no throttle, inhibited until armed; data-model.md Aps) in crates/apollosim-sim/src/aps.rs
- [X] T003 Engines and staging in the LM model (data-model.md Staging), surface hold (data-model.md Surface hold), with tests, in crates/apollosim-sim/src/simulation.rs and crates/apollosim-sim/src/dps.rs
- [X] T004 [P] Ascent inertia fits once staged, with tests, in crates/apollosim-sim/src/attitude.rs

## Phase 3: User Story 1 — Eagle flies back to orbit (P1)

**Goal**: both computers fly P12 from the surface to insertion within the spec's tolerances.

**Independent test**: `cargo test -p apollosim-sim --test ascent`.

- [X] T005 [US1] Simplified P12 displays and ignition (V06N33, V06N76 loadable, BURNBABY sequence, ENGINE ON at TIG), unit tests, in crates/apollosim-agc/src/simplified/p12.rs and mod.rs, nouns.rs, burnbaby.rs
- [X] T006 [US1] Simplified ascent guidance (vertical rise, pitch-over, explicit guidance, cutoff), unit tests, in crates/apollosim-agc/src/simplified/p12.rs
- [X] T007 [US1] Scenario phase (data-model.md FlightPhase), ascent world (data-model.md AscentData), staging on ABORT STAGE, end and insertion (data-model.md Insertion, Outcome) in crates/apollosim-sim/src/scenario.rs, mission.rs, touchdown.rs
- [X] T008 [US1] Full flight test with the simplified computer in crates/apollosim-sim/tests/ascent.rs
- [X] T009 [US1] Luminary099 P12 spike and set-up (surface state, CSM, P12, still Moon, staging discretes) in crates/apollosim-agc/src/emulator/luminary.rs and spacecraft.rs
- [X] T010 [US1] Full flight test with Luminary099 in crates/apollosim-sim/tests/ascent.rs

## Phase 4: User Story 2 — the real ascent stage (P2)

- [X] T011 [US2] Tests: staging drops the descent stage, no lift-off without staging, fixed thrust, in crates/apollosim-sim/tests/ascent.rs
- [X] T012 [P] [US2] Propulsion panel shows the ascent engine and the header the ascent, in crates/apollosim-tui/src/widgets/propulsion.rs and crates/apollosim/src/app.rs

## Phase 5: User Story 3 — debrief, CAPCOM, saves (P3)

- [X] T013 [P] [US3] Evans' ascent calls (data-model.md Callout), tests, in crates/apollosim-sim/src/capcom.rs
- [X] T014 [P] [US3] Ascent profile and insertion debrief, tests, in crates/apollosim-sim/src/debrief.rs
- [X] T015 [US3] Debrief view for the ascent, mission select phase 07 flyable for Apollo 11 only, in crates/apollosim-tui/src/widgets/debrief.rs and mission_select.rs, crates/apollosim-sim/src/mission.rs
- [X] T016 [US3] Launch the chosen phase, save/resume `phase=ascent`, in crates/apollosim/src/app.rs and crates/apollosim-sim/src/scenario.rs

## Phase 6: Polish

- [X] T017 Docs: README, crate READMEs, CHANGELOG, roadmap APS-102 notes, site
- [X] T018 Gates: fmt, clippy, tests, layering, deny, coverage > 90%, package

## Dependencies

T002–T004 before US1; T005 → T006 → T007 → T008; T009 → T010; US2 and US3 after T007.
T013 and T014 in parallel; T012 alongside them.

## Implementation strategy

MVP: phases 2 and 3 with the simplified computer (T002–T008), then Luminary099 (T009–T010), then
US2 and US3.
