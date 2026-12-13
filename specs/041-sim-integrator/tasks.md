# Tasks: Simulation clock and deterministic integrator

**Input**: design documents in `specs/041-sim-integrator/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/sim-api.md

**Tests**: test-first (constitution IV): each story writes its failing tests before the code.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Add the internal `apollosim-agc` dependency to `crates/apollosim-sim/Cargo.toml` and declare the new modules (`math`, `rng`, `state`, `dynamics`, `simulation`) in `crates/apollosim-sim/src/lib.rs`

## Phase 2: Foundational (blocks every story)

- [X] T002 [P] Write tests then implement `Vec3` and `Quat` (data-model.md `Vec3`, `Quat`; contract `math`) in `crates/apollosim-sim/src/math.rs`: arithmetic, dot, cross, norm, Hamilton product, conjugate, rotate, normalized — exactly rounded operations only (research R1)
- [X] T003 [P] Write tests then implement `Masses` and `State` (data-model.md `Masses.total`, `State` default with identity attitude) in `crates/apollosim-sim/src/state.rs`

## Phase 3: User Story 2 - Accurate fixed-step integration (P1)

**Goal**: RK4 over a pluggable model. **Independent test**: analytic cases.

- [X] T004 [US2] Write failing tests in `crates/apollosim-sim/src/dynamics.rs`: constant acceleration exact to rounding; harmonic oscillator error ratio 14–18 when the step halves (SC-003); constant spin vs exact rotation < 1e-9 and |q|−1 < 1e-12 (SC-004); linear flow drains and stops at zero, other masses unchanged; coast keeps velocity, rates, masses; zero rate does not drift the attitude
- [X] T005 [US2] Implement `Derivative`, `Model`, `Coast` and `rk4` in `crates/apollosim-sim/src/dynamics.rs` (research R2, R6): stage times `met + c·dt`, q̇ = ½ q ⊗ (0, ω), renormalise the attitude (data-model.md `Quat` validation), clamp propellants at zero (data-model.md `Masses` validation)

## Phase 4: User Story 1 - Reproducible runs (P1)

**Goal**: seedable generator and bit-identical runs. **Independent test**: two runs and pinned bits.

- [X] T006 [P] [US1] Write tests then implement `Rng` (SplitMix64 seeding xoshiro256**, research R3) in `crates/apollosim-sim/src/rng.rs`: reference vectors from the published algorithms, same seed same sequence, different seeds differ, `next_f64` in [0, 1)
- [X] T007 [US1] Write failing tests in `crates/apollosim-sim/src/simulation.rs`: two 10,000-step runs with a spinning, accelerating, draining model end bit-identical (SC-001); `reference_run_bits_are_pinned` compares `to_bits` of every state field to constants (SC-002, FR-010)
- [X] T008 [US1] Implement `Simulation` (contract `simulation`; data-model.md `Simulation`) in `crates/apollosim-sim/src/simulation.rs`: `new`, `Default` with `Coast` and `DEFAULT_SEED`, accessors, `rng()`; then pin the golden constants

## Phase 5: User Story 3 - One mission clock (P2)

**Goal**: the MET drives every subsystem. **Independent test**: steps, MET and computer agree.

- [X] T009 [US3] Write failing tests in `crates/apollosim-sim/src/simulation.rs`: 50 steps → MET 1 s and a recording `Agc` stepped 50 times by 20 ms; commands kept from the last step
- [X] T010 [US3] Implement `Simulation::step(&mut self, agc: &mut dyn Agc)` (research R5) in `crates/apollosim-sim/src/simulation.rs`
- [X] T011 [US3] Rewire the loop in `crates/apollosim/src/app.rs`: replace `clock: SimClock` and the direct `agc.step` with a `Simulation`; the MET pill and pre-flight clock read `sim.met()`; existing pause/warp/catch-up tests stay green

## Phase 6: Polish

- [X] T012 [P] Update `crates/apollosim-sim/README.md`, the crate docs in `crates/apollosim-sim/src/lib.rs` and `CHANGELOG.md` (Added, APS-41)
- [X] T013 Run every gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `CI=true cargo test`, `scripts/check-layering.sh`, `cargo deny check`, `scripts/coverage.sh`, `scripts/screenshots.sh` (no change), and the quickstart

## Dependencies

- T001 → T002, T003 → US2 (T004 → T005) → US1 (T006 ∥, T007 → T008) → US3 (T009 → T010 → T011) → Polish.
- US1's golden run needs the integrator (US2), hence US2 first although both are P1.

## Parallel examples

- T002 and T003 (different files).
- T006 alongside T004/T005 (rng.rs is independent).
- T012 alongside T013's preparation.

## Implementation strategy

MVP: Phases 1–3 (state + RK4). Then reproducibility (US1), then the single clock (US3) which
touches the application.
