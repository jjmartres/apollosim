# Feature Specification: Apollo 11 powered descent scenario

**Feature Branch**: `aps-72-apollo11-descent`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-72 (epic APS-70): "As a player, I want to fly the Apollo 11 descent from PDI
to touchdown, so that I can live the real landing." Acceptance: the initial state matches the
Apollo 11 PDI state vector and masses from the sources; with no input, the simplified AGC lands
within 1 km of the nominal target; difficulty options: alarms on/off, landing site boulder field,
fuel margin. The crew's controls, not yet bound to keys (proposal APS-111), are folded in: without
them the descent cannot be flown by hand.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fly the descent from the mission select screen (Priority: P1)

Launching "05 Powered descent" starts the flight ten minutes before powered descent initiation
(GET 102:23:05), the computer already in P63, on the Apollo 11 orbit. The cockpit comes alive:

- the commander's window shows the Moon, the sky and, later, the landing site, the LM's shadow and
  the blowing dust;
- the DSKY is the flight computer's;
- the FDAI, the ALT/ALT RATE tapes, the cross-pointer and the propulsion panel show the vehicle;
- the mission log lists the events and the CAPCOM call-outs;
- the header shows the program and the ground elapsed time (GET).

The player answers the computer's requests (PRO at V99 to ignite, PRO at the flashing V06N64) and
the computer flies the descent to touchdown, or the player takes over.

**Why this priority**: it is the story.

**Independent Test**: launch, answer PRO twice, run at ×10: the LM lands, the log shows ignition,
P64, P65 and contact, with CAPCOM's call-outs.

**Acceptance Scenarios**:

1. **Given** the launch, **Then** the GET reads 102:23:05, the DSKY shows P63 and the LM is at the
   sourced PDI orbit, about 10 minutes before ignition.
2. **Given** only PRO answers to the computer's requests, **When** the run reaches touchdown,
   **Then** the LM rests within 1 km of the nominal target, upright.
3. **Given** the flight, **When** Esc is pressed, **Then** the mission select screen comes back; a
   new launch starts afresh.

---

### User Story 2 - The initial state is Apollo 11's (Priority: P1)

The state at PDI is the mission report's best estimate: 49,376 ft above the landing site, 5,564.9
ft/s, flight-path angle 0.03°, at the ground range between 1.037°N 39.371°E and the LM target
0.691°N 23.72°E [SRC-08 tables 5-III, 7-II, 5-IV]. The masses are the LM-5 loads [SRC-08 tables
B-1, 9-XIII to 9-XV], the descent propellant less what descent orbit insertion used (30 s,
76.4 ft/s, table 7-V).

**Independent Test**: build the scenario, coast to the PDI time, compare.

**Acceptance Scenarios**:

1. **Given** the scenario coasted 600 s, **Then** altitude, speed, flight-path angle and range to
   the target match the sources to 100 ft, 1 ft/s, 0.05° and 1 km.
2. **Given** the scenario, **Then** the total mass matches table B-1 less the DOI propellant, to
   1 lb.

---

### User Story 3 - Difficulty options (Priority: P2)

On the select screen, with 05 chosen, `a` toggles the Apollo 11 alarms (the computer carries the
descent load and the rendezvous radar steals its time: keying V16N68 overloads it, as on Apollo 11),
`b` toggles the boulder fields around the site and West crater, `f` cycles the fuel margin (Apollo
11 load, tight −300 lb, very tight −600 lb). The briefing shows the choices; `--apollo11-alarms`
turns the alarms on from the start.

**Acceptance Scenarios**:

1. **Given** alarms on, **When** V16N68 is keyed during P63, **Then** a 1202 lights PROG within
   seconds and CAPCOM answers.
2. **Given** boulders off, **Then** the ground has no boulders; on, the Apollo 11 boulder fields.
3. **Given** the very tight margin, **Then** the descent propellant is 600 lb less.

---

### User Story 4 - The crew's controls (Priority: P1)

The keys of the window focus fly the LM:

| Key | Control |
| --- | --- |
| `a` | Mode control AUTO ⇄ ATT HOLD |
| `[` / `]` | Rate-of-descent switch: one DESCENT− / DESCENT+ click |
| arrows | Hand controller clicks: pitch (↑↓), roll (←→) — LPD redesignation in P64, attitude otherwise |
| `,` / `.` | Hand controller yaw clicks |
| `m` | MODE SEL: LDG RADAR → PGNCS → AGS |
| `x` | X-POINTER SCALE HI ⇄ LO |
| `o` | PRPLNT QTY MON: DES 1 → DES 2 → OFF |
| `A` / `S` | ABORT / ABORT STAGE |

**Acceptance Scenarios**:

1. **Given** P64, **When** → is pressed five times, **Then** the site moves right (the LPD
   redesignation) and the log shows nothing wrong.
2. **Given** P65, **When** `a` then `[` is pressed, **Then** P66 starts (ATT HOLD and a ROD click,
   as in Luminary) and each `]` slows the descent by 1 ft/s.

### Edge Cases

- Pause and warp work as before; the flight is deterministic for a given seed and input.
- The computer's restarts (alarms) do not stop the flight.
- Fuel exhausted: the engine stops; the LM falls; touchdown assesses the landing.
- The compact layout shows the window or the DSKY, as today.
- Terminal resizing mid-flight keeps the flight.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Launching 05 MUST start the Apollo 11 descent at GET 102:23:05, P63 selected.
- **FR-002**: The initial state MUST come from SRC-08 as stated in User Story 2, derived values
  documented.
- **FR-003**: The cockpit MUST show the live window, DSKY, FDAI, tapes, cross-pointer, propulsion
  panel and mission log with CAPCOM during the flight; the header shows the program and the GET.
- **FR-004**: DSKY keys MUST go to the flight computer.
- **FR-005**: The crew's controls MUST be bound as in User Story 4, listed in the help and
  `--help`.
- **FR-006**: The three difficulty options MUST be chosen on the select screen and applied at
  launch.
- **FR-007**: With only PRO answers, the computer MUST land within 1 km of the target.
- **FR-008**: Esc MUST return from the flight to the select screen.
- **FR-009**: The cockpit opened directly (tests) MUST keep its pre-flight behaviour.

### Key Entities

- **Flight**: the simulated world, the computer, the event log, CAPCOM and the crew's controls.
- **Options**: alarms, boulders, fuel margin.

## Success Criteria *(mandatory)*

- **SC-001**: A player reaches touchdown from launch with two key presses (PRO, PRO).
- **SC-002**: The no-input landing is within 1 km of the target in every option combination.
- **SC-003**: PDI conditions match the sources to the tolerances of User Story 2.
- **SC-004**: A frame of the flying cockpit renders within the 8 ms budget at 160×48 in release.

## Assumptions

- The Moon does not rotate in the simulation (APS-41): the space-fixed velocity is used as is.
- The crew's mass is not in table B-1 (the LM is weighed unmanned): not added (gap noted).
- RCS propellant used before PDI is not reported: both systems full (gap noted).
- The landing radar is on from the start (it was switched on at 102:20:53, table 5-I).
- The hand controller is driven by clicks only: a terminal reports no key releases, so a held
  deflection cannot be told from repeated presses.
