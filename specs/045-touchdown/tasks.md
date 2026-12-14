# Tasks: Touchdown detection and landing assessment

**Input**: Design documents from `specs/045-touchdown/`

**Tests**: test-first (constitution IV): each story's tests precede its code.

## Phase 1: Setup

- [X] T001 Add SRC-28 (TN D-6850) to `docs/sources.md` and the APS-40 row of its epic matrix

## Phase 2: Foundational

- [X] T002 Test then add the boulder population (`Terrain::boulder`, `Terrain::ground`; none
  reaching the clear disc, heights 0.2–1.5 m, deterministic) in `crates/apollosim-sim/src/terrain.rs`
- [X] T003 Test then add the gear geometry (`Leg`, `footpad`, `probe_tip`; data-model.md `Leg`) in
  `crates/apollosim-sim/src/touchdown.rs`, declared in `crates/apollosim-sim/src/lib.rs`

## Phase 3: User Story 1 - LUNAR CONTACT and a nominal landing (P1)

**Independent test**: a state just above level ground descending gently lights the light, then
rests nominal.

- [X] T004 [US1] Tests: probe contact latches the light, the forward leg has no probe, touchdown at
  the first footpad, rest, Apollo 11's 1.7/2.1 ft/s is nominal, in
  `crates/apollosim-sim/src/touchdown.rs`
- [X] T005 [US1] Implement `Touchdown::update`, `assess` and data-model.md `Assessment` /
  `Touchdown` fields in `crates/apollosim-sim/src/touchdown.rs`
- [X] T006 [US1] Hold the state from touchdown, keep the crew (`crew`, `crew_mut`) and
  `touchdown()` in `crates/apollosim-sim/src/simulation.rs`
- [X] T007 [US1] Closed loop: the APS-36 run ends at touchdown (P68 pin re-pinned); a levelling
  P66 landing from pre-PDI ends nominal with LUNAR CONTACT first (SC-001), in
  `crates/apollosim-sim/src/simulation.rs`

## Phase 4: User Story 2 - Why a landing was not safe (P1)

- [X] T008 [US2] Tests then rules for crash (14 ft/s), hard landing (8 and 3 ft/s, tilt, rates,
  24 in boulder), tip-over (15° slope, 12° tilt, sliding), data-model.md `Outcome`, in
  `crates/apollosim-sim/src/touchdown.rs`

## Phase 5: User Story 3 - Abort and fuel exhausted (P2)

- [X] T009 [US3] Tests then ABORT/ABORT STAGE and empty descent tanks before touchdown, the outcome
  never changing afterwards, in `crates/apollosim-sim/src/touchdown.rs` and
  `crates/apollosim-sim/src/simulation.rs`

## Phase 6: Polish

- [X] T010 Sim README, CHANGELOG, roadmap note; gates (fmt, clippy, tests, CI=true, layering,
  deny, coverage, screenshots AE 0)

## Dependencies

T001 → T002, T003 → US1 (T004–T007) → US2 (T008), US3 (T009) → T010. T002 and T003 touch
different files and may run in parallel.

## Implementation strategy

MVP: US1 (the vehicle stops at the surface with the light and an outcome); US2 and US3 complete
the outcomes.
