# Feature Specification: Cross-pointer horizontal velocity indicator

**Feature Branch**: `aps-63-cross-pointer`

**Created**: 2026-12-15

**Status**: Draft

**Input**: Roadmap APS-63 (epic APS-60): "As a commander, I want the cross-pointer to show forward
and lateral velocity, so that I can null drift before touchdown."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The cross-pointer and its scales (Priority: P1)

The X-pointer indicator shows the LM's forward velocity on one pointer and its lateral velocity on
the other, crossing over a square face. The X-POINTER SCALE switch sets the full scale: 200 ft/s at
HI MULT, with the X10 placard lit, or 20 ft/s at LO MULT. Pointers pin at full scale. Read-outs give
both velocities in ft/s (SRC-10 §2.1).

**Why this priority**: nulling horizontal drift before touchdown is done on this instrument.

**Independent Test**: draw the instrument with given velocities on each scale and measure the
pointer positions.

**Acceptance Scenarios**:

1. **Given** 10 ft/s forward and −5 ft/s lateral on LO MULT, **Then** the forward pointer sits half
   way up and the lateral pointer a quarter of the way to the left.
2. **Given** the same on HI MULT, **Then** the pointers sit at a tenth of those deflections and the
   X10 placard is lit.
3. **Given** 300 ft/s forward, **Then** the forward pointer is pinned on both scales; the read-out
   still shows 300.

---

### User Story 2 - The source of the velocities (Priority: P1)

The MODE SEL switch picks the source, as for the altitude tapes: the landing radar (its forward and
lateral velocities, when its velocity trackers are locked), the computer, or the abort guidance
(not simulated). The computer computes the horizontal velocity on the landing frame's cross-range
and downrange axes, turns it by the outer gimbal angle into forward and lateral velocity, and sends
them every 250 ms, limited to ±199.9989 ft/s, from descent ignition while the switch is at PGNCS
(SRC-01 `LANDING_ANALOG_DISPLAYS.agc`).

**Why this priority**: without a source the instrument shows nothing.

**Independent Test**: run the computer with a known velocity and attitude and read its output;
select each source with given data.

**Acceptance Scenarios**:

1. **Given** the computer enabled and the LM moving 30 ft/s downrange with no yaw, **Then** its
   output is about 30 ft/s forward and 0 lateral; yawed 90°, about 0 forward and 30 ft/s lateral (in
   the direction the rotation gives).
2. **Given** a horizontal velocity of 250 ft/s, **Then** the computer's output is limited to
   199.9989 ft/s.
3. **Given** no burn lit, the switch away from PGNCS, AGS selected, or bad radar velocity data,
   **Then** the instrument shows OFF.

### Edge Cases

- Velocities far beyond the counter's range are limited, as the computer limits them.
- A very small instrument area: nothing is drawn outside it, no panic.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The computer MUST output the cross-pointer drive, forward and lateral velocity in
  counts of 0.5571 ft/s limited to ±359, on every 250 ms pass of the landing analog displays (same
  enabling as the altitude meter), computed as in R10; nothing otherwise.
- **FR-002**: The MODE SEL switch MUST select the radar's forward (Vza) and lateral (Vya) velocity
  when its velocity data are good, the computer's drive, or none for AGS.
- **FR-003**: The forward pointer MUST deflect up for forward velocity and the lateral pointer right
  for velocity to the right, in proportion to full scale, pinned beyond.
- **FR-004**: The X-POINTER SCALE switch MUST select 200 ft/s (HI MULT, X10 placard lit) or 20 ft/s
  (LO MULT) full scale.
- **FR-005**: Read-outs of both velocities, the scale and the source MUST accompany the face; no data
  MUST show an OFF flag.
- **FR-006**: Deterministic output; the instrument drawn within 8 ms at its size.

### Key Entities

- **Cross-pointer drive**: forward and lateral counts from the computer.
- **Cross-pointer reading**: forward and lateral velocity (ft/s), possibly absent, and its source.
- **X-POINTER SCALE switch**: HI MULT or LO MULT.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Pointer positions match the velocities to within one display pixel, pinned at full
  scale, on both scales.
- **SC-002**: The computer's forward and lateral velocities match the LM's to within one count when
  the LM is level.
- **SC-003**: Each switch position shows the data of its source, or OFF.
- **SC-004**: Drawn within 8 ms; existing snapshots and screenshots unchanged.

## Assumptions

- The cross-range axis comes from the LM's own orbit when the displays come on (the flight software
  used the command module's orbit, nearly the same plane during the descent).
- The computer drove the meter by increments through the radar error counters; the counter content
  is output directly.
- The face's markings, colours and the pointer layout follow the instrument's description, not a
  drawing (gap noted). Angles (rendezvous radar shaft and trunnion rates) are out of scope.
- The instrument is not yet in the cockpit (APS-72).
