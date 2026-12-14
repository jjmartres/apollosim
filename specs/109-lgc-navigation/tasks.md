# Tasks: LGC navigation: IMU readings and state vector

**Input**: `specs/109-lgc-navigation/` (plan, spec, research, data-model, contracts)

**Tests**: test-first (constitution IV).

## Phase 1: Setup

- [X] T001 Create `crates/apollosim-agc/src/simplified/navigation.rs` and declare it in `crates/apollosim-agc/src/simplified/mod.rs`

## Phase 2: Foundational (US3 - deterministic sine and cosine, P2, needed by US1)

- [X] T002 [US3] Write failing tests for `sin`, `cos` against the platform within 1e-15 and pinned bits in `crates/apollosim-agc/src/trig.rs` (SC-004)
- [X] T003 [US3] Implement Cephes `sin`, `cos` in `crates/apollosim-agc/src/trig.rs` (research R5)

## Phase 3: User Story 1 - Attitude from the gimbal angles (P1)

- [X] T004 [US1] Write failing tests in `crates/apollosim-agc/src/simplified/navigation.rs`: zero angles give the identity, the matrix matches the platform product of the three rotations, stays orthonormal (data-model.md `Navigation.attitude`)
- [X] T005 [US1] Implement `body_to_stable(&Cdu)` and the per-step refresh in `Navigation::step` in `crates/apollosim-agc/src/simplified/navigation.rs`
- [X] T006 [US1] Write the 1,000-attitude round trip against `gimbal_angles` in `crates/apollosim-sim/src/simulation.rs` (SC-003)

## Phase 4: User Story 2 - State vector (P1)

- [X] T007 [US2] Write failing tests in `crates/apollosim-agc/src/simplified/navigation.rs`: no state vector discards pulses (data-model.md `Navigation.state`, `Navigation.pulses`), one gravity-only cycle equals the CALCRVG equations, pulses enter Δv, earlier epoch catches up, later epoch waits, reloading drops pulses, gravity zero at the origin (data-model.md `Navigation.gravity`, `StateVector.epoch`)
- [X] T008 [US2] Implement `MU_MOON`, `CYCLE`, `PULSE`, `StateVector`, `lunar_gravity`, `Navigation::{load, state_vector, step}` in `crates/apollosim-agc/src/simplified/navigation.rs` (data-model.md `StateVector.position`, `StateVector.velocity`)
- [X] T009 [US2] Add `Lgc.navigation`, stepped in `Agc::step`, in `crates/apollosim-agc/src/simplified/mod.rs`
- [X] T010 [US2] Write tests in `crates/apollosim-sim/src/simulation.rs`: coast then burn within 10 m / 0.1 m/s (SC-001), 10-minute coast within 100 m (SC-002), pinned state-vector bits

## Phase 5: Polish

- [X] T011 Docs: `crates/apollosim-agc/README.md`, `crates/apollosim-agc/src/simplified/mod.rs` header, `CHANGELOG.md`
- [X] T012 Gates: fmt, clippy, tests (also `CI=true`), layering, deny, coverage > 90%, screenshots identical

## Dependencies

T001 → US3 (T002–T003) → US1 (T004–T006) → US2 (T007–T010) → Polish. No parallel work: the
tasks share files.
