# Tasks: Inertial measurement unit model

**Input**: `specs/108-imu-model/` (plan, spec, research, data-model, contracts)

**Tests**: test-first (constitution IV).

## Phase 1: Setup

- [X] T001 Add APS-108, APS-109, APS-110 to `docs/roadmap.md`, APS-34 depending on them, epic points updated

## Phase 2: Foundational

- [X] T002 Write failing tests then implement `atan`, `atan2`, `asin` in `crates/apollosim-agc/src/trig.rs` (SC-003, research R2); `pub mod trig` in `crates/apollosim-agc/src/lib.rs`
- [X] T003 Add `Model::gravity` (default zero) and the pair sum in `crates/apollosim-sim/src/dynamics.rs`, `Gravity::gravity` in `moon.rs`, forwarding in `attitude.rs`, with tests

## Phase 3: User Story 1 - Gimbal angles (P1)

- [X] T004 [US1] Write failing tests in `crates/apollosim-sim/src/imu.rs`: identity gives zeros, known Y-Z-X angles read back within a count, 1,000-attitude round trip (SC-001), quantization and range (data-model.md `cdu`)
- [X] T005 [US1] Implement `CDU_COUNT`, `gimbal_angles` in `crates/apollosim-sim/src/imu.rs`; declare the module in `lib.rs`

## Phase 4: User Story 2 - Pulses (P1)

- [X] T006 [US2] Write failing tests in `crates/apollosim-sim/src/imu.rs`: free fall gives none, 10 s and 60 s thrust sums (SC-002) with and without gravity, carried fractions (data-model.md `Imu.fraction`), negative pulses
- [X] T007 [US2] Implement `PULSE`, `Imu::measure` in `crates/apollosim-sim/src/imu.rs`

## Phase 5: User Story 3 - Into the simulation (P2)

- [X] T008 [US3] Write failing tests in `crates/apollosim-sim/src/simulation.rs`: a burning LM's pulses reach the computer, angles match the attitude, pinned IMU bits, default simulation neutral
- [X] T009 [US3] Own an `Imu` in `Simulation`, fill `sensors.imu` each step, add `Simulation::imu()` in `crates/apollosim-sim/src/simulation.rs`

## Phase 6: Polish

- [X] T010 Docs: `crates/apollosim-sim/README.md`, `crates/apollosim-agc/README.md`, `lib.rs` docs, `CHANGELOG.md`
- [X] T011 Gates: fmt, clippy, tests (also `CI=true`), layering, deny, coverage > 90%, screenshots identical

## Dependencies

T001 → T002 → T003 → US1 → US2 → US3 → Polish.
