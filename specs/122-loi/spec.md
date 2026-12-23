# Feature Specification: Lunar orbit insertion

**Feature Branch**: `aps-122-loi`

**Created**: 2026-12-23

**Status**: Draft

**Input**: Roadmap story APS-122 (epic APS-120): "As a player, I want to fly LOI-1 and LOI-2
behind the Moon, so that Columbia and Eagle reach lunar orbit." Phase 03 of Apollo 11, today
"coming soon", becomes flyable in the command module, like phase 02.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fly LOI-1 behind the Moon (Priority: P1)

The player launches Apollo 11's phase 03. Columbia and Eagle, docked, are 15 minutes from the
Moon at GET 075:35:00. CAPCOM's LOI-1 PAD, read up three hours earlier, is on the MANEUVER PAD
panel (time of ignition 075:49:49.65, ΔV −2889.7, −394.4, −68.6 ft/s, about six minutes of SPS).
The NEXT line says to load it in P30. At 075:41:23 Houston loses the signal as the spacecraft
goes behind the Moon; the log says so and CAPCOM is silent. The player flies P40: the attitude,
the countdown, PRO at V99 and a six-minute retrograde burn. After cutoff the residuals and the
orbit (about 169.7 by 60.0 nautical miles) show; at 076:15:29 Houston acquires the signal and
CAPCOM speaks again.

**Why this priority**: it is the phase's purpose: without LOI-1 there is no lunar orbit.

**Independent Test**: launch phase 03, load the PAD, fly P40 and read the orbit after cutoff.

**Acceptance Scenarios**:

1. **Given** phase 03 launched, **When** it starts, **Then** the clock reads 075:35:00, the LOI-1
   PAD is shown and the spacecraft is on Apollo 11's approach to the Moon.
2. **Given** the PAD loaded in P30, **When** the player flies P40 and the burn ends, **Then** the
   orbit about the Moon is within 5 n.mi. of 169.7 × 60.0 n.mi. (SRC-08 table 7-V).
3. **Given** the time between 075:41:23 and 076:15:29, **When** events happen, **Then** CAPCOM
   says nothing and the log marks the loss and the acquisition of signal.
4. **Given** either computer (simplified or Comanche055), **When** LOI-1 is flown, **Then** the
   result is the same within the tolerance.

---

### User Story 2 - Circularise with LOI-2 (Priority: P2)

After LOI-1 the player presses `j`: the flight jumps to 078:58:58 where CAPCOM reads up the LOI-2
PAD (time of ignition 080:11:36.03, ΔV −140.8, 0, −74.3 ft/s, 17 seconds), the ground having
uplinked a fresh state vector. The player loads it in P30 and flies P40. The orbit becomes about
66.1 by 54.5 nautical miles. The phase then ends and the debrief compares both burns and orbits
with the mission report.

**Why this priority**: completes the phase as flown; needs LOI-1 first.

**Independent Test**: fly LOI-1, jump, fly LOI-2, read the orbit and the debrief.

**Acceptance Scenarios**:

1. **Given** LOI-1 flown, **When** the player presses `j`, **Then** the clock jumps to the LOI-2
   PAD's read-up and the PAD is shown.
2. **Given** the LOI-2 PAD loaded and flown, **When** the burn ends, **Then** the orbit is within
   5 n.mi. of 66.1 × 54.5 n.mi.
3. **Given** LOI-2 flown, **When** the phase ends, **Then** the debrief lists both burns (ΔV,
   firing time) and both orbits beside Apollo 11's.

---

### User Story 3 - Guided like the other phases (Priority: P3)

The phase has the same comforts as phase 02: NEXT hints that name the keys at each step, save,
resume and replay, the debrief, the help, and the mission select lists phase 03 as flyable
("CM · P30 P40").

**Why this priority**: consistency; the phase is playable without it but less fun.

**Independent Test**: a scripted crew follows the hints through both burns; a saved flight
resumes where it was.

**Acceptance Scenarios**:

1. **Given** any step of the phase, **When** the hint is read, **Then** it names the key the
   scripted crew presses next.
2. **Given** a flight saved mid-phase, **When** it is resumed, **Then** it continues identically.

### Edge Cases

- The player never burns: the spacecraft swings past the Moon on its free-return path; the phase
  ends at its end time with an "LOI not performed" outcome.
- The player burns too long or too short: the debrief shows the orbit reached (or an impact if
  the perilune is below the surface; the phase ends then).
- The player presses `j` before LOI-1: it jumps only to events the phase allows (no jump past an
  unflown burn's ignition).
- A burn starts late: the computer ignites at once, as in phase 02.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 03 of Apollo 11 MUST be launchable from the mission select screen, on the
  simplified computer by default and on Comanche055 with `c`.
- **FR-002**: The phase MUST start at 075:35:00 GET, docked, on a trajectory that reaches table
  7-II's LOI ignition state (Moon: 1.57°S 169.58°W, 86.7 n.mi., 8,250.0 ft/s, −9.99°, heading
  −62.80°) at 075:49:50.4.
- **FR-003**: The LOI-1 PAD MUST be available at the start and the LOI-2 PAD from 078:58:58, with
  Apollo 11's values (SRC-07), their ΔV solved by the ground on the simulation's own
  trajectory, near Apollo 11's direction, so that the PAD's orbit is reached.
- **FR-004**: Both computers MUST navigate about the Moon: P30's local vertical axes and the
  apolune and perilune they show are relative to the Moon.
- **FR-005**: Houston MUST be out of contact from 075:41:23 to 076:15:29 (no CAPCOM call); the log
  MUST mark the loss and the acquisition of signal.
- **FR-006**: `j` MUST jump from after LOI-1 to the LOI-2 PAD's read-up, with a fresh state vector
  uplink, and MUST NOT jump past an unflown burn.
- **FR-007**: The phase MUST end after LOI-2 at 080:35:00, past the next acquisition of signal, or earlier on an impact; the debrief
  MUST show the burns and the orbits against SRC-08 tables 7-II and 7-V.
- **FR-008**: The phase MUST support save, resume, replay, NEXT hints and the help, like phase 02.
- **FR-009**: The mission select, README, website and CHANGELOG MUST present phase 03 as flyable.

### Key Entities

- **LOI PAD**: name, read-up time, time of ignition, ΔV in local vertical axes, weight, the orbit
  it aims at, Apollo 11's flown ΔV and firing time.
- **Lunar orbit**: apolune and perilune above the Moon's mean radius, n.mi.
- **Contact window**: the times of loss and acquisition of signal.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Following the PADs, the orbit after LOI-1 is within 5 n.mi. of 169.7 × 60.0 n.mi.
  and after LOI-2 within 5 n.mi. of 66.1 × 54.5 n.mi., on both computers.
- **SC-002**: The LOI-1 firing time is within 15 s of Apollo 11's 357.5 s and LOI-2's within 3 s
  of 16.8 s.
- **SC-003**: A scripted crew completes the phase following only the NEXT hints.
- **SC-004**: The phase plays in under 10 minutes of real time with time acceleration and jumps.

## Assumptions

- Apollo 11's PAD weights (62,710 lb for LOI-1) and the LM's 33,294.5 lb give the masses; the SPS
  propellant is the load less the evasive burn and MCC-2.
- The Moon's body-fixed frame is approximated with its prime meridian toward the mean Earth and
  its pole along its orbit's normal (librations neglected) to place table 7-II's state.
- The Moon is a point mass (no mascons); the Earth and the Sun pull as third bodies, as in phase
  02.
- The landing-site REFSMMAT is approximated by the platform orientation the phase starts with.
- Out of scope: the TEI contingency PADs, the P52 in lunar orbit, landmark tracking, the TV pass,
  the SPS bank-A detail beyond the log.
