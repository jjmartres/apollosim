# Tasks: LGC digital autopilot

**Input**: `specs/110-lgc-dap/` · **Tests**: test-first.

## Phase 1: Setup

- [X] T001 Create `crates/apollosim-agc/src/simplified/dap.rs`, declared in `crates/apollosim-agc/src/simplified/mod.rs`

## Phase 2: Foundational

- [X] T002 Write failing tests then correct the pitch-trim sign in `crates/apollosim-sim/src/dps.rs` (FR-009, research R6)
- [X] T003 Write failing tests then add the mass and last Δv to `crates/apollosim-agc/src/simplified/navigation.rs` (data-model.md `Navigation.mass`, `Navigation.delta_v`; research R7)
- [X] T004 Write failing tests then implement the fits, ACCDOT, jet groups and U/V split in `crates/apollosim-agc/src/simplified/dap.rs` (research R1, R2)

## Phase 3: User Story 1 - Attitude hold (P1)

- [X] T005 [US1] Write failing tests in `crates/apollosim-agc/src/simplified/dap.rs`: OFF commands nothing, unknown mass fires nothing, roll error fires only P, pitch only U/V, on-times in steps (data-model.md `Dap.burns`, `Dap.deadband`)
- [X] T006 [US1] Implement the estimator, the control law and `Dap::step` in `crates/apollosim-agc/src/simplified/dap.rs` (data-model.md `Dap.target`, `Dap.estimates`); wire `Lgc.dap` in `mod.rs`
- [X] T007 [US1] Closed-loop hold test in `crates/apollosim-sim/src/simulation.rs` (SC-001, SC-004)

## Phase 4: User Story 2 - Maneuver (P1)

- [X] T008 [US2] Write failing tests then implement `point`, `hold`, the target turning at the rate (data-model.md `Dap.goal`, `Dap.rate`) in `crates/apollosim-agc/src/simplified/dap.rs`
- [X] T009 [US2] Closed-loop 30° maneuver test in `crates/apollosim-sim/src/simulation.rs` (SC-002)

## Phase 5: User Story 3 - Trim (P2)

- [X] T010 [US3] Write failing tests then implement TIMEGMBL drives (data-model.md `Dap.trims`) in `crates/apollosim-agc/src/simplified/dap.rs`
- [X] T011 [US3] Closed-loop 60 s burn test with the stand-in off in `crates/apollosim-sim/src/simulation.rs` (SC-003); pinned bits

## Phase 6: Polish

- [X] T012 Docs: agc and sim READMEs, module docs, `CHANGELOG.md`
- [X] T013 Gates: fmt, clippy, tests (also `CI=true`), layering, deny, coverage > 90%, screenshots

## Dependencies

Setup → Foundational → US1 → US2 → US3 → Polish (shared files: sequential).
