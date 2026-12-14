# Tasks: P66 rate-of-descent and P68 landing confirmation

**Input**: specs/036-p66-rod/ (plan, spec, research, data-model, contracts/p66-api.md)

**Tests**: test-first.

## Phase 1: Setup

- [X] T001 Read R13, RODCOMP, the RHC law and LANDJUNK in the APS-35 code paths of crates/apollosim-agc/src/simplified/burnbaby.rs and dap.rs

## Phase 2: Foundational

- [X] T002 [P] Tests then implementation: crew hand-controller deflection (data-model.md Crew.rhc) in crates/apollosim-agc/src/io.rs
- [X] T003 [P] Tests then implementation: the velocity now, from the last cycle, the pulses since and gravity, in crates/apollosim-agc/src/simplified/navigation.rs

## Phase 3: User Story 1 - P66 with the ROD switch (P1)

- [X] T004 [US1] Tests then implementation: the ROD law (A, lag compensation, force limits) and Phase::Rod (data-model.md Landing.phase) in crates/apollosim-agc/src/simplified/landing.rs
- [X] T005 [US1] Tests then implementation: R13 (data-model.md Burn.rod_clicks, Burn.vdgvert), the ROD pass every second (Burn.rod_next, Burn.rod_pulses), PROG 66 and V06N60, in crates/apollosim-agc/src/simplified/burnbaby.rs and pinball.rs

## Phase 4: User Story 2 - Hand controller (P1)

- [X] T006 [US2] Tests then implementation: the RHC rate command in ATT HOLD in crates/apollosim-agc/src/simplified/dap.rs

## Phase 5: User Story 3 - P68 (P2)

- [X] T007 [US3] Tests then implementation: Format::Degrees in crates/apollosim-agc/src/reference.rs, N43 in nouns.rs, P68 by V37E68E (LANDJUNK) in burnbaby.rs and pinball.rs

## Phase 6: Closed loop and polish

- [X] T008 Closed-loop test from pre-PDI to P66, the surface and P68 (SC-001 to SC-005) in crates/apollosim-sim/src/simulation.rs
- [X] T009 Docs (crates/apollosim-agc/README.md, CHANGELOG.md, docs/roadmap.md) and gates

## Dependencies

T001 → T002, T003 → US1 → US2 → US3 → T008 → T009.

## Parallel opportunities

T002 and T003 touch different files.

## Implementation strategy

The MVP is US1 (P66). US2 gives the attitude control, and US3 closes the landing.
