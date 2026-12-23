# Feature Specification: Undocking and descent orbit insertion

**Feature Branch**: `aps-123-undock-doi`

**Created**: 2026-12-23

**Status**: Draft

**Input**: Roadmap story APS-123 (epic APS-120): "As a player, I want to undock Eagle from
Columbia and fly the DOI burn, so that the powered descent starts from the orbit I flew." Phase 04
of Apollo 11, today "coming soon", becomes flyable in the lunar module.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fly DOI behind the Moon (Priority: P1)

The player launches Apollo 11's phase 04. Eagle, docked to Columbia in lunar orbit, undocks at GET
100:12:00 ("The Eagle has wings"). Houston asks for P00 and Data, uplinks the LM's state vector and
reads up the DOI PAD (time of ignition 101:36:14.07, ΔV −75.8, 0, +9.8 ft/s, 30 seconds, an orbit
of 57.2 by 8.5 nautical miles) and the PDI PAD. Columbia flies its own separation burn at
100:39:52.9 and drifts away. Houston gives the "Go for DOI" at 101:17:53 and loses the signal at
101:28. The player loads the DOI PAD in P30 and flies P40 with the descent engine: the attitude,
the countdown, PRO at V99, the engine at 10% thrust, then 40% as the crew did, the residuals
trimmed. The orbit after cutoff is about 57 by 8 nautical miles.

**Why this priority**: it is the phase's purpose: DOI lowers the orbit for the powered descent.

**Independent Test**: launch phase 04, jump to the PAD, load it, fly P40 and read the orbit after
cutoff.

**Acceptance Scenarios**:

1. **Given** phase 04 launched, **When** it starts, **Then** the clock reads 100:12:00 or just
   before, Eagle is docked on the mission report's undocking state and undocks at 100:12:00.
2. **Given** the DOI PAD loaded in P30, **When** the player flies P40 and the burn ends, **Then**
   the orbit is within 5 n.mi. on the apolune and 2 n.mi. on the perilune of the PAD's
   57.2 × 8.5 n.mi.
3. **Given** the time between the loss of signal at 101:28 and the acquisition at 102:16, **When**
   events happen, **Then** CAPCOM says nothing and the log marks the loss and the acquisition.
4. **Given** either computer (simplified or Luminary099), **When** DOI is flown, **Then** the
   result is the same within the tolerance.

---

### User Story 2 - Coast to the powered descent (Priority: P2)

After DOI the player presses `j` to the acquisition of signal, then to the phase's end at
102:23:05, ten minutes before PDI, where phase 05 starts. The debrief compares the DOI burn with
the mission report (30.0 s, 76.4 ft/s) and the state reached with phase 05's starting state.

**Why this priority**: it joins the phase to the powered descent; needs DOI first.

**Independent Test**: fly DOI, jump to the end, read the debrief.

**Acceptance Scenarios**:

1. **Given** DOI flown, **When** the player jumps to the end, **Then** the phase ends at 102:23:05
   and the debrief opens.
2. **Given** a DOI flown as the PAD says, **When** the phase ends, **Then** the position is within
   2 km and the velocity within 2 m/s of phase 05's starting state, and the debrief shows both
   differences.
3. **Given** DOI not flown, **When** the time passes 10 minutes after its time of ignition,
   **Then** the phase ends with "No DOI".

---

### User Story 3 - Guidance and the other spacecraft (Priority: P3)

The NEXT line guides each step (P00 and Data, P30, P40, the throttle, the trim, the jumps), the log
shows CAPCOM's calls at Apollo 11's times, and Columbia is shown as the other spacecraft, its
distance growing after its separation burn. Save, resume and replay work as in the other phases.

**Why this priority**: comfort and fidelity on top of a playable phase.

**Independent Test**: follow only the NEXT line from the start to the end; save and resume halfway.

**Acceptance Scenarios**:

1. **Given** any moment of the phase, **When** an action is expected, **Then** the NEXT line names
   it with its exact keys.
2. **Given** the separation burn done, **When** the player looks at Columbia's distance, **Then**
   it grows as the spacecraft drift apart.
3. **Given** a flight saved after DOI, **When** it is resumed, **Then** it continues from the same
   state and time.

---

### Edge Cases

- The player jumps before DOI's countdown: the jumps stop 15 minutes before the time of ignition;
  none jumps past an unflown DOI.
- The player never raises the throttle to 40%: the burn takes longer and the orbit still results
  from the ΔV flown; the debrief shows the firing time against Apollo 11's.
- The player flies DOI badly enough to put the perilune below the surface: the phase ends on an
  impact warning with the outcome "Impact".
- The player keeps the default (simplified) computer or chooses Luminary099: both follow the same
  DSKY flow as their real counterparts.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 04 of Apollo 11 MUST be selectable and flyable in the lunar module, shown as
  "LM · P30 P40" on the mission select screen.
- **FR-002**: The phase MUST start docked, on the mission report's undocking state at 100:12:00,
  and undock at that time; Columbia MUST then be simulated as the other spacecraft.
- **FR-003**: CAPCOM MUST read up the DOI PAD and the PDI PAD at Apollo 11's times, after the LM
  state vector uplink; the DOI PAD's ΔV MUST be solved on the simulation's own orbit near
  Apollo 11's, so that the PAD's orbit is reached.
- **FR-004**: Columbia MUST fly its separation burn at 100:39:52.9 (1.4 ft/s), "Go for separation"
  being called at 100:33:47.
- **FR-005**: Both computers MUST support loading the DOI PAD in P30 and flying it in P40 with the
  descent engine, the throttle at 10% and then raised by the player to 40%, and showing the
  residuals.
- **FR-006**: The signal MUST be lost from 101:28 to 102:16, CAPCOM silent between, the log saying
  so.
- **FR-007**: `j` MUST jump to the PAD read-up, to 15 minutes before DOI's time of ignition, and,
  after DOI, to the acquisition of signal and to the phase's end; never past an unflown DOI.
- **FR-008**: The phase MUST end at 102:23:05, or on an impact, or 10 minutes after DOI's time of
  ignition without DOI ("No DOI"); the debrief MUST show the burn and the orbit against the
  mission report and the end state against phase 05's start.
- **FR-009**: The NEXT line, save, resume and replay MUST cover the phase as in the other phases.

### Key Entities

- **DOI plan**: the time of ignition, Apollo 11's PAD (ΔV, attitude, burn time, orbit) and the
  burn as flown (table 7-V).
- **Outcome**: descent orbit (apolune, perilune, distance to phase 05's start), No DOI, Impact.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A player following the NEXT line flies the whole phase on either computer and ends
  within 5 n.mi. (apolune) and 2 n.mi. (perilune) of the DOI PAD's orbit.
- **SC-002**: The DOI firing time is within 5 seconds of Apollo 11's 30.0 s when the throttle is
  raised as the crew did.
- **SC-003**: The end state is within 2 km and 2 m/s of phase 05's starting state.
- **SC-004**: With the jumps, the phase takes under 15 minutes of play.
- **SC-005**: Every CAPCOM call of the phase comes within 5 seconds of its Apollo 11 time.

## Assumptions

- The LM's platform is aligned (the P52 before DOI is not flown), as Houston saw it.
- The CSM's separation burn is scripted; Collins's landmark tracking and rescue PADs are left out.
- The AGS, the rendezvous radar and VHF ranging checks, the LM activation before undocking and
  the mascons are out of scope.
- Phase 05 keeps its own start; this phase reports how close it ends to it.
- The ground's DOI solve keeps Apollo 11's ΔV direction and solves its magnitude, as phases 02
  and 03 do.
