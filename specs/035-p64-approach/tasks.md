# Tasks: P64 approach and Landing Point Designator redesignation

**Input**: specs/035-p64-approach/ (plan, spec, research, data-model, contracts/p64-api.md)

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Read the APS-34 landing, burnbaby and dap modules in crates/apollosim-agc/src/simplified/ and list the changes per file in the plan

## Phase 2: Foundational

- [X] T002 [P] Tests then implementation: movable site (data-model.md Landing.site) used by frame, guidance and displays in crates/apollosim-agc/src/simplified/landing.rs
- [X] T003 [P] Tests then implementation: DAP window (data-model.md Dap.window): target turned about the thrust axis toward the window in AUTO in crates/apollosim-agc/src/simplified/dap.rs

## Phase 3: User Story 1 - Read the LPD (P1)

- [X] T004 [US1] Tests then implementation: window vector EXBRAK/EXNORM (data-model.md Landing.window), TREDES, LOOKANGL, P64 entry with DELTTFAP in crates/apollosim-agc/src/simplified/landing.rs
- [X] T005 [US1] P64DISPS (V06N64 flashing until PRO, steady after), N64 values, DAP window wiring in crates/apollosim-agc/src/simplified/burnbaby.rs and crates/apollosim-agc/src/simplified/nouns.rs

## Phase 4: User Story 2 - Redesignate (P1)

- [X] T006 [US2] Tests then implementation: REDESIG geometry with DEPRCRIT in crates/apollosim-agc/src/simplified/landing.rs
- [X] T007 [US2] Tests then implementation: clicks (AUTO, REDFLAG, TREDES > 0) to increments, applied at the next pass (data-model.md Burn.redesignation, Burn.increments) in crates/apollosim-agc/src/simplified/burnbaby.rs

## Phase 5: User Story 3 - LR position 2 (P2)

- [X] T008 [US3] Tests then implementation: position-2 command at braking TTF > −68 s (data-model.md Burn.position2), reasonableness test after high gate in crates/apollosim-agc/src/simplified/burnbaby.rs and crates/apollosim-agc/src/simplified/mod.rs

## Phase 6: User Story 4 - P65 (P2)

- [X] T009 [US4] Tests then implementation: vertical phase (data-model.md Landing.phase) at approach TTF > −12 s, velocity nulling, PROG 65, V06N60 in crates/apollosim-agc/src/simplified/landing.rs and burnbaby.rs

## Phase 7: Closed loop and polish

- [X] T010 Closed-loop test pre-PDI to P65 with PRO at V99 and V06N64 and five azimuth clicks (SC-001 to SC-004), re-pin APS-34 bits (SC-005) in crates/apollosim-sim/src/simulation.rs
- [X] T011 Docs (crates/apollosim-agc/README.md, CHANGELOG.md, docs/roadmap.md) and gates

## Dependencies

T001 → T002, T003 → US1 → US2; US3 and US4 after T002; T010 after all; T011 last.

## Parallel opportunities

- T002 (landing.rs) and T003 (dap.rs) touch different files: [P]-able.
- US3 (mod.rs, burnbaby.rs radar) can run beside US2 once T005 lands.

## Implementation strategy

MVP is US1 (P64 entry, window, N64). US2 follows on it; US3 and US4 complete the approach; T010
closes the loop and re-pins the bits.
