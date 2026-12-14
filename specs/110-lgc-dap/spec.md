# Feature Specification: LGC digital autopilot

**Feature Branch**: `aps-110-lgc-dap`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-110 (epic APS-30): "As the guidance computer, I want an attitude autopilot
that fires the RCS jets and trims the descent engine, so that the landing programs can point the
thrust."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Attitude hold (Priority: P1)

With the mode control switch at ATT HOLD or AUTO and the LM mass known, the computer holds the
attitude: every 100 ms it estimates the attitude error and rates from the gimbal angles and fires
the flight software's jet groups (P axis, and the U and V axes where jets do not cross-couple)
to bring the vehicle back within the deadband.

**Why this priority**: every powered program needs a steady vehicle.

**Independent Test**: start the simulated LM tumbling slowly, engage the switch, watch the rates
die out and the attitude settle within the deadband.

**Acceptance Scenarios**:

1. **Given** the switch at OFF, **When** the computer steps, **Then** no jet fires and no trim
   drives, whatever the attitude.
2. **Given** ATT HOLD engaged with the vehicle turning at 1°/s on each axis, **When** 20 s pass,
   **Then** the rates are below 0.2°/s and the attitude is within the deadband plus 0.2° of the
   attitude at engagement.
3. **Given** a positive roll error, **When** the autopilot corrects it, **Then** it fires the
   −P jets (3, 8, 11, 16 group) and never a U or V group alone for a pure roll.
4. **Given** pitch or yaw errors, **When** the autopilot corrects them, **Then** it fires only
   the U groups (+U 5 14, −U 6 13) and V groups (+V 1 10, −V 2 9).
5. **Given** an unknown LM mass, **When** the switch is engaged, **Then** the autopilot does not
   fire.

---

### User Story 2 - Maneuver to a thrust direction (Priority: P1)

In AUTO, the computer can be told a direction for the thrust axis. It turns the vehicle along
the shortest rotation, roll about the thrust axis left free, at the selected maneuver rate
(0.5, 2, 5 or 10°/s), then holds.

**Why this priority**: the landing programs point the thrust where guidance asks.

**Independent Test**: command a direction 30° away and measure the duration, the peak rate and
the final pointing.

**Acceptance Scenarios**:

1. **Given** a direction 30° from the thrust axis at 2°/s, **When** the maneuver runs, **Then** it
   ends within 25 s with the thrust axis within the deadband plus 0.2° of the direction, and the
   rate never exceeds 2.5°/s.
2. **Given** ATT HOLD instead of AUTO, **When** a direction is commanded, **Then** the vehicle
   holds and does not maneuver.
3. **Given** a commanded direction equal to the thrust axis, **When** the autopilot steps,
   **Then** it simply holds.

---

### User Story 3 - Descent engine trim (Priority: P2)

With the descent engine thrusting, the computer drives the engine gimbal so that the thrust goes
through the centre of gravity: it estimates the offset angular acceleration the engine causes
and drives the trim for the time that cancels it, at most 2 s at a time, from the
gimbal rate, the thrust, the pivot-to-centre-of-gravity distance and the inertia it computes from
the mass.

**Why this priority**: without trim the jets fight the engine for the whole burn; it replaces the
simulation's stand-in trim.

**Independent Test**: burn the descent engine for 60 s with the stand-in off and measure the
angle between the thrust and the centre of gravity at the end.

**Acceptance Scenarios**:

1. **Given** a 60 s burn at 40% with the stand-in trim off, **When** it ends, **Then** the thrust
   line is within 0.3° of the centre of gravity.
2. **Given** a positive pitch trim command, **When** the gimbal moves, **Then** the thrust tilts
   toward −Z (positive rotation of the bell about Y, as the flight software assumes), and a
   positive roll command tilts it toward +Y.
3. **Given** a burn, **When** each navigation cycle runs, **Then** the computer's LM mass drops
   by its share of the velocity gained over the exhaust velocity.

### Edge Cases

- The switch moves from OFF to ATT HOLD while the vehicle turns: the attitude at that moment is
  held.
- A commanded direction opposite to the thrust axis: any perpendicular rotation axis is taken.
- No thrust: no trim drive.
- Translation (ullage) jets, hand-controller rate command, jet and quad failures: not in scope.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The autopilot MUST run every 100 ms of computer clock when the switch is at AUTO or
  ATT HOLD and the LM mass is known; at OFF it MUST command no jets and no trim.
- **FR-002**: It MUST estimate per axis the attitude error, rate and offset angular acceleration
  from the gimbal-angle attitude, knowing the effect of the jets it fired.
- **FR-003**: It MUST fire the P-axis couples and the U- and V-axis groups of the flight software,
  with on-times whole multiples of the 20 ms step and at most one cycle.
- **FR-004**: Deadbands MUST be selectable among 0.3°, 1.0° and 5.0° (default 0.3°); maneuver
  rates among 0.5, 2, 5 and 10°/s (default 2°/s).
- **FR-005**: In AUTO, a commanded thrust direction MUST be reached by the shortest rotation at
  the maneuver rate, roll about the thrust axis left free.
- **FR-006**: One-jet accelerations and the pivot-to-centre-of-gravity distance MUST come from
  the mass by the flight software's descent curve fits.
- **FR-007**: With the descent engine thrusting, the trim MUST be driven every 2 s for the time
  |offset acceleration / acceleration change rate|, at most 2 s, in the direction that cancels
  it; a positive drive lowers the acceleration on its axis (pitch → Q, roll → R).
- **FR-008**: The LM mass MUST be settable (as the crew's N47) and lowered each navigation cycle
  by m·|Δv|/VE, VE = 2,955.88868 m/s.
- **FR-009**: The simulation's positive pitch trim MUST tilt the thrust toward −Z.
- **FR-010**: Nothing visible MUST change for the player (switch OFF by default).

### Key Entities

- **Autopilot**: deadband, maneuver rate, target attitude, commanded direction, per-axis
  estimates, jet on-times left, trim drive times left.
- **LM mass**: the computer's knowledge of the vehicle mass.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Hold from 1°/s on each axis: rates below 0.2°/s and attitude within the deadband
  plus 0.2° within 20 s.
- **SC-002**: A 30° maneuver at 2°/s ends within 25 s, peak rate at most 2.5°/s, final pointing
  within the deadband plus 0.2°.
- **SC-003**: After a 60 s burn with the computer trimming, the thrust is within 0.3° of the
  centre of gravity.
- **SC-004**: At OFF, no jet fires over a whole run; runs are bit-identical (pinned bits).
- **SC-005**: Existing tests and screenshots unchanged, but for the pitch trim sign.

## Assumptions

- Default maneuver rate 2°/s: the Apollo 11 setting is not in the source inventory.
- The estimator is a three-state filter per axis; the flight software's is more elaborate.
- Trimming uses the drive-time law (TIMEGMBL) only; the full trim attitude-control law is not
  modelled: the jets hold the attitude.
- The simulation's stand-in trim stays for runs without a computer; it is turned off when the
  computer trims.
- P-axis control uses two-jet couples.
