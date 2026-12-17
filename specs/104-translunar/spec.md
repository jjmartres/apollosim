# Feature Specification: Translunar injection and midcourse corrections

**Feature Branch**: `aps-104-translunar`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Roadmap APS-104 (epic APS-100, depends on APS-114, ADR 0003): "As a player, I want to
leave Earth orbit and correct my way to the Moon, so that I fly the cruise." Acceptance: the
S-IVB's TLI burn is watched, external ΔV corrections are flown with P30/P40, and the trajectory
reaches lunar orbit insertion within the sources' tolerances.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Watch the S-IVB send us to the Moon (Priority: P1)

The player launches phase 02 of Apollo 11. It starts at 2:34:00 GET in the Earth parking orbit,
with Columbia and Eagle docked on top of the S-IVB. At 2:44:16 the S-IVB relights and flies the
translunar injection by itself, as its Instrument Unit did. The crew watches:

- the DSKY's inertial velocity, altitude rate and altitude (V16N62), rising toward the PAD's
  35,575 ft/s;
- the EMS ΔV counter, set to the PAD's 10,435.6 ft/s and counting down.

CAPCOM gives the Go and confirms the cutoff.

**Why this priority**: it is the phase's first and defining event.

**Independent Test**: start the phase and let the burn run with no input. The cutoff state must
match Apollo 11's.

**Acceptance Scenarios**:

1. **Given** the phase started, **When** GET reaches 2:44:16.2, **Then** the S-IVB ignites, and
   after about 347 s it cuts off near 173 n.mi., 35,567 ft/s and a 6.91° flight path, as in
   SRC-08 table 7-II.
2. **Given** the burn under way, **When** the crew keys V16N62, **Then** VI, H-dot and H count
   up. The EMS ΔV counter counts down from 10,435.6 to near zero at cutoff.

---

### User Story 2 - Fly the midcourse corrections with P30/P40 (Priority: P1)

After TLI the docked spacecraft coasts toward the Moon. The player jumps from event to event, and
the ground uplinks the state vector at each jump. Before each burn CAPCOM reads up a maneuver
PAD:

- the evasive burn at 4:40:01;
- the midcourse correction at 26:44:58.

For each burn the crew:

1. keys P30 and loads the PAD's TIG (N33) and ΔV in local vertical axes (N81);
2. keys P40, which turns the spacecraft to the burn attitude;
3. answers the flashing V99 with PRO at TIG − 5 s.

The SPS then burns until the computer cuts it off.

**Why this priority**: this is the crew's work in the cruise. Without it the trajectory misses
the Moon.

**Independent Test**: with a scripted crew, each burn's ΔV is within 2 ft/s of its PAD, and the
residuals (N85) are small.

**Acceptance Scenarios**:

1. **Given** the PAD loaded in P30, **When** P40 runs and the crew proceeds at V99, **Then** the
   SPS burns and the computer cuts it off with the velocity to be gained near zero.
2. **Given** both burns flown, **When** the phase reaches 75:49:50 (LOI ignition), **Then** the
   predicted pericynthion is within 50–75 n.mi. of the Moon. Apollo 11's was 61.5 n.mi.
3. **Given** no burn flown, **When** the phase ends, **Then** the outcome is "Off course".

---

### User Story 3 - The cockpit and the debrief (Priority: P2)

The cruise shows the command module's cockpit:

- the DSKY with the CM's ten lamps;
- the FDAI;
- the window, with the Earth falling away and the Moon growing;
- the SPS propellant and engine;
- the EMS ΔV counter;
- the event log with Bruce McCandless' calls.

The debrief charts the distances from the Earth and the Moon. It lists the burns beside
Apollo 11's, compares the pericynthion with 61.5 n.mi. at 75:53:35, and scores the cruise.

**Independent Test**: render the cockpit and the debrief for a flown cruise.

**Acceptance Scenarios**:

1. **Given** the cruise, **When** the screen is drawn, **Then** the DSKY, the FDAI, the window,
   the SPS panel, the EMS counter and the log are shown.
2. **Given** the end of the phase, **When** the debrief opens, **Then** the burns table, the
   distance charts, the pericynthion and the score are shown.

---

### User Story 4 - Either computer (Priority: P2)

`c` chooses between the simplified command module computer and Comanche055, the flown program,
on the emulator. Both fly the cruise.

**Independent Test**: a full-flight test with each computer reaches the Moon on course.

**Acceptance Scenarios**:

1. **Given** Comanche055, **When** the scripted crew flies P30/P40 for both burns, **Then** the
   pericynthion is within 50–75 n.mi.

### Edge Cases

- **PRO not pressed** at V99: the SPS does not ignite. The burn is missed, and the trajectory
  stays as it was.
- **Jump requested during a burn or within 15 minutes of an event**: it is refused.
- **Trajectory hits the Moon or re-enters the Earth's atmosphere** before LOI: the phase ends
  "Off course".
- **Save, resume and replay** across a jump give the same state, to the bit.
- **Apollo 12 and Apollo 14**: phase 02 stays "coming soon".

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 02 MUST be flyable for Apollo 11. It starts at 2:34:00 GET in the parking
  orbit, the stack coasted back from SRC-08 table 7-II's TLI ignition state.
- **FR-002**: The S-IVB MUST fly TLI at 2:44:16.2 with its own guidance and cut off at the PAD's
  inertial velocity. The cutoff MUST be within 0.5° of flight path and 30 ft/s of table 7-II.
- **FR-003**: After TLI the spacecraft MUST become the docked CSM and LM, with SRC-08 table B-1's
  masses. Transposition, docking and extraction are not flown.
- **FR-004**: The world MUST move the spacecraft under the gravity of the Earth, the Moon and the
  Sun. The Moon and the Sun come from analytical ephemerides, accurate to 0.1°.
- **FR-005**: A jump MUST advance the coast to 15 minutes before the next event. The ground then
  uplinks the state vector to the computer. Jumps are refused during a burn or near an event.
- **FR-006**: The ground MUST read up a maneuver PAD for the evasive burn and for MCC-2:
  - the TIG and ΔV direction from SRC-41;
  - the ΔV magnitude solved so that the pericynthion matches SRC-08 table 7-III (180.8 and
    61.5 n.mi.).
- **FR-007**: Both computers MUST provide:
  - P30, with N33 and N81 loadable;
  - P40, with the attitude maneuver, the V06N40 countdown, V99 at TIG − 5 s, SPS ignition on
    PRO, steering along the velocity to be gained, cutoff, and V16N85;
  - P47 (thrust monitor, N83);
  - N62 (VI, H-dot, H).
- **FR-008**: The SPS MUST give 20,500 lbf from a 63.8 lb/s flow (SRC-02), gimballed by the
  computer's TVC commands. The SM RCS MUST turn and translate the spacecraft.
- **FR-009**: The phase MUST end at 75:49:50.4, or earlier on impact. The outcome is "On course"
  when the predicted pericynthion is within 50–75 n.mi., otherwise "Off course".
- **FR-010**: The cockpit MUST show:
  - the CM DSKY's ten lamps;
  - the FDAI;
  - the window with the Earth and the Moon;
  - the SPS panel;
  - the EMS ΔV counter;
  - the event log with CAPCOM's calls (SRC-41).
- **FR-011**: The debrief MUST chart the distances from the Earth and the Moon, list the burns
  against Apollo 11's, give the pericynthion, and score the cruise.
- **FR-012**: Saved flights MUST record the phase. Resume and replay MUST be exact.
- **FR-013**: The deviation from the roadmap MUST be recorded: no P15 in Comanche055, so the TLI
  is watched in P00/V16N62 with the EMS.

### Key Entities

- **Cruise world**: the Earth, the Moon and the Sun; the spacecraft's state; the GET.
- **Spacecraft**: the S-IVB stack until cutoff, then the docked CSM and LM, with the SPS and the
  SM RCS.
- **Maneuver PAD**: purpose, TIG, ΔV in local vertical axes, ΔVT, burn time.
- **Burn record**: name, TIG, ΔV flown, residuals.
- **Outcome**: On course or Off course, with the pericynthion and its time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With no input, the TLI cutoff is within 0.5° of flight path and 30 ft/s of
  Apollo 11's.
- **SC-002**: With the scripted crew, each computer flies both burns within 2 ft/s of their PADs
  and arrives with a pericynthion within 50–75 n.mi.
- **SC-003**: Flying the whole phase with jumps takes under 15 minutes of real time.
- **SC-004**: The ephemerides agree with reference positions to within 0.1°.

## Assumptions

- The S-IVB's thrust and the stack's mass at TLI are placeholders, fitted to SRC-08's 10,441 ft/s
  in 347.3 s. So are the SM RCS geometry and the TVC servo.
- The ground's targeting uses the simulation's own model, so the PADs are consistent with the
  simulated trajectory, not copied from Apollo 11's numbers.
- MCC-1, -3 and -4 were cancelled on Apollo 11 and are not offered.
