# Feature Specification: Propulsion, caution & warning and event log

**Feature Branch**: `aps-64-propulsion-log`

**Created**: 2026-12-15

**Status**: Draft

**Input**: Roadmap APS-64 (epic APS-60): "As a commander, I want propellant gauges, caution lights
and a timeline of events, so that I am aware of the vehicle state."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Propulsion gauges and the DES QTY light (Priority: P1)

The propulsion panel shows the descent propellant on the FUEL and OXIDIZER quantity indicators for
the tank set the PRPLNT QTY MON switch selects (DES 1 or DES 2; OFF blanks the readouts), readable
from 95% down (SRC-10 §2.3.3.2.1); the THRUST indicator's commanded (CMD) and actual (ENG) thrust;
the RCS A and B quantities, each the combined fuel and oxidizer left in that system (SRC-10
§2.4.3.3); and the DES QTY warning light, lit when any descent tank is down to 5.6% (about 116 s
at hover thrust), without the master alarm.

**Why this priority**: propellant is the landing's hard limit; the Apollo 11 crew landed with the
DES QTY light on.

**Independent Test**: build the panel from given propellant, thrust and RCS values and read the
gauges and the light.

**Acceptance Scenarios**:

1. **Given** tank set 1 at 40% fuel and 41% oxidizer, set 2 at 39% and 40%, **Then** DES 1 shows
   40/41 and DES 2 shows 39/40; OFF shows no readings.
2. **Given** full tanks, **Then** the gauges read 95%.
3. **Given** a commanded thrust of 60% and an actual of 58%, **Then** CMD reads 60 and ENG 58.
4. **Given** RCS A at half its load and B full, **Then** A reads 50% and B 100%.
5. **Given** the low-level latch, **Then** the DES QTY light is lit.

---

### User Story 2 - The event log (Priority: P1)

Every significant change is logged once, with its mission elapsed time: program changes, DSKY
lights coming on and going off (the PROG light is a program alarm), the descent engine starting
and stopping, the DES QTY light, lunar contact. The log is shown as a timeline, alarms and the
DES QTY light in the alarm colour, other caution lights as cautions, contact as good news.

**Why this priority**: the crew and the player need to know what happened and when.

**Independent Test**: feed a sequence of observations and read the log.

**Acceptance Scenarios**:

1. **Given** the program going from 00 to 63 at 102:33:05, **Then** one entry "P63" at 102:33:05.
2. **Given** the PROG light coming on, then off two seconds later, **Then** two entries, the first
   an alarm.
3. **Given** the same observation repeated, **Then** nothing new is logged.
4. **Given** more than 256 events, **Then** the oldest are dropped.

### Edge Cases

- A blank PROG display (no program) is not a program change.
- Tank levels above 95% read 95%; RCS quantities are held within 0–100%.
- A very small panel area: nothing is drawn outside it, no panic.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: FUEL and OXIDIZER gauges MUST show the levels of the tank set selected by the PRPLNT
  QTY MON switch, topped at 95%; OFF MUST blank them.
- **FR-002**: THRUST MUST show the commanded and the actual thrust in percent of rated thrust.
- **FR-003**: RCS A and B MUST show each system's propellant in percent of its load (0–100%).
- **FR-004**: The DES QTY warning light MUST follow the low-level detector (5.6% in any tank).
- **FR-005**: The event log MUST record program changes, DSKY light changes, engine start and stop,
  DES QTY and lunar contact once each, with their mission elapsed time, keeping the last 256.
- **FR-006**: The log MUST be displayable as a timeline with a time, a text and a tone per entry.
- **FR-007**: Deterministic output; the panel drawn within 8 ms at its size.

### Key Entities

- **Propulsion reading**: fuel and oxidizer of the selected set (or none), switch position,
  commanded and actual thrust, RCS A and B, DES QTY light.
- **Observation**: what the log watches at one instant.
- **Event**: mission elapsed time and what changed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Gauges match the simulation's values to the displayed precision.
- **SC-002**: The DES QTY light comes on at 5.6% in any tank.
- **SC-003**: Each change appears exactly once in the log, with its time to the second.
- **SC-004**: Drawn within 8 ms; existing snapshots and screenshots unchanged.

## Assumptions

- The PQGS is taken as powered whenever the panel is shown; its 1.3% uncertainty is not modelled.
- The CMD scale shows the computer's thrust command (the 10% bias of manual throttle sharing is
  out of scope); the ENG scale the engine's thrust.
- The RCS quantity is the true propellant fraction (the helium pressure-temperature measurement is
  not modelled).
- Other caution and warning lights (and the master alarm) wait for the systems they watch; only
  the DES QTY light and the DSKY lights are covered.
- The panel and the log are not yet in the cockpit (APS-72).
