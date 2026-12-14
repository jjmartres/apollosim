# Tasks: Reaction control system and attitude dynamics

**Input**: Design documents from `specs/043-rcs-attitude/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/rcs-attitude-api.md

**Tests**: test-first (constitution IV): each story's tests are written before its code and fail
first.

## Phase 1: Setup

- [X] T001 Add SRC-27 (Apollo 11 Mission Report Supplement 5, LM RCS performance, NTRS 19720018196) to `docs/sources.md` and to the APS-40 matrix row

## Phase 2: Foundational (blocks every story)

- [X] T002 Split RCS propellant per system: `Masses.rcs: [f64; 2]` (data-model.md `Masses.rcs`), `total()` adding `rcs[0] + rcs[1]` as one term, `add_scaled`/`clamped` per system; move `MassLayout` and `centre_of_gravity` from `dps.rs` to `crates/apollosim-sim/src/state.rs`; update every user in `crates/apollosim-sim/src/{dps,dynamics,simulation,moon}.rs`; golden reference keeps its 287 kg in system A and appends system B's bits (research R6)
- [X] T003 Add `Derivative.torque` (data-model.md `Derivative.torque`), `Add for Derivative`, and `impl Model for (A, B)` with tests (sum of derivatives, `advance` forwarded to both) in `crates/apollosim-sim/src/dynamics.rs`
- [X] T004 Report the descent engine torque in `Dps::derivative` with a test in `crates/apollosim-sim/src/dps.rs`

## Phase 3: User Story 1 - Sixteen jets push and turn the LM (P1)

**Goal**: the jet table, geometry and thrust. **Independent test**: fire jet groups on a vehicle
at rest; check force and torque.

- [X] T005 [US1] Write failing tests in `crates/apollosim-sim/src/rcs.rs`: table consistency (numbers, names, systems, quads, channel bits per research R1; data-model.md `Jet.number`, `Jet.quad`, `Jet.channel`, `Jet.bit`), ±U, ±V, ±P couples force-free with the expected torque directions, ±X translation, plume loss on down-firing jets, nothing for no jets
- [X] T006 [US1] Implement `System`, `Direction`, `Jet`, `JETS`, constants, `Rcs` (`advance` latching `commands.jets`, `force`, `torque`, `derivative`) in `crates/apollosim-sim/src/rcs.rs`; declare the module in `crates/apollosim-sim/src/lib.rs`

## Phase 4: User Story 2 - The jets burn propellant from two systems (P1)

**Goal**: drain per system, dry systems, gauges. **Independent test**: fire one system's jet for
10 s.

- [X] T007 [US2] Write failing tests in `crates/apollosim-sim/src/rcs.rs`: full gauges 100%, 10 s drain equals thrust × time ÷ exhaust velocity on its system only, dry system jets inert, quantities clamp at zero (data-model.md `Rcs` quantities)
- [X] T008 [US2] Implement flows per system, dry-system check, `loaded()` and `quantities()` in `crates/apollosim-sim/src/rcs.rs`

## Phase 5: User Story 3 - Rigid body with mass-dependent inertia (P1)

**Goal**: Euler equations, Luminary inertia fits. **Independent test**: known torques on several
masses; torque-free spins.

- [X] T009 [US3] Write failing tests in `crates/apollosim-sim/src/attitude.rs`: one-jet acceleration equals 1JACC within 0.1% across the mass range, clamping outside it, lighter turns faster, constant spin, two-axis spin conserves energy and momentum over 100 s, DPS off-centre thrust rotates the vehicle, massless vehicle inert
- [X] T010 [US3] Implement `one_jet_acceleration`, `inertia`, `RigidBody<M>` in `crates/apollosim-sim/src/attitude.rs`; declare the module in `crates/apollosim-sim/src/lib.rs`

## Phase 6: User Story 4 - The models fly together (P2)

**Goal**: the LM as one model in the simulation. **Independent test**: a recording computer fires
the +P jets.

- [X] T011 [US4] Write failing tests in `crates/apollosim-sim/src/simulation.rs`: `Lm` stepped with a computer commanding +P jets rolls positively and drains both systems; pinned bits of a short LM run with jets
- [X] T012 [US4] Add `pub type Lm = RigidBody<Gravity<(Dps, Rcs)>>` in `crates/apollosim-sim/src/simulation.rs`

## Phase 7: Polish

- [X] T013 Update crate docs (`crates/apollosim-sim/src/lib.rs`, `dps.rs` header: torque now rotates the vehicle), `crates/apollosim-sim/README.md`, `CHANGELOG.md` (Added, APS-43)
- [X] T014 Run the gates: fmt, clippy `-D warnings`, `cargo test`, `CI=true cargo test`, `scripts/check-layering.sh`, `cargo deny check`, `scripts/coverage.sh` (> 90%), screenshots identical

## Dependencies

T001 → T002 → T003 → T004 → US1 (T005–T006) → US2 (T007–T008); US3 (T009–T010) after T004;
US4 (T011–T012) after US1–US3; Polish last. Stories 1 and 3 touch different files and can run in
parallel after Phase 2.

## Implementation Strategy

MVP: Phase 2 + US1 (jets push and turn). Then propellant, rigid body, composition, polish; one PR.
