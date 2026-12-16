# Feature Specification: AGC counters, timers and alarms

**Feature Branch**: `aps-83-counters`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-83 (epic APS-80): "As a developer, I want erasable/fixed memory banking,
the TIME1–TIME6 counters, counter instructions and interrupts, so that the Executive and
Waitlist run." Acceptance: erasable and fixed banks, superbank switching; counter increments
(PINC, MINC, DINC, SHINC…) steal cycles as on the hardware; interrupt vectors and priorities are
implemented, including RUPT locks.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The flight software keeps time (Priority: P1)

A developer starts the emulated computer on the Luminary099 rope; its clocks count, the
waitlist, the DSKY/IMU cycle and the DAP idler run on their interrupts, and nothing restarts it.

**Independent Test**: ten simulated seconds of Luminary099: T5RUPT 100 times, T4RUPT about every
120 ms, T3RUPT at least once, TIME1 = 1000, no restart.

**Acceptance Scenarios**:

1. **Given** the computer running, **When** time passes, **Then** TIME1 and TIME3 count every
   10 ms, TIME5 and TIME4 5 and 7.5 ms out of phase, TIME6 every 1/1600 s while enabled, and the
   scaler shows on channels 3 and 4.
2. **Given** a counter pulse (PINC, MINC, PCDU, MCDU, DINC, SHINC, SHANC), **When** the next
   step runs, **Then** it updates the counter in one stolen memory cycle, and an overflow carries
   into TIME2 or requests its interrupt.

### User Story 2 - The hardware alarms restart a sick program (Priority: P2)

**Independent Test**: programs that loop on transfers, never transfer, stay in an interrupt,
take none, or ignore NEWJOB are restarted by the matching alarm.

**Acceptance Scenarios**:

1. **Given** a program caught by the TC trap, the rupt lock or the night watchman, **When** its
   window closes, **Then** the computer GOJAMs to 4000, the alarm's bit is set in channel 77, the
   output channels are cleared and the RESTART light is lit.

### Edge Cases

- PINC of −0 gives +1; DINC of ±0 emits ZOUT (T6RUPT on TIME6, which then disables itself);
  writing channel 77 resets it; peeking at NEWJOB from outside does not feed the night watchman.

## Requirements *(mandatory)*

- **FR-001**: The scaler MUST time the timers and the alarm windows.
- **FR-002**: Counter sequences MUST steal one memory cycle each, before the next instruction.
- **FR-003**: The TC trap, rupt lock and night watchman MUST restart the computer as GOJAM does.
- **FR-004**: Where the manual is silent, the CPU MUST behave as the Virtual AGC engine.

## Success Criteria *(mandatory)*

- **SC-001**: Luminary099 runs 1,000 simulated seconds with no restart.
- **SC-002**: Each sequence, timer phase and alarm has a test; emulator coverage above 95%.

## Assumptions

- The alarm windows follow the Virtual AGC engine (SRC-31), modelled from the schematics.
- Parity alarms and standby are out of scope; the I/O side (DSKY, spacecraft) comes in APS-84
  and APS-86.
