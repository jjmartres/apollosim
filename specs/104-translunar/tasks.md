# Tasks: Translunar injection and midcourse corrections

Test-first: in each task, the unit tests are written before the code they check.

## Phase 1: Setup

- [ ] T001 Add SRC-41 (AFJ Apollo 11 Day 1–2 pages) to docs/sources.md

## Phase 2: Foundational

- [X] T002 [P] Earth constants, GMST and geographic/flight-path states, with tests, in
  crates/apollosim-sim/src/earth.rs
- [X] T003 [P] Moon and Sun ephemerides (Meeus 47/25), with tests against examples 47.a and
  25.a, in crates/apollosim-sim/src/ephemeris.rs
- [X] T004 Add the TVC drive to Commands in crates/apollosim-agc/src/io.rs, and the CM lamp
  set in crates/apollosim-agc/src/dsky.rs

## Phase 3: US1 — TLI watched (P1)

- [X] T005 [US1] CSM and S-IVB models (SPS, gimbal, SM RCS, inertia, IU pitch programme), with
  tests, in crates/apollosim-sim/src/csm.rs
- [X] T006 [US1] The cruise world (gravity, start state, TLI, docking switch), with a test of
  the TLI cutoff against table 7-II, in crates/apollosim-sim/src/cruise.rs
- [X] T007 [US1] Simplified CMC P00 and N62, with tests, in
  crates/apollosim-agc/src/simplified/cmc.rs

## Phase 4: US2 — P30/P40 corrections (P1)

- [X] T008 [US2] Ground PADs (secant solve on the pericynthion), events, jumps, uplinks,
  outcome and burn records, with tests, in crates/apollosim-sim/src/cruise.rs
- [X] T009 [US2] Simplified CMC P30, P40 and P47 (nouns 33, 40, 42, 81, 83, 85; cross-product
  steering, TVC, cutoff), with tests, in crates/apollosim-agc/src/simplified/cmc.rs
- [X] T010 [US2] Cruise flight: recordings (`phase=translunar`, jump acts), replay, resume and
  CAPCOM calls (SRC-41), in crates/apollosim-sim/src/cruise.rs and capcom.rs
- [X] T011 [US2] Full flight with the simplified CMC in crates/apollosim-sim/tests/translunar.rs

## Phase 5: US3 — Cockpit and debrief (P2)

- [X] T012 [US3] Mission select: phase 02 flyable for Apollo 11, in
  crates/apollosim-sim/src/mission.rs and crates/apollosim-tui/src/widgets/mission_select.rs
- [X] T013 [US3] Cruise panels (window with the Earth and the Moon, SPS and EMS panel), with
  snapshot tests, in crates/apollosim-tui/src/widgets/cruise_view.rs
- [X] T014 [US3] Cruise debrief (distances, burns against Apollo 11's, pericynthion, score) in
  crates/apollosim-tui/src/widgets/debrief.rs
- [X] T015 [US3] App wiring: Cruise alongside Flight, the `j` key, warp ×100, save and resume,
  and the debrief, in crates/apollosim/src/app.rs and keys.rs

## Phase 6: US4 — Comanche055 (P2)

- [X] T016 [US4] CSM wiring variant (SPS, TVC, SM RCS jets), with tests, in
  crates/apollosim-agc/src/emulator/spacecraft.rs
- [X] T017 [US4] Comanche055 set-up (boot, DAP data, masses, REFSMMAT, state vector, clock,
  uplink), with tests, in crates/apollosim-agc/src/emulator/comanche.rs
- [X] T018 [US4] Full flight with Comanche055 in crates/apollosim-sim/tests/translunar.rs

## Phase 7: Polish

- [ ] T019 Docs: README, CHANGELOG, crate READMEs, roadmap (P15 deviation), site, help, and
  ADR 0003 status
- [ ] T020 Gates: fmt, clippy, test, layering, deny, coverage (>90 %), package

## Dependencies

T002–T004 → US1 → US2 → (US3 ∥ US4) → Polish. MVP: US1 + US2 with the simplified CMC.
