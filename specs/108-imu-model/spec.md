# Feature Specification: Inertial measurement unit model

**Feature Branch**: `aps-108-imu-model`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap story APS-108 (epic APS-40, depends on APS-41, APS-44): "As the guidance
computer, I want gimbal angles and accelerometer pulses from the IMU, so that I can navigate like
the real one." Split out of APS-34 (P63) as a prerequisite, with APS-109 (LGC navigation) and
APS-110 (LGC autopilot); the roadmap gains the three stories in this change.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The computer reads the gimbal angles (Priority: P1)

The LM's inertial measurement unit holds a stable member fixed in space. Three gimbals (outer,
inner, middle) let the vehicle turn around it; their angles, read by the CDUs, tell the computer
the vehicle's attitude. The flight software goes from the stable member to the vehicle by turning
about Y by the inner gimbal angle, then about Z by the middle gimbal angle, then about X by the
outer gimbal angle [SRC-01 POWERED_FLIGHT_SUBROUTINES, AX*SR*T: "order Y Z X"].

For the descent the stable member is aligned to the landing site [the landing REFSMMAT]: its axes
are the simulation frame of APS-44 (X through the landing site, Z downrange, Y cross-range).

Each CDU counts in steps of 2⁻¹⁵ revolution, about 0.011° [SRC-01, two's complement CDU angles;
SRC-11 §2.1]. The angles reach the computer rounded to the nearest count, between −180° and +180°.

**Why this priority**: without its attitude, the computer cannot point the thrust, transform the
accelerometer readings or display anything about orientation.

**Independent Test**: set attitudes built from known gimbal angles and read the angles back.

**Acceptance Scenarios**:

1. **Given** the vehicle aligned with the stable member, **Then** all three angles are zero.
2. **Given** an attitude made by turning 30° about Y, then 20° about Z, then −45° about X,
   **Then** the inner, middle and outer angles read 30°, 20° and −45°, within one count.
3. **Given** any attitude away from gimbal lock, **Then** turning the stable member by the angles
   read, in the flight software's order, gives back the attitude within one count.
4. **Given** the same attitude on any platform, **Then** the angles are bit-identical.

---

### User Story 2 - The accelerometers count the thrust (Priority: P1)

Three pulse-integrating accelerometers (PIPAs) on the stable member count the velocity change
caused by every force except gravity, which they cannot feel, in pulses of 1 cm/s [SRC-01
SERVICER: "ABDELV = CM/SEC*2(-14)"; ADR 0001]. Each step the computer receives the whole number of
pulses on each axis; the fraction left over counts toward the next step, so nothing is lost over a
burn.

**Why this priority**: navigation in powered flight is built on these counts (APS-109).

**Independent Test**: fly a known thrust, with and without gravity, and compare the pulses with
the velocity change.

**Acceptance Scenarios**:

1. **Given** a vehicle in free fall around the Moon (no thrust), **Then** no pulses come in.
2. **Given** a constant thrust acceleration along X for 10 s, **Then** the pulses on X add up to
   the velocity gained, in cm/s, within one pulse, whether or not gravity acts.
3. **Given** an acceleration that gives a fraction of a pulse per step, **Then** pulses arrive on
   the steps where the carried fractions add up to a whole pulse, and none is lost.
4. **Given** a negative acceleration, **Then** the pulses are negative.

---

### User Story 3 - The simulation hands the IMU readings to the computer (Priority: P2)

Each step, the simulation measures the gimbal angles and the pulses and gives them to the
computer with the rest of its sensor data. Force models say which gravity they apply, so that the
accelerometers can leave it out.

**Why this priority**: the plumbing that lets the navigation story (APS-109) use the IMU.

**Independent Test**: step a simulation with a recording computer and inspect the IMU data.

**Acceptance Scenarios**:

1. **Given** an LM burning its descent engine around the Moon, **When** the simulation steps,
   **Then** the computer receives pulses that add up to the velocity gained from thrust, and the
   gimbal angles of the attitude.
2. **Given** the same seed and inputs, **Then** two runs give bit-identical IMU data.
3. **Given** the application's default simulation, **Then** the angles are zero and no pulses
   come in: nothing changes for the player.

### Edge Cases

- **Gimbal lock**: with the middle gimbal near ±90°, the outer and inner angles are not unique.
  The computer avoids it; the model still returns angles (a valid pair), without a lock warning.
- **±180°**: angles wrap into the range −180° to +180°.
- **Massive pulse counts**: a whole step's pulses always fit the counters.
- **A model without gravity**: nothing is subtracted.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The gimbal angles are those that turn the stable member into the vehicle attitude by
  inner (about Y), then middle (about Z), then outer (about X) [SRC-01].
- **FR-002**: The stable member is fixed and aligned with the simulation frame.
- **FR-003**: The angles are rounded to the nearest CDU count (2⁻¹⁵ revolution) and lie in
  (−180°, +180°].
- **FR-004**: The accelerometers measure the velocity change over each step minus the velocity
  change due to gravity, in stable-member axes, in whole pulses of 1 cm/s per axis; the fraction
  is carried to the next step.
- **FR-005**: Force models tell the gravity they apply; none by default, the Moon's for the gravity
  wrapper, passed on by wrappers and added by model pairs.
- **FR-006**: The simulation fills the IMU part of the computer's sensor data every step.
- **FR-007**: Angles and pulses use only exactly rounded arithmetic: bit-identical on every
  platform. The arctangent used is shared with the computer for its later use.
- **FR-008**: Nothing changes for the player.
- **FR-009**: The roadmap gains APS-108, APS-109 and APS-110, and APS-34 depends on them.

### Key Entities

- **IMU**: the stable member (aligned with the simulation frame), the pulse fractions carried
  between steps.
- **IMU reading**: three gimbal angles, three pulse counts (the computer interface's existing
  fields).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For 1,000 attitudes away from gimbal lock, the angles read rebuild the attitude
  within one CDU count (0.011°).
- **SC-002**: Over a 60 s burn, the pulses add up to the non-gravitational velocity gained within
  one pulse (1 cm/s) per axis.
- **SC-003**: The shared arctangent matches the platform's within 10⁻¹⁵ rad over its whole range.
- **SC-004**: IMU data are bit-identical between runs and on Linux, macOS and Windows (pinned
  values checked in CI).
- **SC-005**: All existing tests keep passing, and the application looks the same (screenshots
  identical).

## Assumptions

- **Perfect IMU**: no drift, bias, scale-factor error or misalignment; the alignment (P52/P57) is
  exact. Error models can come later.
- **Gravity over a step**: taken as the average of its values at the start and the end of the step
  (error far below a pulse).
- **Gimbal lock and the NO ATT light**: not modelled.
- **CDU dynamics**: the angles are read instantly; no CDU lag or slew limits.
- **Stable member**: aligned once for the descent; no realignment.
