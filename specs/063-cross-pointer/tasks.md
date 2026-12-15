# Tasks: Cross-pointer horizontal velocity indicator

**Input**: Design documents from `specs/063-cross-pointer/`

**Tests**: test-first (requested): each story's tests are written before its code and must fail first.

## Phase 1: Setup

- [X] T001 Add `CrossPointerDrive` (data-model.md `CrossPointerDrive.forward`, `CrossPointerDrive.lateral`), `VELOCITY_COUNT`, `VELOCITY_LIMIT` and `Commands::cross_pointer` in crates/apollosim-agc/src/io.rs

## Phase 2: Foundational

None.

## Phase 3: User Story 2 - The computer's velocities (Priority: P1)

**Goal**: R10's cross-pointer output.

**Independent Test**: `cargo test -p apollosim-agc cross_pointer`.

- [X] T002 [US2] Tests: level downrange motion gives forward only; the outer gimbal turns it into lateral; limited to ±359; nothing when disabled; UHYP latched at enabling, in crates/apollosim-agc/src/simplified/r10.rs
- [X] T003 [US2] Extend `LandingDisplays::step` with the velocity, position and outer gimbal angle and the cross-pointer output in crates/apollosim-agc/src/simplified/r10.rs; wire it in crates/apollosim-agc/src/simplified/mod.rs; LGC integration test in crates/apollosim-agc/src/simplified/burnbaby.rs

## Phase 4: User Story 1 - The cross-pointer and its scales (Priority: P1)

**Goal**: the `CrossPointer` widget.

**Independent Test**: `cargo test -p apollosim-tui cross_pointer`.

- [X] T004 [US1] Tests: `CrossPointerReading::select` per switch position (data-model.md `CrossPointerReading.forward`, `CrossPointerReading.lateral`, `CrossPointerReading.source`); deflection on both scales and pinning (data-model.md `CrossPointerReading.scale`); pointer positions in the raster; X10 placard; OFF; tiny areas; determinism, in crates/apollosim-tui/src/widgets/cross_pointer.rs
- [X] T005 [US1] Implement `PointerScale`, `CrossPointerReading`, `pointer_deflection` and `CrossPointer::render` in crates/apollosim-tui/src/widgets/cross_pointer.rs; export in crates/apollosim-tui/src/widgets/mod.rs
- [X] T006 [US1] Snapshot test in crates/apollosim-tui/src/widgets/cross_pointer.rs
- [X] T007 [P] [US1] Benchmark `cross_pointer_24x12` in crates/apollosim-tui/benches/half_blocks.rs

## Phase 5: Polish

- [X] T008 [P] Docs: CHANGELOG.md, crates/apollosim-agc/README.md, crates/apollosim-tui/README.md, docs/sources.md (usage + gap row "X-pointer face markings"), docs/roadmap.md notes
- [X] T009 Gates: fmt, clippy, tests, scripts/check-layering.sh, cargo deny, scripts/coverage.sh (> 90%), screenshots unchanged

## Dependencies

T001 → T002 → T003; T001 → T004 → T005 → T006, T007; T008 and T009 last.

## Parallel examples

T007 and T008 side by side once T005 is done.

## Implementation strategy

US2 then US1, one pull request.
