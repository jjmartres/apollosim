# Feature Specification: AGC I/O channels and DSKY wiring

**Feature Branch**: `aps-84-dsky-wiring`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-84 (epic APS-80): "As a player, I want the emulated AGC to drive the same
DSKY widget, so that the real software can be operated from the keyboard." Acceptance: channel
10 relay words update the display model; channel 11/13 drive lights; keystrokes raise KEYRUPT
through channel 15; Luminary099 boots, and V35 (lamp test) and V16N36 work interactively.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Operate Luminary099 from the DSKY (Priority: P1)

A player keys verbs and nouns into the emulated computer and reads its answers on the same DSKY
model the simplified computer uses.

**Independent Test**: Luminary099 boots; V05N09 shows the cold-start alarm 1107 and RSET clears
PROG; V35 lights every segment and lamp, then ends; V16N36 shows the computer's clock counting.

**Acceptance Scenarios**:

1. **Given** the emulated computer, **When** the program writes channel 10, **Then** the digits,
   signs and warning lamps follow the relay rows.
2. **Given** a key press, **When** the computer runs, **Then** the keycode is on channel 15 with
   KEYRUPT1, or PRO holds channel 32 bit 14 for a quarter of a second.
3. **Given** channels 11 and 13 and an alarm's GOJAM, **Then** COMP ACTY, UPLINK ACTY, TEMP,
   KEY REL, OPR ERR, the VERB/NOUN flash, the lamp test and RESTART follow them.

### Edge Cases

- A sign set by both its + and − rows shows +; an unknown digit code is blank; RSET puts the
  RESTART light out through its own wire.

## Requirements *(mandatory)*

- **FR-001**: The emulator MUST implement the `Agc` interface so the application can drive it.
- **FR-002**: Mission time MUST map to memory cycles (11.71875 µs each).

## Success Criteria *(mandatory)*

- **SC-001**: V35 and V16N36 give the expected display in the tests.

## Assumptions

- Spacecraft interfaces (IMU, radar, engines) come in APS-86; choosing the emulator in the
  application comes in APS-87.
