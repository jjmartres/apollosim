# Tasks: Application loop with fixed-rate simulation and rendering

**Input**: Design documents from `specs/011-app-loop/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: included (test-first, constitution IV). Time tests are seen red before `time.rs` is
implemented. Loop tests use a fake clock and scripted timed events, with no sleep and no terminal.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Add `apollosim-sim` to `[workspace.dependencies]` in Cargo.toml and as a dependency of crates/apollosim/Cargo.toml; run scripts/check-layering.sh (still green)

## Phase 2: Foundational (simulation time, blocks every story)

- [X] T002 Write the unit tests of contracts/sim-time.md in crates/apollosim-sim/src/time.rs, with `todo!()` bodies so they compile, and run `cargo test -p apollosim-sim`: red. Tests cover:
  - `SimClock` steps, elapsed and `hhh:mm:ss` display (data-model.md SimClock.steps);
  - `Warp` factors, saturation and display (data-model.md Warp);
  - `TimeControl::advance` per G1–G4, i.e. split invariance, pause, warp and bound (data-model.md TimeControl.paused, TimeControl.warp, TimeControl.backlog_us).
- [X] T003 Implement `STEP`, `MAX_CATCH_UP`, `SimClock`, `Warp` and `TimeControl` in crates/apollosim-sim/src/time.rs with integer µs arithmetic (research.md R1, R2); export `pub mod time` and update the module docs in crates/apollosim-sim/src/lib.rs; tests green

## Phase 3: User Story 1 - A living screen driven by simulated time (Priority: P1) 🎯 MVP

**Goal**: the clock advances on its own, redraws ≥ 30/s, bounded catch-up.

**Independent Test**: quickstart §2 and §5; loop tests below.

- [X] T004 [US1] Write loop tests first in crates/apollosim/src/app.rs, with a fake clock (`Cell<Duration>`) and a timed event script (research.md R4):
  - no input for 10 s at ×1 → 500 steps and ≥ 300 frames;
  - the screen shows `MISSION CLOCK 000:00:10`;
  - a 5 s stall → at most `MAX_CATCH_UP` worth of steps;
  - event-source errors propagate.
- [X] T005 [US1] Rewrite `run` in crates/apollosim/src/app.rs as the frame loop:
  - generic over `Backend`, a clock `FnMut() -> Duration` and events `FnMut(Duration) -> io::Result<Option<Event>>`;
  - advance `TimeControl` and step `SimClock`, draw, then wait until the next frame deadline;
  - drain pending events, then redraw;
  - target 60 FPS, deadline reset when late (research.md R3);
  - return frame and step counts for tests.
  
  The splash shows the clock (contracts/controls.md).
- [X] T006 [US1] Wire the real monotonic clock (`Instant::elapsed`) and the branch-free crossterm poll/read source in crates/apollosim/src/main.rs (research.md R4); keep the coverage-exclusion comment accurate

## Phase 4: User Story 2 - Pause and time acceleration (Priority: P2)

**Goal**: `space` pauses, `+`/`=`/`-` change the warp, and the state is shown.

**Independent Test**: quickstart §3–§4; loop tests below.

- [X] T007 [US2] Write tests first in crates/apollosim/src/app.rs:
  - `space` pauses: no steps while paused, `PAUSED` shown, frames continue;
  - pressing `space` again resumes without a jump;
  - `+` ×3 → ×10 and the screen shows `×10`; a 4th `+` stays at ×10, and `=` acts like `+`;
  - `-` steps back down and saturates at ×1;
  - at ×10, 1 s → 500 steps;
  - releases are ignored and repeats count.
- [X] T008 [US2] Map keys to `TimeControl` in crates/apollosim/src/app.rs (contracts/controls.md, research.md R6) and show `RUNNING`/`PAUSED`, the warp and the key line on the splash, using theme roles only
- [X] T009 [US2] List the keys in `--help` (crates/apollosim/src/cli.rs USAGE_TEXT) and update its test

## Phase 5: User Story 3 - The terminal is always given back (Priority: P3)

**Goal**: restoration on quit, on error and on panic.

**Independent Test**: quickstart §6–§7.

- [X] T010 [US3] Keep the tests that `q`/`Esc` quit and that errors propagate (crates/apollosim/src/app.rs, crates/apollosim/src/cli.rs); document in crates/apollosim/src/main.rs why `color_eyre::install` comes before `ratatui::init` (research.md R5)
- [X] T011 [US3] Run quickstart §6–§7 by hand, with the panic patch reverted afterwards; record the result in research.md R5

## Phase 6: Polish & Cross-Cutting

- [X] T012 [P] Update crates/apollosim-sim/README.md (it now holds simulation time) and README.md (Controls table: space, +/-, q/Esc)
- [X] T013 [P] Add the `[Unreleased]` entry to CHANGELOG.md (Added: live mission clock, pause, time warp)
- [X] T014 Run the gates in quickstart §1: fmt, clippy, test, layering, coverage > 90%
- [X] T015 Commit (Conventional Commits, `Refs: APS-11`, no attribution), push, open the PR with the constitution checklist; wait for the 11 checks
- [ ] T016 After merge, follow the website PR #13 rule: rebase it, update the Controls section, and serve it for validation

## Dependencies

- Setup (T001) → Foundational (T002 → T003) → US1 (T004 → T005 → T006) → US2 (T007 → T008 → T009)
  → US3 (T010 → T011) → Polish.
- US2 and US3 use the loop of US1; US3 needs no new code beyond comments.

## Parallel Opportunities

- T012 and T013 touch different files.
- Inside each story, the tests come first and then the implementation in the same file: these are
  sequential.

## Implementation Strategy

MVP = US1 (a ticking clock at 60 FPS). US2 adds the controls, US3 secures the exit. A single PR
covers all three, since the story is 5 points.
