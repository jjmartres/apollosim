# Feature Specification: Reaction control system and attitude dynamics

**Feature Branch**: `aps-43-rcs-attitude`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap story APS-43 (epic APS-40, depends on APS-41): "As a commander, I want the hand
controller to rotate the LM realistically, so that piloting feels authentic."

## User Scenarios & Testing *(mandatory)*

The hand controller reaches the jets through the computer's digital autopilot: the commander
deflects the controller, the computer fires jets. The autopilot is computer work (P66, APS-36).
This story provides what the computer commands: the sixteen jets, their propellant and the way the
vehicle turns. Nothing changes for the player yet; the application still coasts.

### User Story 1 - Sixteen jets push and turn the LM (Priority: P1)

The LM carries sixteen reaction control jets in four quads, four jets per quad: one firing up, one
firing down and two firing sideways. Each jet belongs to one of two independent systems, A or B,
and is named after its system, quad and firing direction, as in the flight documents (for example
B4U: system B, quad 4, up-firing).

- **Numbering**: the computer numbers the jets 1 to 16 and drives them through channels 5 and 6
  [SRC-01 Q_R-AXIS_RCS_AUTOPILOT, P-AXIS_RCS_AUTOPILOT, RCS_FAILURE_MONITOR; SRC-11 §2.1 channel
  table]:

  | Channel | Bit 1 | Bit 2 | Bit 3 | Bit 4 | Bit 5 | Bit 6 | Bit 7 | Bit 8 |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | 5 | 1 B4U | 2 A4D | 5 A3U | 6 B3D | 9 B2U | 10 A2D | 13 A1U | 14 B1D |
  | 6 | 7 B3A | 3 B4F | 15 A1F | 11 A2A | 12 B2L | 8 A3R | 4 A4R | 16 B1L |

- **Geometry**: the quads sit on the four diagonals: quad 1 forward-left, quad 2 aft-left, quad 3
  aft-right, quad 4 forward-right. Jets fire outward; a jet's thrust is opposite to its firing
  direction (a down-firing jet pushes up). The lever arm of a jet about the vehicle axes is 5.5 ft,
  the computer's one-jet torque of 550 ft·lbf over 100 lbf [SRC-01 CONTROLLED_CONSTANTS, TORKJET1].
- **Thrust**: 100 lbf per jet [SRC-01 CONTROLLED_CONSTANTS, FRCS4; SRC-27]. While the descent stage
  is attached, the down-firing jets lose 10.4 lbf to plume impingement on the descent stage
  (89.6 lbf effective) [SRC-27].
- **Firing**: the jets read the computer's jet command once per step and fire for the whole step.

**Why this priority**: every attitude change and every small translation of the LM goes through
these jets; the computer's autopilot needs them to act on.

**Independent Test**: fire chosen jets, alone and in the computer's usual groups, on a vehicle at
rest, and check the force, torque and rotation produced.

**Acceptance Scenarios**:

1. **Given** the computer's +U pair (jets 5 and 14), **When** they fire, **Then** the torque is
   equal about pitch and yaw (the U axis) and the forces cancel, but for the down-firing jet's
   plume loss.
2. **Given** the +V pair (jets 1 and 10), **Then** the torque is about the V axis (negative pitch,
   positive yaw) and the forces cancel, but for the plume loss.
3. **Given** the +P jets (4, 7, 12, 15), **Then** the vehicle rolls positively about X, with no net
   force.
4. **Given** the −X translation jets (1, 5, 9, 13, all up-firing), **Then** the vehicle accelerates
   along −X with no net torque about the centre of the quads.
5. **Given** a down-firing jet, **Then** its thrust is 89.6 lbf while the descent stage is attached;
   any other jet gives 100 lbf.
6. **Given** a jet number outside 1–16 or no jet commanded, **Then** nothing fires.

---

### User Story 2 - The jets burn propellant from two systems (Priority: P1)

Each system has its own propellant. Apollo 11 loaded 108 lb of fuel and 209 lb of oxidizer in each
system (317 lb per system, 634 lb in all), a mixture ratio of 1.94 [SRC-27 table IX; SRC-08
§9.13.3]. A firing jet drains its own system at its thrust over the exhaust velocity. A system that
runs dry cannot fire its jets; the other system still can.

The quantity left in each system, in percent of its load, is available for the propulsion panel's
RCS A and RCS B gauges (the panel itself is APS-64).

**Why this priority**: RCS propellant was a real constraint on Apollo 11, which used 319 lb against
253 lb predicted [SRC-27]; the gauges are part of the cockpit.

**Independent Test**: fire jets of one system for a known time and compare the propellant used and
the gauges with the expected values.

**Acceptance Scenarios**:

1. **Given** full systems, **Then** each gauge reads 100%.
2. **Given** one system-A jet firing for 10 s, **Then** system A loses thrust ÷ exhaust velocity ×
   10 s of propellant, system B nothing.
3. **Given** system B empty, **When** jets of both systems are commanded, **Then** only the A jets
   produce thrust.
4. **Given** a system draining to zero, **Then** its quantity stops at zero and never goes negative.

---

### User Story 3 - The LM turns as a rigid body whose inertia changes with mass (Priority: P1)

The vehicle rotates as a rigid body: the torques about its centre of gravity (from the jets and from
the descent engine) change its body rates, with the gyroscopic coupling between axes.

The inertia about each axis comes from the flight software's own model of the vehicle: the
computer estimates the angular acceleration one jet gives about each axis from the LM mass,
1JACC = A/(mass + C) + B, with fitted constants for the descent configuration [SRC-01
AOSTASK_AND_AOSJOB, INERCONA/B/C]. The inertia is the one-jet torque divided by that acceleration.
The mass is held within the computer's descent range, from 6,773.6 kg (LODESCNT + HIASCENT) to
15,300 kg (HIDESCNT) [SRC-01; SRC-26]. A full LM (about 15,000 kg) then turns at about 1.25°/s²
per jet; a nearly empty one (about 6,800 kg) at 2.2 to 2.8°/s².

**Why this priority**: realistic handling is the story's purpose; the vehicle must get more nimble
as it burns propellant, as the real one did.

**Independent Test**: apply known torques to vehicles of several masses and compare the angular
accelerations and the motion with the analytic answers.

**Acceptance Scenarios**:

1. **Given** one jet's torque about any axis on a vehicle at rest, **Then** the angular
   acceleration equals the computer's 1JACC for that mass, within rounding.
2. **Given** a lighter vehicle, **Then** the same torque turns it faster.
3. **Given** a vehicle spinning about one axis with no torque, **Then** its rate stays constant and
   its attitude turns at that rate.
4. **Given** a vehicle spinning about two axes with no torque, **Then** its rotational energy and
   angular momentum stay constant (gyroscopic coupling only exchanges rates).
5. **Given** the descent engine thrusting with its line off the centre of gravity, **Then** the
   vehicle starts to rotate; with the thrust line through the centre of gravity, it does not.
6. **Given** a mass outside the computer's descent range, **Then** the inertia is that of the
   nearest bound.

---

### User Story 4 - The models fly together (Priority: P2)

Force models can be combined: the descent engine, the jets, gravity and the rigid-body rotation
together form the LM in flight. The simulation runs them as one model, stepped by the same clock,
and passes the computer's jet commands to the jets every step.

**Why this priority**: the plumbing that lets the descent scenario and the autopilot (APS-34 to
APS-36) fly a complete LM.

**Independent Test**: step a simulation with the combined LM model and a recording computer that
commands jets, and check the vehicle responds.

**Acceptance Scenarios**:

1. **Given** a simulated LM and a computer commanding the +P jets, **When** the simulation steps,
   **Then** the roll rate grows and both systems drain.
2. **Given** the same seed and the same commands, **Then** two runs are bit-identical.
3. **Given** the application's default simulation, **Then** nothing changes: the vehicle coasts and
   the screens look the same.

### Edge Cases

- **Massless vehicle**: no acceleration and no rotation are produced (no division by zero).
- **All propellant gone in both systems**: no jet fires; the vehicle keeps its rates.
- **Opposing jets commanded together**: their effects add as physics says (they cancel); the
  simulation does not filter commands.
- **A single step's firing drains more than is left**: the quantity stops at zero.
- **Very high rates**: the attitude stays a valid rotation (renormalised every step).
- **Ascent stage alone**: out of scope; the descent configuration's inertia and the plume loss apply
  until staging exists.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Sixteen jets, numbered 1 to 16, each with its name, system (A or B), quad (1 to 4),
  firing direction and channel bit as in the table of User Story 1 [SRC-01; SRC-11].
- **FR-002**: Quads on the diagonals at a 5.5 ft lever arm from the vehicle's X axis [SRC-01
  TORKJET1]; jets fire outward and push the opposite way. The quads' height is a placeholder, like
  the other centre-of-gravity positions (SRC-17 gap), so sideways jets also tilt the vehicle in
  pitch or yaw when the centre of gravity is above or below them, as on the real LM.
- **FR-003**: Each jet gives 100 lbf; down-firing jets give 89.6 lbf while the descent stage is
  attached [SRC-27].
- **FR-004**: Jets read the computer's jet command once per step and fire for the whole step.
- **FR-005**: The two systems' propellants are separate parts of the vehicle mass, loaded at
  317 lb each for Apollo 11 [SRC-27]. A firing jet drains its own system; a dry system cannot fire;
  quantities never go below zero.
- **FR-006**: Each system's quantity is available in percent of its load.
- **FR-007**: Force models report the torque they apply about the centre of gravity. The descent
  engine reports its torque.
- **FR-008**: A rigid-body rotation turns the summed torque into angular acceleration with the
  Euler equations (diagonal inertia, gyroscopic coupling), the inertia following the computer's
  one-jet acceleration fits for the current mass, held within 6,773.6–15,300 kg [SRC-01; SRC-26].
- **FR-009**: Force models can be added together, their accelerations, torques and propellant
  flows summed, and each receiving the computer's commands every step.
- **FR-010**: Everything uses only exactly rounded arithmetic (+, −, ×, ÷, √) and comparisons, like
  the rest of the simulation (APS-41): a run stays bit-identical on every platform.
- **FR-011**: Nothing changes for the player: the application's default simulation still coasts.

### Key Entities

- **Jet**: number, name, system, quad, firing direction, position, thrust, channel bit.
- **Reaction control system**: the sixteen jets, which are firing, the two systems' quantities.
- **Vehicle masses**: now with one propellant mass per RCS system.
- **Inertia**: the three principal moments, a function of the vehicle mass.
- **Combined model**: several force models flown as one, with the rigid-body rotation and gravity.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every one of the computer's jet groups (±U, ±V, ±P, ±X), the produced torque and
  force point the way the flight software expects (checked for all sixteen jets).
- **SC-002**: The angular acceleration from one jet matches the flight software's own estimate,
  1JACC, within 0.1% across the descent mass range.
- **SC-003**: Propellant used by a jet over 10 s of firing matches thrust × time ÷ exhaust velocity
  within 0.1%.
- **SC-004**: A torque-free spin about two axes conserves rotational energy and angular momentum
  within 10⁻⁶ relative over 100 s.
- **SC-005**: Two runs with the same seed and commands are bit-identical on Linux, macOS and Windows
  (pinned values checked in CI).
- **SC-006**: All existing tests keep passing, and the application looks the same (screenshots
  identical).

## Assumptions

- **Specific impulse**: 290 s, constant, for steady and pulsed firing. The inventory has no LM RCS
  figure; this is a documented gap.
- **Firing resolution**: one 20 ms step. The real minimum impulse was shorter; the autopilot story
  may refine it.
- **Thrust**: nominal 100 lbf. Apollo 11's jets averaged 103 lbf in flight [SRC-27]; the nominal
  value is kept, as the computer assumed it.
- **Inertia**: principal axes aligned with the body axes; products of inertia and the rate of change
  of inertia neglected. Taken from the computer's fits until the LM-5 mass properties (SRC-17) are
  checked.
- **Quad height**: a placeholder, like the descent engine's centre-of-gravity layout.
- **Staging**: not modelled yet; the descent configuration applies throughout.
- **Jet cant, thermal effects, pressure decay, failures, isolation valves and the ascent propellant
  interconnect**: not modelled.
- **Hand controller**: reaches the jets through the computer's autopilot (APS-36); no direct
  hardware path is modelled here.
