# Feature Specification: Flight recorder, replay and debrief

**Feature Branch**: `aps-73-flight-recorder`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-73 (epic APS-70): "As a player, I want to replay and analyse my flight, so
that I can compare it with Apollo 11." Acceptance: inputs and the seed are recorded; a run can be
replayed exactly; the debrief shows altitude/velocity/fuel charts against the Apollo 11 profile,
plus a score.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Replay a flight exactly (Priority: P1)

Every DSKY key and every change of the crew's controls is recorded with the step it happened at,
together with the options and the random seed. From the debrief, `r` replays the flight in the
cockpit: the same world, step for step, the player's keys ignored, the header saying REPLAY.

**Why this priority**: the recording is what the debrief and later stories (APS-74) stand on.

**Independent Test**: fly with PRO answers, a redesignation and P66 clicks; replay; the final
state is identical to the bit.

**Acceptance Scenarios**:

1. **Given** a flight with keys and control changes, **When** it is replayed for the same number
   of steps, **Then** position, velocity, attitude, masses and the computer's display are
   identical.
2. **Given** a replay, **When** the player presses a crew or DSKY key, **Then** nothing changes in
   the replay.

---

### User Story 2 - Debrief against Apollo 11 (Priority: P1)

The debrief shows three charts over the ground elapsed time: altitude, altitude rate (descent
velocity) and descent propellant, the player's flight as a line and Apollo 11 as points; then the
outcome, the distance from the target, the propellant left, the touchdown speed and a score out
of 100. It opens with `d` in flight, and by itself 10 s after the LM comes to rest; Esc goes back
to the flight.

**Apollo 11 profile** (points, each sourced):

- altitude: PDI 49,376 ft at 102:33:05 [SRC-08]; the ALSJ commentary and the crew's call-outs
  [SRC-06] from 33,500 ft at 102:38:32 down to 20 ft at 102:45:25; contact at 102:45:40;
- altitude rate: the call-outs from 100 ft/s down at 102:41:51 to ½ ft/s at 102:45:25 [SRC-06];
- descent propellant: the PDI load [SRC-08]; 8 % at 102:44:00, 5.6 % when the low-level light
  latched at 102:44:31, 5 % at 102:44:45, about 770 lb left at landing [SRC-06].

**Acceptance Scenarios**:

1. **Given** a landed flight, **When** 10 s have passed at rest, **Then** the debrief opens with
   its three charts and the score.
2. **Given** the no-input landing, **Then** the score is at least 70 and the charts show both
   series.
3. **Given** a crash, **Then** the score is 0 and the outcome says so.

### Edge Cases

- Debrief before PDI: charts with the coasting part only; no outcome yet ("in flight"), score
  not given.
- A replay reaching the end of the recording keeps flying with no input.
- The debrief on a small terminal: the too-small message.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The flight MUST record the options, the seed, and each DSKY key and crew-control
  change with its step.
- **FR-002**: A replay MUST reproduce the recorded flight bit for bit.
- **FR-003**: The flight MUST keep a trace sampled every second: GET, altitude, altitude rate,
  descent propellant.
- **FR-004**: The debrief MUST chart the trace against the sourced Apollo 11 points.
- **FR-005**: The score MUST follow a published rule (below).
- **FR-006**: `d` opens the debrief in flight; it opens by itself 10 s after the LM comes to rest;
  `r` replays; Esc returns to the flight.

**Score** (a game rule, not historical): 0 without a landing or for a crash, tip-over, abort or
dry tanks; otherwise 40 for a nominal landing (20 for a hard one), plus up to 30 for accuracy
(30 at the target, 0 at 1 km or more), up to 20 for propellant left (20 at 10 % of the load or
more), up to 10 for softness (10 at rest, 0 at 10 ft/s down or more).

### Key Entities

- **Recording**: options, seed, step count, the keys and control changes with their steps.
- **Trace sample**: GET, altitude, altitude rate, propellant.
- **Debrief**: outcome, distance, propellant left, touchdown speed, score.

## Success Criteria *(mandatory)*

- **SC-001**: A replay matches the original flight exactly at every compared step.
- **SC-002**: The debrief opens in one key press from the flight.
- **SC-003**: Every Apollo 11 point on the charts cites its source.

## Assumptions

- Saving recordings to disk and loading them is left to APS-74 (save and resume).
- Altitude is above the landing-site sphere (the crew's call-outs read the radar, above the local
  ground: the difference is small near the site).
- The call-outs' times are those of the transcript; the ALSJ commentary's altitudes are placed at
  the line they follow.
