# Feature Specification: Altitude and altitude-rate tapes

**Feature Branch**: `aps-62-tapes`

**Created**: 2026-12-15

**Status**: Draft

**Input**: Roadmap APS-62 (epic APS-60): "As a commander, I want moving altitude and altitude-rate
tapes, so that I can follow the descent at a glance."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Moving tapes (Priority: P1)

The ALT and ALT RATE indicators show altitude and altitude rate on two vertical tapes that move
past a fixed index, with the value also read out in numbers (SRC-10 §2.1; SRC-16 p. 14: two
10-foot tapes, altitude up to 400 nmi, altitude rate ±700 ft/s). The graduations get finer as the
LM gets lower, so the tape stays readable from orbit down to touchdown.

**Why this priority**: altitude and sink rate are what the commander watches through the whole
descent.

**Independent Test**: draw the instrument at a series of altitudes and rates and compare the tapes
and read-outs.

**Acceptance Scenarios**:

1. **Given** an altitude that changes by a quarter of a graduation, **Then** the tape moves by a
   quarter of the graduation spacing (to within a display pixel), without a jump.
2. **Given** altitudes of 40,000 ft, 5,000 ft and 100 ft, **Then** the graduation step gets finer
   from one to the next; above 99,999 ft the tape is graduated in nautical miles.
3. **Given** an altitude rate of −900 ft/s, **Then** the rate tape is pinned at −700 ft/s while the
   read-out still shows the value.

---

### User Story 2 - The source switch (Priority: P1)

The MODE SEL switch picks where the tapes take their data: the landing radar (LDG RADAR), the
computer (PGNCS) or the abort guidance (AGS). With the radar, the tapes show the radar's altitude
and its altitude rate along the antenna X axis (Vxa) whenever its data are good. With the
computer, they show what the computer sends to the meter: the computer computes both but sends one
at a time, altitude rate then altitude, every 250 ms, and only from P63 ignition while the switch
is at PGNCS (SRC-01 `LANDING_ANALOG_DISPLAYS.agc` R10). The abort guidance is not simulated.

**Why this priority**: comparing radar and computer altitude is a crew check during the descent.

**Independent Test**: run the computer through a descent with the switch at PGNCS and read its
meter output; select each source with given radar and computer data.

**Acceptance Scenarios**:

1. **Given** the switch at PGNCS and the burn lit, **Then** the computer's meter output gives the
   computed altitude to within 2.345 ft plus the change over half a second, and the altitude rate
   to within 0.5 ft/s.
2. **Given** no burn lit, or the switch away from PGNCS, **Then** the computer sends nothing.
3. **Given** the switch at LDG RADAR with good radar data, **Then** the tapes show the radar values;
   with bad data (or AGS selected), the tapes show an OFF flag.

### Edge Cases

- Altitude below zero from the computer is shown as zero (the computer never sends a negative
  altitude).
- Altitude beyond 400 nmi is held at the end of the tape.
- A very small instrument area: nothing is drawn outside it, no panic.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The computer MUST read the MODE SEL at PGNCS input and, from ignition of the
  descent burn while the switch is there, output the altitude meter drive: altitude in counts of
  2.345 ft (never negative) and altitude rate in counts of 0.5 ft/s, refreshed alternately every
  250 ms (rate first); the altitude is extrapolated from the last navigation update with the
  computed rate. Otherwise it outputs nothing.
- **FR-002**: The MODE SEL switch MUST select the reading: the radar's slant altitude and Vxa when
  their data are good, the computer's meter drive, or none for AGS.
- **FR-003**: Each tape MUST move continuously with its value, at half-cell resolution, past a fixed
  index.
- **FR-004**: The altitude graduation step MUST change with altitude, in feet up to 99,999 ft and in
  nautical miles above; the rate step MUST change with the rate.
- **FR-005**: The altitude tape MUST end at 400 nmi; the rate tape MUST pin at ±700 ft/s.
- **FR-006**: Numeric read-outs of both values and the selected source MUST accompany the tapes; a
  tape with no data MUST show an OFF flag.
- **FR-007**: Deterministic output; the instrument drawn within 8 ms at its size; the existing
  design-system tape unchanged.

### Key Entities

- **Altitude meter drive**: altitude and altitude-rate counts from the computer.
- **Tape reading**: altitude (ft) and altitude rate (ft/s), each possibly absent, and its source.
- **MODE SEL switch**: LDG RADAR, PGNCS or AGS.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A change of a fraction of a graduation moves the tape by that fraction of the spacing,
  to within one display pixel.
- **SC-002**: At least three different altitude graduation steps are seen between 40,000 ft and
  touchdown.
- **SC-003**: Each switch position shows the data of its source, or OFF.
- **SC-004**: Drawn within 8 ms; existing snapshots and screenshots unchanged.

## Assumptions

- The graduation ladder (steps and band limits) is a design choice: the real tape's markings and
  scale changes are not documented in the sources at hand (gap noted).
- The radar's altitude is its slant range along the altimeter beam, as the radar model gives it.
- The computer's altitude rate is the one from the last navigation update (the flight software
  recomputed it from the accelerometers every pass); the extrapolation of altitude between
  navigation updates is kept.
- The RNG/ALT MON switch is taken at ALT/ALT RT; range and range rate (rendezvous radar) are out of
  scope. AGS is not simulated (gap).
- The instrument is not yet in the cockpit (APS-72).
