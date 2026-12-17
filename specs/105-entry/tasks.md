# Tasks: Entry and splashdown

**Input**: design documents in `specs/105-entry/` (plan, spec, research, data-model,
contracts, quickstart). Test-first: each task writes its tests before its code.

## Phase 1: Setup

- [X] T001 Add SRC-43 (AFJ Apollo 11 day 9 approach and entry pages), SRC-44 (TN D-7437), SRC-45 (TN D-6725) and SRC-46 (TN D-5399) to docs/sources.md, and APS-105's line in its story table
- [X] T002 [P] US Standard Atmosphere 1976 (data-model.md Atmosphere; research R3) with tests (sea level, 11 km, 50 km, 86 km against the standard's table; the exponential above; monotonic density) in crates/apollosim-sim/src/atmosphere.rs

## Phase 2: Foundational

- [X] T003 [P] Trim aerodynamics (data-model.md Trim aero; research R4) with tests (table rows, interpolation, held ends, L/D 0.30 hypersonic) in crates/apollosim-sim/src/entry/aero.rs and crates/apollosim-sim/src/entry/mod.rs
- [X] T004 [P] Earth landing system (data-model.md Chutes; research R8) with tests (deployment at 24,000 ft and 11,000 ft, reefing, 32 ft/s terminal speed at sea level with 10,873 lb) in crates/apollosim-sim/src/entry/els.rs
- [X] T005 Stages `Csm` and `Cm` (data-model.md Stage) in crates/apollosim-sim/src/csm.rs: CM mass and inertia (research R2), CM jets mapped from channel bits (research R5), aerodynamic force with bank and restoring moment (research R4), the chutes' drag, the Earth's rotation in the relative wind; tests: jets turn the CM about the right axes, lift up/down by bank, trim restored, a ballistic descent's deceleration
- [X] T006 Entry world (data-model.md Entry state; research R2, R6, R7, R12) in crates/apollosim-sim/src/cruise/world.rs: the start state at 194:40:00 coasted back from table 7-VII, separation, sensed g and peak, blackout window, EMS, splashdown; tests: the coasted state reaches EI at 195:03:06 within a second, a lift-up open-loop entry peaks below 10 g, splashdown detected
- [X] T007 `FlightPhase::Entry` in crates/apollosim-sim/src/scenario.rs and phase 09 flyable for Apollo 11 only (difficulty, minutes 39, briefing) in crates/apollosim-sim/src/mission.rs, with the mission tests updated

## Phase 3: User Story 1 — Apollo 11's entry on the simplified CMC (P1)

**Independent test**: the scripted crew flies the simplified CMC to splashdown within 5 n.mi.

- [X] T008 [US1] Entry guidance port (data-model.md Entry guidance; research R9) with unit tests (targeting range and cross-range, initial roll lift up then constant drag, HUNTEST accepts within 25 n.mi., up-control, final phase on the reference table, VQUIT ends steering, lateral roll reversal) in crates/apollosim-agc/src/simplified/entry.rs
- [X] T009 [US1] P61–P67 flow and displays in the simplified CMC (V06N61, V06N60, V06N63, V50N25 00041, V06N22, V06N64, V16N69, V06N66, flashing V16N67; entry DAP jets on the channel-5/6 codes) with tests in crates/apollosim-agc/src/simplified/cmc.rs
- [X] T010 [US1] The Entry phase in the cruise flight (research R1, R6, R11, R13; data-model.md Entry result, Outcome): start, separation watcher on PRO at 00041, events and CAPCOM calls (SRC-43), jumps, the result and the score, in crates/apollosim-sim/src/cruise/flight.rs with tests
- [X] T011 [US1] Full entry test with the simplified CMC (SC-001 to SC-005) in crates/apollosim-sim/tests/entry.rs

## Phase 4: User Story 2 — Comanche055 (P2)

**Independent test**: the same scripted crew on Comanche055.

- [X] T012 [US2] Comanche entry set-up (data-model.md Pad load; research R10: LADPAD, LODPAD, ALFAPAD, EMSALT, LAT(SPL), LNG(SPL), entry REFSMMAT) in crates/apollosim-agc/src/emulator/comanche.rs and `comanche_setup` in crates/apollosim-sim/src/cruise/flight.rs, with tests reading the erasables back
- [X] T013 [US2] (covered by `comanche055_flies_the_entry` and `the_cm_jets_turn_it_about_their_axes`) Wiring check: Comanche's entry DAP jet bits drive the CM jets (research R5) with a test in crates/apollosim-agc/src/emulator/spacecraft_tests.rs
- [X] T014 [US2] Full entry test on Comanche055 (SC-001 to SC-004) in crates/apollosim-sim/tests/entry.rs

## Phase 5: User Story 3 — Watch the entry (P2)

**Independent test**: the panel shows the state's values at the key moments.

- [X] T015 [P] [US3] `EntryPanel` widget (contracts/keys-and-views.md; research R12, R14) with tests in crates/apollosim-tui/src/widgets/entry_panel.rs
- [X] T016 [P] [US3] `EntryMap` widget (ground track, target, Apollo 11's point) with tests in crates/apollosim-tui/src/widgets/entry_map.rs
- [X] T017 [US3] App: launch phase 09, the entry panel and map in place of the cruise's, jumps, help sections (Crew shown in phase 09) in crates/apollosim/src/app.rs, with tests

## Phase 6: User Story 4 — Steer by hand, debrief (P3)

**Independent test**: lift down by hand lands short with a higher peak; debrief lines.

- [X] T018 [US4] Manual roll at ATT HOLD with the RHC roll keys (contracts/keys-and-views.md; data-model.md Act) recorded and replayed, in crates/apollosim-sim/src/cruise/flight.rs and crates/apollosim-sim/src/cruise/world.rs, with tests
- [X] T019 [US4] Entry debrief lines (splash time and place, misses, peak g beside 6.56 g, drogue time) in crates/apollosim-tui/src/widgets/debrief.rs and crates/apollosim/src/app.rs, with tests

## Phase 7: Polish

- [X] T020 Docs: CHANGELOG, README, crate READMEs, docs/roadmap.md (APS-105 delivered), site/index.html (phase 09, keys), ADR 0003 note
- [X] T021 Gates: fmt, clippy, tests, layering, deny, coverage > 90 %, package

## Dependencies

- T002–T004 → T005 → T006 → T007 → US1 (T008 → T009 → T010 → T011).
- US2 needs T010; US3 needs T010; US4 needs T010 and T017.
- Parallel: T002, T003, T004; T015 and T016.

## Implementation strategy

MVP = phases 1–3 (the simplified CMC's entry to splashdown), then Comanche, the panel, the manual
roll and the debrief, then the polish.
