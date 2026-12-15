# Feature Specification: FDAI attitude indicator

**Feature Branch**: `aps-61-fdai`

**Created**: 2026-12-15

**Status**: Draft

**Input**: Roadmap APS-61 (epic APS-60): "As a commander, I want an FDAI ball with rate and error
needles, so that I can fly attitude precisely."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The attitude ball (Priority: P1)

The flight director attitude indicator (FDAI) shows the LM's total attitude, taken from the IMU
gimbal angles, as a ball that turns with the vehicle, with the roll, pitch and yaw angles read out
in degrees beside it (SRC-10 p. 3-20).

**Why this priority**: attitude is what the commander flies by; without the ball nothing else on
the instrument has a reference.

**Independent Test**: draw the instrument at several gimbal angles and compare the ball and the
read-outs.

**Acceptance Scenarios**:

1. **Given** all gimbal angles at zero, **Then** the ball shows its horizon level across the centre
   and the read-outs show 0 0 0.
2. **Given** a change of one gimbal angle (pitch, roll or yaw), **Then** the ball moves (vertically,
   rotates, horizontally) and only that read-out changes.

---

### User Story 2 - Rate and error needles (Priority: P1)

Rate needles show the body rates from the rate gyros at 25°/s or 5°/s full scale, as the RATE SCALE
switch selects (SRC-10 p. 3-23); error needles show the attitude errors the computer sends, the
autopilot's following errors, full scale at 5 1/16° (SRC-01 NEEDLER). Both pin at full scale.

**Why this priority**: the needles are how attitude is flown precisely (nulling errors and rates).

**Independent Test**: drive the computer's autopilot off its target and read its needle output;
draw the instrument with given rates and needle values.

**Acceptance Scenarios**:

1. **Given** the autopilot holding an attitude and the vehicle turned 2° off it in pitch, **Then**
   the pitch error output is about 2° toward the target and the other two are near zero.
2. **Given** the autopilot off, **Then** the error outputs are zero.
3. **Given** a 3°/s pitch rate, **Then** the pitch rate needle sits at 60% of full scale on the 5°/s
   scale and 12% on the 25°/s scale; at 30°/s it is pinned on both.
4. **Given** an error beyond 5 1/16°, **Then** its needle is pinned at full scale.

### Edge Cases

- Gimbal angles near ±180° and 360° wrap: the ball and read-outs stay continuous (0–359°).
- Errors beyond the error counter's range (42 3/16°) are limited, as the computer limits them.
- A very small instrument area: nothing is drawn outside it, no panic.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The ball MUST show the stable member as seen from the vehicle, turned by the three
  IMU gimbal angles.
- **FR-002**: Read-outs MUST give roll (middle gimbal), pitch (inner gimbal) and yaw (outer gimbal)
  in whole degrees 0–359, and the three body rates in °/s.
- **FR-003**: The computer MUST output the FDAI error needle drive (error counter counts, ±384, 384
  counts = 42 3/16°), command minus present attitude on each autopilot axis, refreshed every other
  autopilot cycle (200 ms), zero when the autopilot is off.
- **FR-004**: Error needles MUST deflect in proportion, full scale at 5 1/16°, pinned beyond.
- **FR-005**: Rate needles MUST deflect in proportion to the rates, full scale at the selected 5°/s
  or 25°/s, pinned beyond; the selected scale MUST be shown.
- **FR-006**: Roll needles at the top, pitch at the right, yaw at the bottom.
- **FR-007**: Deterministic output; the instrument drawn within 8 ms at its size.

### Key Entities

- **FDAI reading**: gimbal angles, body rates, error needle counts, rate scale.
- **Error needle drive**: three signed counts from the computer.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Each gimbal angle visibly moves the ball and changes only its own read-out.
- **SC-002**: Needle positions match the rate and error values to within one display pixel, pinned
  at full scale.
- **SC-003**: A 2° pitch error gives an error output of 2° ± 0.2°.
- **SC-004**: Drawn within 8 ms; existing snapshots and screenshots unchanged.

## Assumptions

- The rate gyros are perfect: the rates are the vehicle's body rates.
- The ball's colours, grid (every 30°) and the reticle are design choices; the real ball's markings
  are not reproduced (gap noted).
- The needle layout (roll top, pitch right, yaw bottom) follows photographs of the instrument; no
  drawing has been checked (gap noted).
- The display alternation of the flight software (needles every other 100 ms cycle) is kept; the
  relay start-up sequence (three passes before display) is not.
- Only the PGNS sources are modelled (ATTITUDE MON PGNS, RATE/ERR MON LDG RDR/CMPTR); AGS and
  rendezvous radar sources are out of scope.
- The instrument is not yet in the cockpit (APS-72).
