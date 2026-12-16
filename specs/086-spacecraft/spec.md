# Feature Specification: Spacecraft interfaces for the emulator

**Feature Branch**: `aps-86-spacecraft`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-86 (epic APS-80): "As a developer, I want the emulator connected to the
IMU, landing radar, engines and RCS of the simulation, so that Luminary099 can fly the LM."
Acceptance: CDU angle counters, PIPA counts, radar counters, throttle and gimbal commands, and RCS
jet channels are mapped to the simulation; cycle stealing from the rendezvous radar CDUs can be
enabled to reproduce the Apollo 11 alarms.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The simulation's LM talks to the emulated computer (Priority: P1)

**Independent Test**: with a small idle rope, each sensor reaches its counter or channel, and each
output channel or counter becomes the matching command.

**Acceptance Scenarios**:

1. **Given** gimbal angles and accelerometer pulses, **Then** CDUX–CDUZ and PIPAX–PIPAZ count to
   them, CDU pulses at most 6,400 a second per axis.
2. **Given** a radar read started on channel 13, **Then** 90 ms later RNRAD holds the selected
   velocity or altitude in radar counts and RADARUPT is requested.
3. **Given** crew switches and clicks, **Then** channels 30, 31 and 16 show them (30–33 inverted),
   and a hand controller read counts the deflection.
4. **Given** ENGINE ON/OFF, THRUST, trim, LR position, jet, needle, ALTM and X-pointer outputs,
   **Then** `Commands` carries them.
5. **Given** the rendezvous radar CDU jitter enabled, **Then** CDUT and CDUS steal 12,800 cycles a
   second.

### Edge Cases

- ENGINE OFF resets the throttle to its minimum; the landing analog displays read `None` with MODE
  SEL away from PGNCS; needles centre when the error counters are disabled.

## Requirements *(mandatory)*

- **FR-001**: Every field of `Sensors` and `Commands` MUST be wired to the channel bits or counters
  the flight software uses.
- **FR-002**: The jitter MUST be switchable at run time.

## Success Criteria *(mandatory)*

- **SC-001**: One test per interface passes, and Luminary099 still boots and passes its
  self-check with the wiring in place.

## Assumptions

- Output counters are emptied at once rather than counted down; IMU coarse alignment, gyro
  torquing, the rendezvous radar itself and CDU zeroing are not wired. Flying the descent comes in
  APS-87.
