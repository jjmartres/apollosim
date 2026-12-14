# Tasks: Sky, Earth and lighting

**Input**: Design documents from `specs/054-sky-earth/`

**Tests**: test-first (constitution IV).

## Phase 1: Foundational

- [X] T001 Test then port LSPOS, MOONMX and the star catalogue, and give `Sky` (data-model.md
  `Sky.sun`, `Sky.earth`, `Sky.earth_phase`, `Sky.earth_radius`) and `stars` in
  `crates/apollosim-sim/src/sky.rs`

## Phase 2: User Story 2 - One Sun for everything (P1)

- [X] T002 [US2] Tests then `moon::sun()` from the ephemeris at touchdown in
  `crates/apollosim-sim/src/moon.rs`

## Phase 3: User Story 1 - The Earth where it was (P1)

- [X] T003 [US1] Tests then the Earth disc (lit side, edge coverage) in
  `crates/apollosim-tui/src/widgets/terrain_view.rs`
- [X] T004 [US1] Tests then the sky through the window (Earth inside the outline windows-up) in
  `crates/apollosim-tui/src/widgets/window.rs`

## Phase 4: User Story 3 - Stars (P2)

- [X] T005 [US3] Tests then stars only without ground, the pixel mask, in
  `crates/apollosim-tui/src/widgets/terrain_view.rs` and `window.rs`

## Phase 5: Polish

- [X] T006 Benchmark with the sky in `crates/apollosim-tui/benches/half_blocks.rs`; READMEs,
  `docs/sources.md` usage lines, CHANGELOG, roadmap note; gates

## Dependencies

T001 → US2 → US1 → US3 → T006.
