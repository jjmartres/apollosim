# Tasks: Lunar environment and landing radar

**Input**: Design documents from `specs/044-lunar-environment/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/environment-api.md

**Tests**: test-first (constitution IV): each story's tests are written before its code.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Declare the `moon`, `terrain` and `radar` modules and their crate docs in crates/apollosim-sim/src/lib.rs

## Phase 2: Foundational

- [X] T002 Test then add `Rng::normal` (Irwin–Hall, research R6) and `Rng::stream(seed, stream)` (independent stream, research R7) in crates/apollosim-sim/src/rng.rs
- [X] T003 [P] Test then extend the computer interface: `RadarPosition`, data-model.md `LandingRadar.position`, `LandingRadar.low_scale` and `Commands.radar_position2`, defaults neutral, in crates/apollosim-agc/src/io.rs

## Phase 3: User Story 1 - The Moon pulls (P1)

**Goal**: central gravity around any force model. **Independent test**: orbit closes, drop at μ/r².

- [X] T004 [US1] Write tests: gravity at 15 km above the site is μ/r² toward the centre and zero at the origin; a circular orbit at 15 km closes after one period within 1 m (SC-001); engine plus gravity add (`Gravity<Dps>`), in crates/apollosim-sim/src/moon.rs
- [X] T005 [US1] Implement data-model.md `Moon.MU`, `Moon.LANDING_SITE_RADIUS`, `gravity()` and `Gravity<M>` (derivative adds gravity, `advance` forwarded, `inner`/`inner_mut`) in crates/apollosim-sim/src/moon.rs

## Phase 4: User Story 2 - There is ground under the LM (P1)

**Goal**: seeded crater terrain. **Independent test**: pinned bits, clear disc, range of heights.

- [X] T006 [US2] Write tests: same seed bit-identical and another seed differs; heights within the clear disc exactly 0; 400 km track every 50 m within ±1,000 m with some negative samples; pinned height bits at five points; `coordinates` is `None` for p.x ≤ 0; `altitude` above flat ground, in crates/apollosim-sim/src/terrain.rs
- [X] T007 [US2] Implement data-model.md `Terrain.seed`, `Terrain.height`, `Terrain.coordinates`, `Terrain.altitude` with the two crater layers and profile of research R3, in crates/apollosim-sim/src/terrain.rs

## Phase 5: User Story 3 - The landing radar sees the ground (P1)

**Goal**: radar reading with geometry, limits, noise. **Independent test**: acceptance scenarios 1–8.

- [X] T008 [US3] Write tests: beam and axis constants match the trigonometric transform of the loaded angles (research R4); flat-ground slant range at 10,000 ft with +X vertical in position 2 (within 3σ in ≥ 99% of 1,000 readings, SC-003); low scale at 2,000 ft; face-down beam sees nothing; 40,000 ft range good velocity not, 50,000 ft neither; velocity projections; hover velocity not good, range good; antenna transit 5 s with `Neither` and nothing good (SC-005); same seed bit-identical and pinned reading bits; an ignored release timing test under 1 ms (SC-006), in crates/apollosim-sim/src/radar.rs
- [X] T009 [US3] Implement data-model.md `LandingRadar.antenna`, `LandingRadar.rng`, `advance`, `slant_range` (research R5) and `measure` filling data-model.md `LandingRadar.altitude`, `.velocity`, `.range_good`, `.velocity_good`, `.low_scale`, `.position` (research R6), in crates/apollosim-sim/src/radar.rs

## Phase 6: User Story 4 - The computer gets the radar every step (P2)

**Goal**: plumbing into `Simulation`. **Independent test**: a recording computer sees the radar.

- [X] T010 [US4] Write tests: above the site with the beam on the ground the computer receives good range equal to `sim.sensors()`; commanding position 2 moves the antenna and the bits change; the default simulation reports no good data; the APS-41 golden run is unchanged, in crates/apollosim-sim/src/simulation.rs
- [X] T011 [US4] Own `Terrain` and `LandingRadar` in `Simulation` (seeded from the simulation seed), advance the antenna with `commands.radar_position2`, measure after integration, pass the sensors to the computer, expose `terrain()`, `radar()`, `sensors()`, in crates/apollosim-sim/src/simulation.rs

## Phase 7: Polish

- [X] T012 [P] Add SRC-26 and update the APS-40 matrix row in docs/sources.md; amend docs/adr/0001-agc-trait.md with the radar additions
- [X] T013 [P] Update crates/apollosim-sim/README.md, README.md (if it lists sim features) and CHANGELOG.md (Added, APS-44)
- [X] T014 Run the gates: fmt, clippy, `cargo test`, `CI=true cargo test`, layering, deny, coverage > 90%, screenshots identical

## Dependencies

- T001 → all; T002, T003 → T008–T011; US1 and US2 independent; US3 needs US2 (terrain); US4 needs US2, US3.
- Parallel: T003 with T002; T004–T005 with T006–T007; T012 with T013.

## Implementation Strategy

MVP: US1 (gravity). Then terrain, radar, plumbing; one PR for the story.
