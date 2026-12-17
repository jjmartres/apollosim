# Tasks: Rendezvous with Columbia

**Input**: design documents in `specs/103-rendezvous/` (plan.md, research.md, data-model.md,
contracts/ui.md, quickstart.md). Test-first: each test task comes before the code it checks.

## Phase 1: Setup

- [X] T001 Add SRC-39 (AFJ "Apollo 11 Day 6: Rendezvous and Docking") and extend SRC-08's usage in docs/sources.md

## Phase 2: Foundational (blocking)

- [X] T002 [P] Tests then types: `RendezvousRadar` sensors, `RadarDrive` commands, `Translation` on `Crew::thc` (data-model.md io::*) in crates/apollosim-agc/src/io.rs
- [X] T003 [P] Tests then conics: universal-variable Kepler propagation, Lambert (short way), apsides, elevation angle in crates/apollosim-agc/src/simplified/conic.rs
- [X] T004 Tests then the rendezvous radar model: slew from the drive, lock-on cone 2°, 400 n.mi., Moon occultation, mode-1 limits, range/range rate, high scale (research R4, data-model.md RendezvousRadar) in crates/apollosim-sim/src/rr.rs
- [X] T005 Tests then Columbia and the RR in the simulation: `Simulation::with_target`, the target integrated each step, the radar advanced and measured into the sensors; translation jets for the THC in the simulation's crew pass-through, in crates/apollosim-sim/src/simulation.rs and crates/apollosim-sim/src/rendezvous.rs

## Phase 3: User Story 1 — Eagle catches Columbia (P1)

**Goal**: both computers fly the sequence to station-keeping with the scripted crew.
**Independent test**: `cargo test -p apollosim-sim --test rendezvous`.

- [X] T006 [US1] Tests then the simplified DAP's translation jets (4 for ±X, 2 for ±Y/±Z) with attitude hold kept, in crates/apollosim-agc/src/simplified/dap.rs
- [X] T007 [US1] Tests then simplified P20: R61 pointing (+Z on the LOS, V50N18 when > 15°), designation and tracking, V50N72, V16N54, marks counted, in crates/apollosim-agc/src/simplified/rendezvous.rs
- [X] T008 [US1] Tests then simplified P32 (CSI iteration, research R6) with N11, N55, N37, N75, N81, N82, N45 in crates/apollosim-agc/src/simplified/rendezvous.rs and nouns.rs
- [X] T009 [US1] Tests then simplified P33 (CDH) and P34 (TPI time on E, Lambert to 130°, N58, N59) and P35 (TIG + 15 min) in crates/apollosim-agc/src/simplified/rendezvous.rs
- [X] T010 [US1] Tests then simplified P41: V50N18, V16N85 body VG, TIG−35 blank, flashing at TIG, PRO ends; programs 20/32–35/41 in pinball's list, in crates/apollosim-agc/src/simplified/{rendezvous,pinball,mod}.rs
- [X] T011 [US1] Tests then the emulator's RR wiring: CDUT/CDUS counting to the antenna angles (zero on channel 12 bit 1), error counters (CDUTCMD/CDUSCMD with channel 14 bits 11/12 and channel 12 bit 2) as rate commands, channel 12 bit 14 as track, channel 33 bits 2/3/4, RR reads on channel 13 (codes 11/12) answered through RNRAD and RADARUPT, in crates/apollosim-agc/src/emulator/spacecraft.rs
- [X] T012 [US1] Tests then the emulator's THC on channel 31 bits 7–12 in crates/apollosim-agc/src/emulator/spacecraft.rs
- [X] T013 [US1] Luminary099 rendezvous set-up (`Luminary::apollo11_rendezvous(&Orbit)`: both state vectors, APSFLAG, mass, clock, ATIGINC, SURFFLAG clear) in crates/apollosim-agc/src/emulator/luminary.rs
- [X] T014 [US1] Mission data `Rendezvous` (start, orbits, lead, masses, PAD, Apollo 11's burns) and phase 08 flyable for Apollo 11 (`RENDEZVOUS` index) in crates/apollosim-sim/src/mission.rs
- [X] T015 [US1] Scenario: `FlightPhase::Rendezvous`, `seeded_rendezvous` for both computers, burns record, end at station-keeping / 128:15:00 / RCS dry / crash (`Outcome::StationKeeping`, `MissedRendezvous`), save `phase=rendezvous` and `thc=`, in crates/apollosim-sim/src/{scenario,touchdown,rendezvous}.rs
- [X] T016 [US1] Full-flight tests with the scripted crew (research R8) for both computers, burns within tolerances, in crates/apollosim-sim/tests/rendezvous.rs

## Phase 4: User Story 2 — Radar and hand controllers in the cockpit (P2)

- [X] T017 [P] [US2] Warp ×50 and ×100 (tests first) in crates/apollosim-sim/src/time.rs and crates/apollosim/src/app.rs
- [X] T018 [US2] THC keys (Shift-U/O/J/L/I/K, 0.5 s per press, repeat extends) in crates/apollosim/src/keys.rs and app.rs, with help/footer entries
- [X] T019 [US2] Tapes on the RR (range, range rate, no-data label) in the rendezvous, in crates/apollosim-tui/src/widgets/ and crates/apollosim/src/app.rs
- [X] T020 [US2] Columbia in the out-the-window view (dot, then a small shape sized from 11 m) in crates/apollosim-tui/src/widgets/ (window) and app.rs
- [X] T021 [US2] Header "rendezvous", launching phase 08 from mission select, in crates/apollosim/src/app.rs

## Phase 5: User Story 3 — Debriefed against Apollo 11 (P3)

- [X] T022 [P] [US3] CAPCOM and Columbia calls (research R11) in crates/apollosim-sim/src/capcom.rs and TUI tones
- [X] T023 [US3] Debrief: rendezvous profile (range, range rate, RCS) with Apollo 11's call-outs, burns table, score (research R12) in crates/apollosim-sim/src/debrief.rs and crates/apollosim-tui/src/widgets/debrief.rs
- [X] T024 [US3] Save/resume round trip of a rendezvous in crates/apollosim-sim/src/scenario.rs tests

## Phase 6: Polish

- [X] T025 Documentation: CHANGELOG, README, crate READMEs, roadmap notes for APS-103, site/index.html controls
- [ ] T026 Gates: fmt, clippy, tests, layering, deny, coverage > 90 %, package

## Dependencies

T002–T005 block everything. US1: T006–T010 (simplified) and T011–T013 (emulator) in parallel
tracks, then T014–T016. US2 and US3 after T015.
