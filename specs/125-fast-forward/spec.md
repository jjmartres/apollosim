# Feature Specification: Fast-forward to the next step

**Feature Branch**: `aps-125-fast-forward`
**Created**: 2026-12-25
**Status**: Draft
**Input**: Roadmap story APS-125 (epic APS-10), asked by the player: "Can we have a fast-forward
between each step, that stops about 2 min before the step?"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fast-forward a coast to just before the next step (Priority: P1)

A player flying a long phase (the translunar coast, lunar orbit, the Earth parking orbit, the
lunar surface) presses `>`. The flight runs as fast as the machine allows, for real: the computer
keeps computing, CAPCOM's calls and the mission log come at their times. Two minutes before the
next step (a burn's ignition, a PAD read-up, the night pass, the entry interface…) the time rate
goes back to ×1 by itself, and a notice in the header names the step coming.

**Why this priority**: it is the whole request: long waits pass quickly without skipping what
happens in between, as `j`'s instant jump does.

**Independent Test**: start the translunar phase, fly TLI, press `>`: the flight runs fast and
stops at ×1 two minutes before the next step, with the notice; the log holds the calls made on
the way.

**Acceptance Scenarios**:

1. **Given** a cruise phase with the next step 3 h ahead, **When** the player presses `>`,
   **Then** the header shows the fast-forward state and the time left, and the flight stops at
   ×1 exactly 2:00 before the step with a notice naming it.
2. **Given** a fast-forward under way, **When** CAPCOM reads up a PAD or calls for an action,
   **Then** the fast-forward stops there at ×1.
3. **Given** a fast-forward under way, **When** the computer flashes a display asking for a
   response or raises a program alarm, **Then** the fast-forward stops at ×1.

---

### User Story 2 - Interrupt or refuse a fast-forward (Priority: P2)

The player can stop a fast-forward at any time; where there is nothing to fast-forward to, `>`
says why, as `j` does.

**Why this priority**: the player must always keep control of the clock.

**Independent Test**: start a fast-forward and press Space, `+`, `-`, `>`, `j` or Esc: it stops
at ×1 (Space also pauses, `j` also jumps, Esc also leaves the flight as before). During a burn,
`>` shows "no fast-forward now" with the reason.

**Acceptance Scenarios**:

1. **Given** a fast-forward under way, **When** the player presses `>` again or `+`/`-`,
   **Then** it stops and the rate is ×1 (then changed by `+`/`-` as usual).
2. **Given** a burn, the Saturn V's boost, a P52 or a P57, or a step less than 2 min ahead,
   **When** the player presses `>`, **Then** nothing changes and the header says "no
   fast-forward now" with the reason.

---

### User Story 3 - Every phase and the guidance know `>` (Priority: P3)

`>` works in every flight (the Apollo 11, 12 and 14 descents, the ascent, the rendezvous, every
Apollo 11 command module and lunar module phase) and the NEXT hints, the help, the README and the
site mention it.

**Why this priority**: consistency; the feature is found where the player looks.

**Independent Test**: in each phase family, `>` stops 2:00 before that phase's next step; the
hint that names `j` also names `>`.

**Acceptance Scenarios**:

1. **Given** the Apollo 11 descent 10 min before PDI, **When** the player presses `>`,
   **Then** the flight stops at ×1 2:00 before PDI.
2. **Given** a NEXT hint offering `j`, **When** it is shown, **Then** it also offers `>`.

### Edge Cases

- The step is less than 2:00 ahead: refused with a notice.
- An event needing the player (alarm, flashing display, PAD, engine on, abort, end of flight)
  comes before the stop point: the fast-forward stops there.
- The machine is slow (the flight-software emulators): the fast-forward still stops exactly at
  the stop point; it only takes longer.
- A fast-forward is under way when the flight is saved: the save holds the flight as at ×1;
  resuming does not fast-forward.
- Replay: the fast-forward is not part of the recording; a replay runs at its own rate.
- The debrief opens or the flight ends during a fast-forward: it stops.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `>` MUST start a fast-forward in every flight when the next step of the phase is
  more than 2:00 ahead and the phase allows it.
- **FR-002**: A fast-forward MUST run the simulation for real (computer, ground calls, log,
  trajectory), as fast as the machine allows while the screen stays responsive.
- **FR-003**: It MUST stop by itself at the step's time minus 2:00, exactly, with the rate set to
  ×1 and a header notice naming the step.
- **FR-004**: It MUST stop earlier, at ×1, when a program alarm, a flashing display asking for a
  response, a PAD read-up or a call asking for an action, an engine lighting, an abort or the
  end of the flight occurs.
- **FR-005**: Space, `+`, `-`, `>`, `j` and Esc MUST interrupt it, at ×1, before doing what
  they already do (Space pauses, `j` jumps, Esc leaves).
- **FR-006**: The header MUST show, during a fast-forward, its state, the step it goes to and
  the simulated time left to the stop point, in place of the rate.
- **FR-007**: `>` MUST be refused with "no fast-forward now: <reason>" during a burn, the boost,
  a P52 or P57, after the end, or when no step is more than 2:00 ahead.
- **FR-008**: Each phase MUST define its steps: ignitions (PDI, each burn's TIG, the ascent's TIG,
  CSI, CDH, TPI), PAD read-ups, the acquisitions and losses of signal that matter, the launch's
  ΔAZ call, night pass, uplink, Go for TLI and end, the entry's separation and entry interface,
  the lunar surface's alignments and timeline events.
- **FR-009**: The fast-forward MUST NOT be recorded; save, resume, replay and scores are
  unchanged.
- **FR-010**: `j` MUST keep its behaviour.
- **FR-011**: The NEXT hints that name `j` MUST also name `>`; the help, the README and the site
  MUST list `>`.

### Key Entities

- **Step**: a moment of the phase the player acts on or watches, with its time and a short name.
- **Fast-forward**: the target step, the stop time (step − 2:00), and why it ended (arrived,
  interrupted, an event needing the player).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In every phase family, a fast-forward ends with the simulated clock within one
  simulation step of the step − 2:00, at ×1.
- **SC-002**: On the simplified computers a 1-hour coast is fast-forwarded in under 10 s of real
  time on the CI machine class; on the flight-software emulators it is at least as fast as ×100.
- **SC-003**: The screen keeps redrawing at least 10 times per second during a fast-forward,
  and an interrupting key acts within that time.
- **SC-004**: Flights flown with fast-forwards replay exactly and score the same as at ×1.

## Assumptions

- The 2:00 lead is fixed (not configurable).
- No fast-forward on the mission select screen or the DSKY sandbox.
- A fast-forward never crosses an event needing the player; the player presses `>` again after
  dealing with it.
- The existing time warp (×1 … ×100) is kept.
