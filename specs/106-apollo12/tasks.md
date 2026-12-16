# Tasks: Apollo 12 pinpoint landing

**Input**: Design documents from `specs/106-apollo12/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/ui.md

**Tests**: test-first (constitution IV). Each test task comes before its implementation.

## Phase 1: Setup

- [X] T001 Register the Apollo 12 Mission Report, the ALSJ Apollo 12 landing page and the LROC 2016 coordinates as new SRC entries in docs/sources.md (research.md R1)

## Phase 2: Foundational

- [X] T002 [P] Test then implement `Lgc::uplink_landing_site(downrange)`: it rotates LAND about Y by downrange/|LAND| on the burn's site, or on the site for the next burn, in crates/apollosim-agc/src/simplified/mod.rs and landing.rs
- [X] T003 [P] Test then implement `Luminary::uplink_landing_site(downrange)`: it rotates LAND in erasable, or keeps the shift for the GUIDINIT re-centring, in crates/apollosim-agc/src/emulator/luminary.rs and luminary_tests.rs
- [X] T004 Test then implement `Mission` (data-model.md Mission: name, date, lm, phases, descent, word, next) and `Descent` (data-model.md Descent: pdi, altitude, speed, flight_path, pdi_point, target, masses, landing, update, target_name, profile), with Apollo 11's data moved there unchanged, in crates/apollosim-sim/src/mission.rs
- [X] T005 Make scenario read the mission's Descent (data-model.md Options.mission, Options.site_update): pdi_state, masses, initial_state, LANDING and the start; the Apollo 11 constants stay as re-exports, and the Apollo 11 tests must stay bit-identical; in crates/apollosim-sim/src/scenario.rs

## Phase 3: User Story 1 - Fly Apollo 12 to Surveyor III (P1)

**Goal**: both computers land within 200 m of Surveyor III.

**Independent test**: `cargo test -p apollosim-sim --test apollo12`.

- [X] T006 [US1] Write a test of the Apollo 12 start (110:10:38) and of the state at PDI against table 5-III in crates/apollosim-sim/src/scenario.rs
- [X] T007 [US1] Write the full-flight tests in crates/apollosim-sim/tests/apollo12.rs: the simplified computer and Luminary099, PRO answers only (plus the P66 handling of the Luminary099 crew), each landing within 200 m of the target
- [X] T008 [US1] Implement the Apollo 12 data (research.md R4, R5) and the navigation error: the computers' landing site starts 4,200 ft uprange (research.md R3), in crates/apollosim-sim/src/mission.rs and scenario.rs
- [X] T009 [US1] Implement the time-driven uplink in `Flight::step`: it is applied once, after a halt, and only when `site_update` is on (data-model.md state transitions), in crates/apollosim-sim/src/scenario.rs
- [X] T010 [US1] Test then implement CAPCOM's per-mission script (research.md R6): the call sign in the words, and Apollo 12's call-outs, including the update announcement; in crates/apollosim-sim/src/capcom.rs, with the event and propulsion widgets adjusted for the new callouts in crates/apollosim-tui/src/widgets/

## Phase 4: User Story 2 - Without the update (P2)

- [X] T011 [US2] Test, in crates/apollosim-sim/tests/apollo12.rs, that with `site_update` off the simplified computer lands 1.0–1.6 km uprange

## Phase 5: User Story 3 - Choice, briefing, saves, debrief (P3)

- [X] T012 [P] [US3] Test then implement the options line round trip with `mission=` and `site_update=`; a v0.1.0 save loads as Apollo 11; in crates/apollosim-sim/src/scenario.rs
- [X] T013 [P] [US3] Test then implement the per-mission debrief profile (research.md R7) and the target name, in crates/apollosim-sim/src/debrief.rs
- [X] T014 [US3] Mission select widget: subtitle from the chosen mission, and the Apollo 12 phases; snapshots, in crates/apollosim-tui/src/widgets/mission_select.rs
- [X] T015 [US3] Debrief widget: the mission name and the target's label, in crates/apollosim-tui/src/widgets/debrief.rs
- [X] T016 [US3] App: `m` cycles the mission, `u` toggles the update (Apollo 12 only), the options listing, the status line and the debrief title; app tests, in crates/apollosim/src/app.rs and keys.rs (contracts/ui.md)

## Phase 6: Polish

- [X] T017 [P] Docs: README (keys, Apollo 12), crate READMEs, CHANGELOG, roadmap APS-106 notes, sources usage row
- [X] T018 [P] Site: mission choice in the page (site/)
- [X] T019 Gates: fmt, clippy, tests, layering, deny, coverage > 90%, package

## Dependencies

- T002, T003 and T004 come before T005, which comes before US1.
- US2 depends on US1's T008–T009.
- US3's T012–T013 can run after T005, in parallel with US1.
- The Polish phase comes last.

## Implementation strategy

MVP = Phase 1–3 (fly Apollo 12 with both computers). US2 and US3 then make it usable and
documented.
