# Feature Specification: Descent propulsion system model

**Feature Branch**: `aps-42-dps-model`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-42 (epic APS-40, depends on APS-41 and APS-7): "As a player, I want the
descent engine to behave like the real DPS, so that fuel management is a real challenge."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The engine throttles like the real DPS (Priority: P1)

The guidance computer (or later the crew) commands the descent engine on and asks for a thrust
level. The engine runs only where the real one could: from 10% to 65% of its rated 10,500 lbf, or
at the fixed throttle point (FTP), 92.5% of rated [SRC-13 pp. 7, 9]. A request above 65% sends the
throttle to the FTP; a request below 10% holds it at 10%. The thrust does not jump: it follows the
request after the engine's response lag and at the throttle's rate of travel, as the flight
software assumed [SRC-01 THROTTLE_CONTROL_ROUTINES, CONTROLLED_CONSTANTS]. An OFF command stops it.

**Why this priority**: thrust is what lands (or crashes) the LM; every later flight story needs it.

**Independent Test**: command the engine on at various levels and read the thrust over time.

**Acceptance Scenarios**:

1. **Given** the engine off, **When** ON is commanded at 40%, **Then** after the response lag the
   thrust rises at the throttle rate and settles at 40% of 10,500 lbf.
2. **Given** the engine running, **When** 80% is requested, **Then** the thrust settles at the FTP,
   92.5% of rated (43.2 kN); **When** 5% is requested, **Then** it settles at 10%.
3. **Given** the engine running, **When** OFF is commanded, **Then** the thrust falls to zero and
   no more propellant is used.
4. **Given** no on/off command, **When** steps pass, **Then** the engine stays as it was.

---

### User Story 2 - Propellant runs out like on Apollo 11 (Priority: P1)

Burning propellant lightens the vehicle. The flow is the thrust divided by the engine's exhaust
velocity, split between fuel and oxidizer at the ratio Apollo 11 actually used. The engine starts
with LM-5's load (6,975 lb fuel, 11,209 lb oxidizer) [SRC-08 p. 9-32]. Fuel and oxidizer quantities
and the four tank gauges (0–95%) can be read at any time. When any tank falls below 5.6%, the
low-level light comes on and stays on [SRC-13 pp. 6, 29]. When fuel or oxidizer is gone, the engine
starves and the thrust drops to zero.

**Why this priority**: fuel management is the challenge the story promises.

**Independent Test**: burn at the FTP from a full load and watch quantities, gauges, the light and
the end of thrust.

**Acceptance Scenarios**:

1. **Given** a full load, **When** the engine burns at the FTP, **Then** the vehicle mass falls by
   the thrust over the exhaust velocity each second (about 14.6 kg/s) and fuel and oxidizer fall in
   the mixture ratio of use (about 1.59).
2. **Given** a full load, **Then** each gauge reads 95% (the gauging range tops out there).
3. **Given** a burn at the FTP from a full load, **When** about 529 s have passed, **Then** the
   low-level light comes on (fuel tanks below 5.6%), and stays on even if the reading rises again.
4. **Given** a burn at the FTP from a full load, **When** about 561 s have passed, **Then** the fuel
   is gone, the thrust is zero and the remaining oxidizer is no longer used.

---

### User Story 3 - The engine trims through the centre of gravity (Priority: P2)

The engine bell tilts on two gimbal axes, up to ±6° each, at 0.2°/s [SRC-13 p. 7; SRC-25 p. GN-3],
driven by the computer's trim commands. The thrust then points along the tilted bell. As
propellant burns, the centre of gravity moves; the gimbal trim follows it so the thrust line goes
through the centre of gravity [SRC-11 §2.1.1.3.6]. Until the computer's own autopilot exists, a
stand-in trim loop does this; it can be turned off so the computer's trim commands drive the gimbal.
The engine's torque about the centre of gravity is available for the attitude story.

**Why this priority**: it keeps the descent stable; its effect on rotation arrives with APS-43.

**Independent Test**: offset the centre of gravity and watch the gimbal move toward it and stop.

**Acceptance Scenarios**:

1. **Given** a trim command in one direction, **When** 10 s pass, **Then** the bell has moved 2° on
   that axis; **When** the command lasts long enough, **Then** it stops at 6°.
2. **Given** the stand-in trim on and the centre of gravity off the engine axis, **When** the engine
   burns, **Then** the gimbal moves toward the line through the centre of gravity and the torque
   about it shrinks toward zero.
3. **Given** the stand-in trim off, **When** the computer sends no trim command, **Then** the gimbal
   does not move.

### Edge Cases

- ON and a thrust request arrive in the same step: the throttle starts from zero toward the request.
- A request inside the non-operating region (65–92.5%): the throttle goes to the FTP.
- A request changed during the response lag: the latest request reached at that time wins.
- The light latches: slosh or a later reading above 5.6% does not turn it off [SRC-13 p. 29].
- Propellant empties within a step: masses never go below zero (APS-41) and the thrust stops.
- A gimbal target beyond ±6°: the gimbal stops at the limit.
- Determinism: the model uses no trigonometry and draws no random numbers; runs stay bit-identical.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The engine MUST latch ON and OFF commands and keep its state without a command.
- **FR-002**: The thrust request MUST map to the operating range: below 10% → 10%, 10–65% as
  requested, above 65% → the FTP (92.5%), of a rated 10,500 lbf.
- **FR-003**: The thrust MUST reach the request after a 0.2 s response lag, moving at the
  throttle rate of the flight software (32 increments per centisecond, 0.0797959872 increments per
  newton, about 40.1 kN/s).
- **FR-004**: The propellant flow MUST be the thrust divided by the exhaust velocity the flight
  software uses (2,955.89 m/s), split at the mixture ratio of use on Apollo 11 (10,690 / 6,724).
- **FR-005**: The model MUST expose fuel and oxidizer quantities, the four tank percentages
  relative to the Apollo 11 load, and gauge readings capped at 95%.
- **FR-006**: The low-level light MUST come on when any tank falls below 5.6% and stay on.
- **FR-007**: With no fuel or no oxidizer left, the engine MUST produce no thrust and no flow.
- **FR-008**: The thrust MUST act along the body +X axis tilted by the two gimbal angles.
- **FR-009**: The gimbal MUST move at 0.2°/s on each axis in response to trim drives, within ±6°.
- **FR-010**: A stand-in trim loop, on by default and switchable off, MUST drive the gimbal toward
  the line through the centre of gravity; off, the computer's trim drives move it.
- **FR-011**: The centre of gravity MUST be the mass-weighted position of the dry mass and the
  propellants; the engine's torque about it MUST be exposed.
- **FR-012**: The engine MUST read the computer's commands once per step, outside the integrator
  stages, and use no trigonometry nor randomness, so runs stay bit-identical (APS-41).

### Key Entities

- **Descent engine**: on/off state, requested and actual thrust, response-lag queue, gimbal angles,
  trim mode, low-level latch, loaded fuel and oxidizer.
- **Propellant quantities**: fuel, oxidizer, four tank percentages and gauge readings.
- **Mass layout**: body positions of the dry mass and each propellant, for the centre of gravity.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At the FTP the thrust is 43.2 kN (±0.1%) and the flow 14.6 kg/s (±0.1%).
- **SC-002**: From a full load at the FTP, the low-level light comes on 529 s (±1 s) after the
  thrust settles, and the fuel runs out at 561 s (±1 s).
- **SC-003**: From off to a 40% request, the thrust is still zero 0.2 s after the ON and settles
  within the next 0.5 s.
- **SC-004**: After 10 s of trim drive the gimbal has moved 2° (±0.05°); it never exceeds 6°.
- **SC-005**: With the stand-in trim, the thrust line passes within 0.01° of the centre of gravity
  after it has settled.
- **SC-006**: The simulator looks and behaves the same for the player (no screen changes), and runs
  remain bit-identical (golden test).

## Assumptions

- Thrust and flow: the rated thrust and the FTP come from the engine report [SRC-13]; the flow uses
  the flight software's exhaust velocity (about 301 s specific impulse), slightly below the 305 s
  requirement of the report, because it reflects what the guidance assumed in flight [SRC-01].
  The specific impulse is taken as constant over the throttle range (simplification).
- The response lag is modelled as a pure 0.2 s delay, then a rate-limited travel; start-up and
  shutdown transients are not modelled.
- Tank capacity is taken as the Apollo 11 load, so a full tank reads above the 95% gauge range.
  The two tanks of each propellant are identical and fed in parallel, so they hold the same amount
  (the Apollo 11 oxidizer imbalance from slosh and attitude [SRC-13 p. 29] is not modelled).
- The centre-of-gravity positions of the parts are placeholders until the LM-5 mass properties are
  checked [SRC-17, gap]; the propellants sit on the engine axis (tanks in symmetric pairs).
- The gimbal angles are held as their tangents, so the thrust direction needs no trigonometry; the
  0.2°/s rate is applied to the angle exactly through its tangent.
- The sign convention between the computer's trim bits and the gimbal direction is a simplification
  to be checked against the flight software when the autopilot is built.
- The engine torque does not rotate the vehicle yet: inertia arrives with APS-43.
- The application keeps the coast model; nothing changes on screen until the landing programs
  (APS-34) and the propulsion panel (APS-60 epic).
- Out of scope: manual throttle (TTCA), the abort stage, helium pressurisation, the ascent engine.
