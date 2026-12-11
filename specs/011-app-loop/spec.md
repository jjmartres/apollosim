# Feature Specification: Application loop with fixed-rate simulation and rendering

**Feature Branch**: `aps-11-app-loop`

**Created**: 2026-12-11

**Status**: Draft

**Input**: Roadmap story APS-11 (epic APS-10, depends on APS-4): "As a player, I want smooth,
responsive screens, so that the simulator feels alive." Acceptance criteria: the simulation ticks
at a fixed rate, independently of the render rate; input is handled without blocking; the UI
redraws at least 30 times per second; pause (`space`) and time acceleration (×1, ×2, ×5, ×10) are
supported; the terminal is always restored on exit, including on panic.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A living screen driven by simulated time (Priority: P1)

The player starts apollosim. The screen shows a mission clock that advances smoothly in simulated
time, whether or not the player touches a key. Simulated time advances in fixed steps of the same
length, however fast or slow the terminal draws.

**Why this priority**: every later screen (DSKY, instruments, descent) needs a clock that ticks
on its own and a screen that keeps up with it. Today the program waits for a key before drawing
again, so nothing can move.

**Independent Test**: launch the binary, do nothing for ten seconds; the clock reads about ten
seconds. In tests, feed the loop a scripted clock and no keys, and check the number of simulation
steps and the clock shown.

**Acceptance Scenarios**:

1. **Given** the simulator is running at ×1, **When** 10 s of real time pass without input,
   **Then** the mission clock shows 10 s (to within one step) and the screen has been redrawn at
   least 30 times per second.
2. **Given** any pattern of frame durations totalling the same real time, **When** the loop runs,
   **Then** the number of simulation steps, and so the simulated time, is the same.
3. **Given** a frame that takes much longer than usual (terminal stalled, laptop suspended),
   **When** the loop resumes, **Then** it catches up at most a bounded amount of simulated time
   and the screen stays responsive instead of trying to replay the whole stall.

---

### User Story 2 - Pause and time acceleration (Priority: P2)

The player presses `space` to freeze the mission and again to resume. They speed up time through
×1, ×2, ×5 and ×10 and slow it back down. The screen always shows whether the mission is running
or paused and at which rate.

**Why this priority**: long coasts need acceleration and any procedure needs a pause, but both
are only useful once time flows (US1).

**Independent Test**: with a scripted clock and scripted keys, check that paused time does not
advance, that each warp factor multiplies the steps taken per real second, and that the screen
shows the state and factor.

**Acceptance Scenarios**:

1. **Given** the mission is running, **When** the player presses `space`, **Then** simulated time
   stops, the screen shows "PAUSED", and the screen keeps redrawing and accepting keys.
2. **Given** the mission is paused, **When** the player presses `space`, **Then** simulated time
   resumes from where it stopped, with no jump for the time spent paused.
3. **Given** the rate is ×1, **When** the player presses `+` three times, **Then** the rate goes
   ×2, ×5, ×10, and a fourth press keeps ×10; `-` steps back down to ×1 and stops there.
4. **Given** the rate is ×10, **When** 1 s of real time passes, **Then** 10 s of simulated time
   pass, in the same fixed steps as at ×1.

---

### User Story 3 - The terminal is always given back (Priority: P3)

Whatever happens, quitting with `q` or `Esc`, an error, or a crash, the player's terminal comes
back usable: normal screen, cursor visible, input echoed.

**Why this priority**: a broken terminal after a crash is the worst first impression a TUI can
give; it is already mostly true today and must stay true with the new loop.

**Independent Test**: quit normally, make the event source fail, and trigger a panic inside the
loop in a debug build; in each case the shell prompt is usable without `reset`.

**Acceptance Scenarios**:

1. **Given** the simulator is running, **When** the player presses `q` or `Esc`, **Then** the
   program exits with status 0 and the terminal is restored.
2. **Given** reading input fails, **When** the loop stops, **Then** the terminal is restored and
   the error is reported with status 1.
3. **Given** a panic occurs while the screen is active, **When** the program ends, **Then** the
   terminal is restored before the panic report is printed.

### Edge Cases

- A key held down produces repeat events: each repeat counts as a press for `+`/`-`, but releases
  are ignored (as today for `q`).
- Pressing `+` or `-` while paused changes the rate shown; time stays frozen until resumed.
- A frame takes longer than the catch-up bound: the excess real time is dropped, not owed.
- The real clock never goes backwards in the loop; a zero-length frame takes no step.
- Many input events arrive at once: all pending events are handled before the next draw, so the
  screen never lags behind the keyboard.
- The terminal is resized: the next frame is drawn at the new size.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Simulated time MUST advance only in whole fixed steps of one constant length, and
  the step count MUST depend only on the real time elapsed, the pause state and the rate, not on
  how that time was split into frames.
- **FR-002**: The simulation clock MUST be headless and deterministic: it MUST NOT read the wall
  clock or depend on the terminal; the loop gives it elapsed time.
- **FR-003**: The loop MUST wait for input no longer than the time until the next frame is due,
  so that a quiet keyboard never stops time or redraws.
- **FR-004**: The screen MUST be redrawn at least 30 times per second while running or paused.
- **FR-005**: The simulated time caught up after one frame MUST be bounded; real time beyond the
  bound is discarded.
- **FR-006**: `space` MUST toggle pause; while paused no step is taken and resuming causes no jump.
- **FR-007**: `+` (also `=`, the same key without Shift on most layouts) MUST step the rate up and
  `-` step it down through ×1, ×2, ×5, ×10, saturating at both ends; the rate starts at ×1.
- **FR-008**: `q` and `Esc` MUST quit, as today. Key releases MUST be ignored.
- **FR-009**: The screen MUST show the mission clock (hours, minutes, seconds), the run state
  (running or PAUSED) and the rate (×1 … ×10), and the keys that act on them.
- **FR-010**: The terminal MUST be restored on normal exit, on error and on panic.
- **FR-011**: The loop MUST be testable without a real terminal, real clock or sleeping: the clock,
  the event source and the screen are supplied by the caller.

### Key Entities

- **Simulation clock**: counts fixed steps since the start of the mission; gives the simulated
  time. Knows nothing of real time.
- **Time control**: run state (running, paused) and rate (×1, ×2, ×5, ×10); turns elapsed real
  time into a number of steps, keeping the remainder for the next frame and bounding catch-up.
- **Frame pacing**: when the next draw is due and how long input may be waited for.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At ×1, after 60 s of real time without input, the clock shows 60 s to within one
  step.
- **SC-002**: The screen redraws at least 30 times per second at ×1 and at ×10, running or paused.
- **SC-003**: A key press is reflected on screen within one frame (at most 1/30 s).
- **SC-004**: Two runs fed the same real-time pattern take exactly the same number of steps,
  whatever the frame split.
- **SC-005**: After a normal quit, an error, or a panic, the terminal is usable without `reset`
  in 100% of the tested cases.

## Assumptions

- The simulation step is 20 ms (50 steps per simulated second), a constant later stories may
  change; the redraw target is 60 frames per second, well above the 30 required.
- The catch-up bound is 250 ms of real time per frame (the same clamp the website replay uses).
- `+`/`-` are chosen over digits because the digits are reserved for the DSKY keyboard (APS-2x);
  the help overlay (APS-16) will list these keys.
- The splash screen stays the only screen; it gains the clock, state and rate. Real content
  (DSKY, instruments) comes with APS-12 and later.
- Input recording and replay (constitution III) is out of scope; the loop only keeps them possible
  by routing every key through one place.
