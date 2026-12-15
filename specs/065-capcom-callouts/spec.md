# Feature Specification: CAPCOM call-outs

**Feature Branch**: `aps-65-capcom-callouts`

**Created**: 2026-12-15

**Status**: Draft

**Input**: Roadmap APS-65 (epic APS-60): "As a player, I want Mission Control call-outs ("60 seconds",
"30 seconds", "We're GO on that alarm"), so that the flight feels like the real mission."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Mission Control answers what happens (Priority: P1)

During the descent, the CAPCOM speaks when the vehicle's state calls for it, with the words and
the delays of the Apollo 11 air-to-ground transcript (SRC-06):

| Trigger | Delay | Call-out |
| --- | --- | --- |
| First 1201 or 1202 program alarm | 27 s | "We're Go on that alarm." |
| Later 1201 or 1202 alarm | 6 s | "Roger. 1201 alarm. We're Go. Same type. We're Go." (the code heard) |
| The engine throttles down from the fixed throttle point | 5 s | "Roger. We copy throttle down." |
| Burn time 7, 8, 9 minutes, engine on in P63/P64 | 0 s | "At 7 minutes, you're looking great to us, Eagle." / "You're looking great at 8 minutes." / "Eagle, you're looking great. Coming up 9 minutes." |
| P64 selected with the engine on | 26 s | "Eagle, Houston. You're Go for landing. Over." |
| DES QTY light: 60 s and 30 s left of the 94 s countdown to Bingo | 34 s, 64 s | "60 seconds." / "30 seconds." |
| Engine off after lunar contact | 12 s, then 21 s | "We copy you down, Eagle." then "Roger, Tranquility. We copy you on the ground. You got a bunch of guys about to turn blue. We're breathing again. Thanks a lot." |

**Why this priority**: it is the story.

**Independent Test**: feed a sequence of situations and read the call-outs and their times.

**Acceptance Scenarios**:

1. **Given** a 1202 alarm at T, **Then** "We're Go on that alarm." at T + 27 s, once.
2. **Given** a 1201 alarm later, **Then** "Roger. 1201 alarm. …" 6 s after it.
3. **Given** an alarm other than 1201/1202, **Then** no call-out.
4. **Given** the DES QTY light at T, **Then** "60 seconds." at T + 34 s and "30 seconds." at T + 64 s;
   contact before then cancels the ones not yet said.
5. **Given** a slower or faster descent, **Then** the call-outs follow the events, not the clock.

---

### User Story 2 - Call-outs in the mission log (Priority: P1)

Each call-out appears in the mission log with its mission elapsed time, marked as from CAPCOM.

**Independent Test**: log a call-out and read the log line.

**Acceptance Scenarios**:

1. **Given** a call-out, **Then** a log line "CAPCOM: …" at its time; Go calls read as good news,
   the fuel calls as cautions, the others as information.

### Edge Cases

- No call-out is said twice, even if its trigger repeats (except the alarm reply, once per alarm).
- A call-out due after the run ends is never said.
- With no engine ignition, the burn-time call-outs never come.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Call-outs MUST be triggered by state changes (alarm, program, throttle, burn time,
  DES QTY, contact and shutdown) with the delays above.
- **FR-002**: Each call-out MUST be logged in the mission log with its time and a CAPCOM mark.
- **FR-003**: Deterministic: the same run gives the same call-outs at the same times.

### Key Entities

- **Situation**: what CAPCOM watches at one instant (the observation of the event log, the latest
  alarm code, the commanded thrust).
- **Call-out**: what CAPCOM says.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Replaying the Apollo 11 events gives each call-out within 5 s of its transcript time.
- **SC-002**: Each call-out appears once in the log, at its time to the second.
- **SC-003**: Existing snapshots and screenshots unchanged.

## Assumptions

- The flight controllers' judgment is reduced to fixed delays from the transcript; only executive
  overflow alarms (1201, 1202) get a Go.
- The crew's own transmissions are not simulated; the "Tranquility" reply follows the shutdown
  call-out with the transcript's spacing.
- Bingo comes 94 s after the DES QTY light (ALSJ commentary); the countdown is not recomputed
  from the actual propellant flow.
- Voice, before-PDI calls and "30 seconds to P64" (which needs the guidance's time to go) are out
  of scope; the log reaches the screen with APS-72.
