# Feature Specification: LGC navigation: IMU readings and state vector

**Feature Branch**: `aps-109-lgc-navigation`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-109 (epic APS-30): "As the guidance computer, I want to know my attitude and
to keep my state vector from the IMU, so that the landing programs can guide."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Attitude from the gimbal angles (Priority: P1)

The computer turns the three CDU angles into the transformation from the vehicle's body axes to
the stable member, as the flight software does with the sines and cosines of the CDU angles
(CDUTRIG, `*NBSM*`), so that the autopilot and the guidance know where the vehicle points.

**Why this priority**: the autopilot (APS-110) and the thrust direction of the landing programs
need it.

**Independent Test**: feed gimbal angles and compare the transformation with the attitude that
produced them.

**Acceptance Scenarios**:

1. **Given** zero gimbal angles, **When** the computer steps, **Then** the transformation is the
   identity.
2. **Given** the gimbal angles of an attitude, **When** the computer steps, **Then** each body
   axis it computes lies within the CDU resolution of the true one: 1.5 counts, half a count
   on each of the three angles.
3. **Given** new gimbal angles each step, **When** the computer steps, **Then** the
   transformation follows them every step.

---

### User Story 2 - State vector kept from the accelerometers (Priority: P1)

A state vector (position, velocity, epoch) is loaded, as by an uplink from the ground. From then
on the computer brings it forward every 2 seconds of its clock, as SERVICER does: it sums the
accelerometer pulses of the last 2 seconds into a velocity change and applies the average-G
integration with the Moon's central gravity field.

**Why this priority**: every landing program reads position and velocity from the state vector.

**Independent Test**: load a state vector, step the computer with known pulses, and compare the
result with the average-G equations; fly it alongside the simulation and compare with the truth.

**Acceptance Scenarios**:

1. **Given** no state vector, **When** the computer steps, **Then** it does not navigate and
   reports no state vector.
2. **Given** a state vector at the current time and no pulses, **When** 2 seconds pass, **Then**
   the state vector is propagated once by gravity alone and its epoch advances by 2 seconds.
3. **Given** pulses during the 2 seconds, **When** the cycle runs, **Then** the velocity change
   is the pulse count times 1 cm/s and enters the average-G equations.
4. **Given** a state vector at an earlier epoch, **When** the computer steps, **Then** it is
   brought forward in 2-second coasting cycles to the present.
5. **Given** a state vector at a later epoch, **When** the computer steps, **Then** it waits
   until its clock reaches that epoch.
6. **Given** the true state loaded into the computer flying in the simulation, **When** it coasts
   and then burns the descent engine, **Then** its state vector stays close to the truth.

---

### User Story 3 - Deterministic sine and cosine (Priority: P2)

The sine and cosine the computer needs give the same bits on every platform, like the arctangent
of APS-108.

**Independent Test**: compare against the platform over many angles; pin bits.

**Acceptance Scenarios**:

1. **Given** angles over several turns, **When** sine and cosine are computed, **Then** they
   match the platform within 1e-15.
2. **Given** a fixed set of angles, **When** computed on any platform, **Then** the bits are the
   pinned ones.

### Edge Cases

- The state vector is replaced mid-flight: the new one is used from its epoch, accumulated
  pulses are dropped.
- Pulses arriving with no state vector loaded are discarded.
- A position at the Moon's centre has no defined gravity direction: the gravity is taken as zero.
- Gimbal lock is not modelled (APS-108).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The computer MUST compute the body-to-stable-member transformation from the CDU
  angles every step, as the inverse of the flight software's Y-Z-X order.
- **FR-002**: A state vector (position and velocity in stable-member axes, epoch on the computer
  clock) MUST be loadable and readable.
- **FR-003**: While a state vector is loaded, the computer MUST sum the accelerometer pulses and
  run a navigation cycle each time its clock reaches the epoch plus 2 seconds.
- **FR-004**: A cycle MUST apply the average-G equations of CALCRVG with the pulses times 1 cm/s
  as velocity change: r1 = r0 + Δt (v0 + (Δv + g0 Δt)/2), v1 = v0 + Δv + Δt (g0 + g1)/2, with
  g1 the gravity at r1.
- **FR-005**: The gravity MUST be the Moon's central field with μ = 4.902778e12 m³/s², without an
  oblateness term (CALCGRAV, lunar case).
- **FR-006**: An earlier epoch MUST be brought forward by successive 2-second cycles, the
  accumulated pulses going to the first; a later epoch MUST wait.
- **FR-007**: Without a state vector the computer MUST discard pulses and not navigate.
- **FR-008**: Sine and cosine MUST use only exactly rounded operations and match the platform
  within 1e-15.
- **FR-009**: Nothing visible MUST change for the player.

### Key Entities

- **State vector**: position (m), velocity (m/s), epoch (computer clock).
- **Navigation**: the state vector if loaded, the gravity at its position, the pulses summed
  since the last cycle, the body-to-stable-member transformation.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the true state loaded, 60 s of coasting then 60 s of descent-engine burn in the
  simulation keep the computer's position within 10 m and velocity within 0.1 m/s of the truth.
- **SC-002**: A pure coast of 10 minutes in lunar orbit stays within 100 m of the truth.
- **SC-003**: The transformation reproduces the attitude within 1.5 CDU counts (half a count on
  each angle), over 1,000 attitudes.
- **SC-004**: Sine and cosine match the platform within 1e-15; values are pinned bit for bit on
  three operating systems.
- **SC-005**: All existing tests and screenshots are unchanged.

## Assumptions

- REFSMMAT is the identity: the stable member is the reference frame and the simulation frame
  (APS-108).
- Coasting also uses average-G; the flight software's conic (Encke) integration between burns is
  not modelled.
- The state vector is loaded through a computer interface (as by uplink); no DSKY verb yet.
- The landing-site radius and the guidance displays come with P63 (APS-34).
