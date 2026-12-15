# Tasks: FDAI attitude indicator

**Input**: design documents from `specs/061-fdai/`

**Tests**: test-first (constitution IV).

## Phase 1: Setup

- [X] T001 Add the `fdai` module skeleton and export `Fdai`, `FdaiReading`, `RateScale` in crates/apollosim-tui/src/widgets/fdai.rs and crates/apollosim-tui/src/widgets/mod.rs

## Phase 2: Foundational

- [X] T002 Add `Commands::needles` (data-model.md `Commands.needles`) with `NEEDLE_COUNT` and `NEEDLE_FULL_SCALE`, defaulting to zero, in crates/apollosim-agc/src/io.rs

## Phase 3: User Story 1 - The attitude ball (P1)

**Goal**: the ball turns with each gimbal; read-outs R/P/Y.

**Independent test**: render at several gimbal angles.

- [X] T003 [US1] Write tests: ball orientation matches `apollosim_sim::imu::gimbal_angles` round trip; horizon level at zero; each gimbal moves the ball; read-outs 0–359 with wrap; tiny areas; determinism, in crates/apollosim-tui/src/widgets/fdai.rs
- [X] T004 [US1] Implement the ball (data-model.md `FdaiReading.cdu`): two tones, 30° grid, antialiased, reticle, and the read-outs, in crates/apollosim-tui/src/widgets/fdai.rs

## Phase 4: User Story 2 - Rate and error needles (P1)

**Goal**: the computer drives the error needles; the widget draws rate and error needles.

**Independent test**: autopilot offset gives counts; needle positions match values.

- [X] T005 [P] [US2] Write tests: 2° pitch offset gives Q counts ≈ −2°/count toward the target, others ≈ 0; zero when off; refreshed every 200 ms; limited to ±384, in crates/apollosim-agc/src/simplified/dap.rs
- [X] T006 [US2] Implement the needle drive in the DAP and pass it through `Commands`, in crates/apollosim-agc/src/simplified/dap.rs and crates/apollosim-agc/src/simplified/mod.rs
- [X] T007 [P] [US2] Write tests: rate needle at 60%/12% for 3°/s on 5/25°/s, pinned at 30°/s; error needle pinned beyond 5 1/16°; layout roll top, pitch right, yaw bottom, in crates/apollosim-tui/src/widgets/fdai.rs
- [X] T008 [US2] Implement the needles (data-model.md `FdaiReading.rates`, `FdaiReading.needles`, `FdaiReading.scale`, Deflections) in crates/apollosim-tui/src/widgets/fdai.rs

## Phase 5: Polish

- [X] T009 [P] Add the `fdai` benchmark in crates/apollosim-tui/benches/half_blocks.rs
- [X] T010 [P] Docs: CHANGELOG.md, crates/apollosim-agc/README.md, crates/apollosim-tui/README.md, docs/sources.md (usage, gap row), docs/roadmap.md note
- [X] T011 Gates: fmt, clippy, tests, layering, deny, coverage, screenshots unchanged

## Dependencies

T001 → T003 → T004 → T007 → T008; T002 → T005 → T006; T009–T011 last.

## Parallel

T005 (agc) alongside T003/T004 (tui).

## Strategy

US1 first (the ball), then US2.
