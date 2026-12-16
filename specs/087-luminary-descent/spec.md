# Feature Specification: Fly the descent with Luminary099

**Feature Branch**: `aps-87-luminary-descent`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-87 (epic APS-80): "As a player, I want to select "Luminary099" as the
computer and fly the full descent, so that I am flying with the real flight software."
Acceptance: a setting selects the simplified AGC or the emulator, per scenario; P63 → P64 → P66 →
P68 run from the original code, with a successful landing; program alarms 1201/1202 occur when
cycle stealing is enabled.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose the computer (Priority: P1)

**Independent Test**: on the mission select screen, `c` switches the computer between the
simplified one and Luminary099; the flight launched (and its saved copy) uses the one chosen.

**Acceptance Scenarios**:

1. **Given** the mission select screen, **When** `c` is pressed, **Then** the computer option reads
   Luminary099, and the flight launched is flown by the emulator.
2. **Given** a flight saved before this story, **When** it is read, **Then** it flies with the
   simplified computer.

### User Story 2 - Luminary099 lands the LM (Priority: P1)

**Independent Test**: a test crew answers the computer as the Apollo 11 crew did and flies P66 with
the hand controller: P63, P64, P65, P66 and P68 run, and the landing is nominal.

**Acceptance Scenarios**:

1. **Given** the descent with Luminary099, **When** the crew answers N61, V50N25, V50N18 and V99,
   **Then** the engine ignites at PDI and P63 flies the braking phase (N63).
2. **Given** P64 then P65, **When** the crew selects ATT HOLD and clicks the ROD switch, **Then** P66
   starts and the LM lands; V37E68E then shows P68's N43.

### User Story 3 - The Apollo 11 alarms (Priority: P2)

**Independent Test**: with the alarms on, V16N68 keyed in P63 raises 1202 within two minutes; the
computer recovers and flies on.

### Edge Cases

- The simulated Moon does not rotate while Luminary's does: the landing site and the rotation vector
  are adapted while a landing program runs, so the guidance flies to the simulation's site.
- Keys pressed together reach the program one at a time.

## Requirements *(mandatory)*

- **FR-001**: The computer MUST be an option of the scenario, saved with the flight.
- **FR-002**: Luminary099 MUST start from the Apollo 11 erasable load and the simulation's state.
- **FR-003**: The descent programs MUST run from the original code, unmodified.
- **FR-004**: The alarms option MUST switch the rendezvous radar's cycle stealing on.

## Success Criteria *(mandatory)*

- **SC-001**: The nominal Luminary099 flight lands (outcome nominal) within 2 km of the target with
  no alarm and no restart.
- **SC-002**: With cycle stealing, 1202 occurs within 2 minutes of V16N68.

## Assumptions

- The IMU compensation is left out of the load (the simulated IMU is perfect); fine alignment is
  skipped. The target landing time is PDI + 12:35.
- The landing site marker in the commander's window and the redesignation display come from the
  simplified computer only.
