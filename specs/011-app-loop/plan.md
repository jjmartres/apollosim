# Implementation Plan: Application loop with fixed-rate simulation and rendering

**Branch**: `aps-11-app-loop` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/011-app-loop/spec.md`

## Summary

Replace the blocking splash loop with a real-time loop. It has three parts:

- **Simulation clock**: a headless, deterministic clock in `apollosim-sim`. It counts fixed 20 ms
  steps.
- **Time control**: also in `apollosim-sim`. It turns real elapsed time into a whole number of
  steps, using an integer accumulator. It handles pause and the ×1/×2/×5/×10 warp, and bounds
  catch-up to 250 ms of real time per frame.
- **Frame loop**: in the `apollosim` binary. It reads an injected monotonic clock and advances the
  simulation. It then draws the frame and waits for input no longer than the next frame is due
  (target 60 FPS).

The splash screen shows the mission clock, the run state and the warp factor. The loop is generic
over backend, clock and event source, so tests run it with a fake clock and scripted events. They
never sleep and need no terminal. Terminal restoration on panic relies on the hook that
`ratatui::init` installs. That hook is installed after `color_eyre`'s, so it restores the terminal
first and then chains the report.

## Technical Context

**Language/Version**: Rust 2024, MSRV 1.89

**Primary Dependencies**:
- ratatui 0.30.2 and crossterm 0.29.0 (`event::poll`/`event::read`), color-eyre;
- no new external crate;
- `apollosim-sim` becomes a dependency of the binary.

**Storage**: N/A

**Testing**: `cargo test`:
- unit tests for the clock and the time control in `apollosim-sim`;
- loop tests in `apollosim` with a ratatui `TestBackend`, a fake clock and scripted timed events;
- a buffer-content check of the splash.

**Target Platform**: Linux, macOS, Windows (crossterm)

**Project Type**: Rust workspace: TUI binary + headless libraries

**Performance Goals**: ≥ 30 FPS required, 60 FPS targeted; the splash is trivial to draw

**Constraints**:
- No wall clock or terminal in `apollosim-sim` (constitution II, III).
- A slow frame must not change simulated time (V).
- `main.rs` stays branch-free; it is the coverage exclusion (X).

**Scale/Scope**: ~300 lines of Rust plus tests

## Constitution Check

| Principle | Status | Note |
| --- | --- | --- |
| I Historical fidelity | N/A | No flight model yet |
| II Layered architecture | PASS | Clock/time control in `apollosim-sim` (no terminal); loop and drawing in the binary; layering script unchanged |
| III Deterministic simulation | PASS | Integer steps and integer µs accumulator; time is given, never read, by the sim; same real-time total → same step count is tested |
| IV Test-first | PASS | Clock, warp and accumulator tests written first; loop tests with fake clock before the rewrite |
| V Performance budget | PASS | Fixed step decoupled from frames; bounded catch-up; no per-frame allocation beyond the splash text |
| VI Accessibility & theming | PASS | Theme roles only; state shown as words ("PAUSED"), not by colour alone |
| VII Quality gates | PASS | fmt, clippy, tests, MSRV, layering, coverage |
| VIII Conventions | PASS | Conventional Commits, CHANGELOG `[Unreleased]` |
| IX Portability | PASS | crossterm only; `+`, `=`, `-`, space exist on every layout used in CI terminals |
| X Coverage | PASS | New logic in tested modules; `main.rs` only wires real clock/events, without branching |
| XI Documentation | PASS | README controls, `--help`, crate docs and README of `apollosim-sim`. Website controls are updated in the open website PR #13 after merge (maintainer's decision, 2026-12-10) |

No violations. Post-design re-check: PASS (unchanged).

## Project Structure

### Documentation (this feature)

```text
specs/011-app-loop/
├── plan.md  research.md  data-model.md  quickstart.md
├── contracts/sim-time.md     # public API of apollosim_sim::time
├── contracts/controls.md     # keys and what the screen shows
└── tasks.md                  # /speckit-tasks
```

### Source Code (repository root)

```text
crates/apollosim-sim/src/lib.rs     # module docs, `pub mod time`
crates/apollosim-sim/src/time.rs    # SimClock, Warp, TimeControl (+ unit tests)
crates/apollosim-sim/README.md      # role updated
crates/apollosim/Cargo.toml         # + apollosim-sim
Cargo.toml                          # workspace dep apollosim-sim
crates/apollosim/src/app.rs         # frame loop generic over backend/clock/events; splash with clock, state, warp
crates/apollosim/src/main.rs        # real monotonic clock + crossterm poll/read, no branching
crates/apollosim/src/cli.rs         # --help lists the keys
README.md  CHANGELOG.md
```

**Structure Decision**: the time logic lives in the simulation crate, because later stories (APS-40
dynamics, APS-70 scenario) step the world with it. The frame loop belongs to the binary until the
TUI crate grows screens (APS-12).

## Complexity Tracking

None.
