# Tasks: P63 braking phase guidance

**Input**: specs/034-p63-braking/ (plan, spec, research, data-model, contracts/p63-api.md)

**Tests**: test-first (constitution IV): each test task precedes its implementation.

## Phase 1: Setup

- [X] T001 Declare `landing` and `burnbaby` modules in crates/apollosim-agc/src/simplified/mod.rs

## Phase 2: Foundational

- [X] T002 Tests then implementation: navigation coasting predictor (average-G, no thrust), a cycle counter and a radial position correction in crates/apollosim-agc/src/simplified/navigation.rs
- [X] T003 Tests then implementation: guidance frame (research "Guidance frame"), time to go (cubic, Newton), lead-time coefficients and ACG, AFC limit with HIGHESTF in crates/apollosim-agc/src/simplified/landing.rs (data-model.md Landing.ttf, Landing.frame, Landing.afc)

## Phase 3: User Story 1 - Ignition sequence (P1)

**Independent test**: select P63 from a pre-PDI state; check TIG, displays, ullage, engine and thrust against the clock.

- [X] T004 [US1] Tests then implementation: ignition algorithm IGNALG (TIG, burn direction) in crates/apollosim-agc/src/simplified/landing.rs (data-model.md Ignition.tig)
- [X] T005 [US1] Tests then implementation: countdown and ignition sequencing (blank, V06N62, ullage jets 2 6 10 14, V99N62 flashing, PRO go-ahead, late PRO, ullage off, ZOOM, V34 to P00) in crates/apollosim-agc/src/simplified/burnbaby.rs (data-model.md Ignition.go, Ignition.lit, Ignition.stage)
- [X] T006 [US1] P63 in PROGRAMS, V37E63E refusal without state vector or mass, PRO and V34 routing in crates/apollosim-agc/src/simplified/pinball.rs; N61 and N62 in crates/apollosim-agc/src/simplified/nouns.rs; wiring and commands (engine, thrust, jets, DAP pointing at the burn direction, powered deadband) in crates/apollosim-agc/src/simplified/mod.rs

## Phase 4: User Story 2 - Braking guidance and throttle (P1)

**Independent test**: fly the braking phase closed loop; throttle-down time, thrust never in the forbidden band.

- [X] T007 [US2] Tests then implementation: throttle hysteresis LOWCRIT/HIGHCRIT and thrust command in crates/apollosim-agc/src/simplified/landing.rs (data-model.md Landing.ftp, Landing.thrust)
- [X] T008 [US2] Guidance pass after each navigation cycle, DAP pointed along AFC, V06N63 refresh, N63/N68 values (speed, altitude rate, altitude, slant range, TTF, ΔH) in crates/apollosim-agc/src/simplified/mod.rs and crates/apollosim-agc/src/simplified/nouns.rs

## Phase 5: User Story 3 - High gate (P1)

- [X] T009 [US3] Tests then implementation: phase switch at TTF > −62 s to the approach targets, PROG 64 (P64 in PROGRAMS, not selectable by V37) in crates/apollosim-agc/src/simplified/landing.rs and crates/apollosim-agc/src/simplified/mod.rs (data-model.md Landing.phase)
- [X] T010 [US3] Closed-loop test pre-PDI to high gate (SC-001 to SC-004, SC-006, pinned bits) in crates/apollosim-sim/src/simulation.rs

## Phase 6: User Story 4 - LR altitude updates (P2)

- [X] T011 [US4] Tests then implementation: POSUPDAT after V57 (position-1 beam, weight 0.35(1 − H/HMAX), range good, H < HMAX) in crates/apollosim-agc/src/simplified/navigation.rs and mod.rs
- [X] T012 [US4] Closed-loop test: 100 m altitude error below 30 m within 60 s (SC-005) in crates/apollosim-sim/src/simulation.rs

## Phase 7: Polish

- [X] T013 Docs: crates/apollosim-agc/README.md, CHANGELOG.md, docs/roadmap.md note; gates (fmt, clippy, test, layering, deny, coverage, screenshots AE 0)

## Dependencies

T001 → T002 → T003 → US1 (T004–T006) → US2 (T007–T008) → US3 (T009–T010); US4 (T011–T012) after T002 and T006. T013 last.

## Strategy

MVP: US1 + US2 + US3 (the braking phase is one flight); US4 adds the radar.
