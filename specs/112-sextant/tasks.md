# Tasks: CM navigation — sextant, telescope and P52

**Input**: design documents in `specs/112-sextant/` (plan, spec, research, data-model,
contracts, quickstart). Test-first: each task writes its tests before its code.

## Phase 1: Setup

- [ ] T001 Add SRC-42 (Yale Bright Star Catalogue) and the 04nav-housekeep page to SRC-41 in docs/sources.md
- [ ] T002 [P] Generator `scripts/bright-stars.py` (BSC5 to V 3.5, precessed to 1969.54) and its output table in crates/apollosim-sim/src/stars.rs, with tests (count, Vega's direction near catalogue star 36, unit norms)

## Phase 2: Foundational

- [ ] T003 Optics model (data-model.md Optics.shaft, Optics.trunnion, Optics.mode, Optics.rate, Optics.hand, Optics.command; research R1, R6) with tests for the line of sight, the limits, zeroing and the servo, in crates/apollosim-sim/src/optics.rs
- [ ] T004 I/O: Sensors.optics and Commands.optics / Commands.gyro (data-model.md) in crates/apollosim-agc/src/io.rs
- [ ] T005 Platform drift and gyro torquing (data-model.md Platform.drift; research R4) with tests, in crates/apollosim-sim/src/cruise/world.rs; the optics stepped in the world

## Phase 3: User Story 1 — Look through the optics (P1)

**Independent test**: drive the optics onto a star; the view centres it.

- [ ] T006 [US1] Optics acts (data-model.md Act) recorded and replayed; the P52 event at 24:02:00 with its attitude and CAPCOM calls (research R7) in crates/apollosim-sim/src/cruise/flight.rs, with tests
- [ ] T007 [P] [US1] `OpticsView` widget (telescope/sextant, reticle, stars, bodies, glare, angles; contracts/keys-and-views.md) with tests in crates/apollosim-tui/src/widgets/optics_view.rs
- [ ] T008 [US1] Keys `e y H L G T F M R` (contracts/keys-and-views.md) and the view toggle in crates/apollosim/src/keys.rs and crates/apollosim/src/app.rs, with tests

## Phase 4: User Story 2 — P52 on the simplified CMC (P1)

**Independent test**: scripted P52 at 24:02; residual < 0.02°.

- [ ] T009 [US2] Simplified P52 option 3 (research R5; data-model.md Mark) with unit tests: the DSKY flow, invalid code, MARK REJECT, N05, N93, torquing, in crates/apollosim-agc/src/simplified/p52.rs and cmc.rs
- [ ] T010 [US2] Alignment result recorded in the cruise (data-model.md Alignment) in crates/apollosim-sim/src/cruise/flight.rs; jumps refused while a mark is awaited
- [ ] T011 [US2] Full flight with P52 then MCC-2 (simplified) in crates/apollosim-sim/tests/translunar.rs

## Phase 5: User Story 3 — P52 on Comanche055 (P2)

**Independent test**: the same flight with Comanche055.

- [ ] T012 [US3] Optics and gyro wiring (research R2) with tests in crates/apollosim-agc/src/emulator/spacecraft.rs and spacecraft_tests.rs
- [ ] T013 [US3] Set-up zeroes the optics (research R2) in crates/apollosim-agc/src/emulator/comanche.rs, with a test (no alarm 120)
- [ ] T014 [US3] Full flight with P52 on Comanche055 in crates/apollosim-sim/tests/translunar.rs

## Phase 6: User Story 4 — Debrief and replay (P3)

- [ ] T015 [P] [US4] P52 line in the cruise debrief and the score reward in crates/apollosim-tui/src/widgets/debrief.rs and crates/apollosim-sim/src/cruise/flight.rs, with tests
- [ ] T016 [US4] Replay test of a flight with optics acts and marks in crates/apollosim-sim/src/cruise/flight_tests.rs

## Phase 7: Polish

- [ ] T017 Docs: README, CHANGELOG, crate READMEs, roadmap, site, help, research notes
- [ ] T018 Gates: fmt, clippy, test, layering, deny, coverage (>90 %), package

## Dependencies

Setup → Foundational → US1 → US2 → US3 → US4 → Polish. T002 and T007 can run beside their
neighbours. MVP: US1 + US2 (simplified CMC).
