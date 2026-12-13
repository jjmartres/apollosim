# Tasks: Descent propulsion system model

**Input**: design documents in `specs/042-dps-model/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/dps-api.md

**Tests**: test-first (constitution IV).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Add SRC-25 (Grumman LM News Reference, GN&C quick reference data, MIT Digital Apollo copy) to `docs/sources.md` and to the APS-40 row of the epic matrix

## Phase 2: Foundational

- [X] T002 Write a failing test then add `Model::advance(&mut self, dt, &State, &Commands)` (empty default) in `crates/apollosim-sim/src/dynamics.rs`, and call it from `Simulation::step` before `rk4` with the last commands in `crates/apollosim-sim/src/simulation.rs` (research R7); the APS-41 golden bits must not change
- [X] T003 Create `crates/apollosim-sim/src/dps.rs` with the sourced constants (data-model.md Constants, each with its source in a doc comment) and declare `pub mod dps` in `crates/apollosim-sim/src/lib.rs`

## Phase 3: User Story 1 - Throttle like the real DPS (P1)

**Independent test**: command on at various levels, read the thrust over time.

- [X] T004 [US1] Write failing tests in `crates/apollosim-sim/src/dps.rs`: request mapping (5% → 10%, 40%, 80% → FTP), 0.2 s delay then rate-limited rise (SC-003), OFF stops, no command keeps the state, ON and request in the same step
- [X] T005 [US1] Implement `Dps` on/off latch, delay queue, request mapping and throttle travel in `advance` (data-model.md `Dps.on`, `Dps.requests`, `Dps.target`, `Dps.thrust`; research R1, R3) in `crates/apollosim-sim/src/dps.rs`

## Phase 4: User Story 2 - Propellant like Apollo 11 (P1)

**Independent test**: a full burn at the FTP.

- [X] T006 [US2] Write failing tests in `crates/apollosim-sim/src/dps.rs`: FTP thrust 43.2 kN and flow 14.6 kg/s (SC-001); fuel/oxidizer fall at the mixture ratio; full gauges read 95; low-level light at ~529 s and latched; fuel out at ~561 s, thrust zero, oxidizer left (SC-002)
- [X] T007 [US2] Implement `derivative` (thrust acceleration in the inertial frame, descent flow, starvation), `propellant()` with tanks and `gauges()`, the low-level latch in `advance` and `Dps::loaded()` (data-model.md Quantities, `Dps.low_level`; research R2, R4) in `crates/apollosim-sim/src/dps.rs`

## Phase 5: User Story 3 - Trim through the centre of gravity (P2)

**Independent test**: offset the c.g. and watch the gimbal.

- [X] T008 [US3] Write failing tests in `crates/apollosim-sim/src/dps.rs`: a trim drive moves 2° in 10 s and stops at 6° (SC-004); auto trim off and no drive → no motion; auto trim on → thrust line within 0.01° of the c.g. and torque near zero (SC-005); thrust vector tilts with the gimbal
- [X] T009 [US3] Implement `Gimbal` (tangents, data-model.md `Dps.gimbal`), drives at GIMBAL_RATE via rate·(1+s²), the stand-in trim (`Dps.auto_trim`), `MassLayout` placeholders (`Dps.layout`), `centre_of_gravity`, `thrust_vector`, `torque` (research R5, R6) in `crates/apollosim-sim/src/dps.rs`

## Phase 6: Polish

- [X] T010 [P] A simulation-level test: `Simulation<Dps>` driven by a scripted `Agc` that commands ON and a thrust, checking mass and MET agree, in `crates/apollosim-sim/src/dps.rs`
- [X] T011 [P] Update `crates/apollosim-sim/README.md`, crate docs in `crates/apollosim-sim/src/lib.rs` and `CHANGELOG.md` (Added, APS-42)
- [X] T012 Run every gate (fmt, clippy, tests with and without `CI=true`, layering, deny, coverage, screenshots) and the quickstart

## Dependencies

T001 ∥ T002 → T003 → US1 (T004 → T005) → US2 (T006 → T007) → US3 (T008 → T009) → Polish. All
stories edit `dps.rs`, so they run in order.

## Parallel examples

- T001 (docs) alongside T002 (code).
- T011 alongside T010.

## Implementation strategy

MVP = US1 + US2 (thrust and propellant); US3 (gimbal) completes the acceptance.
