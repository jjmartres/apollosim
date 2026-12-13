# Feature Specification: Agc trait and I/O contract

**Feature Branch**: `aps-31-agc-trait`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-31 (epic APS-30, depends on APS-4 and APS-21): "As a developer, I want
a single interface between the computer and the rest of the simulator, so that implementations can
be swapped."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - One interface for any computer (Priority: P1)

A developer writing the simplified Lunar Guidance Computer (APS-30) or the cycle-level emulator
(APS-80) implements one interface. The interface carries everything the real LGC exchanged with
the LM:

- the DSKY: keys in, display out;
- the inertial measurement unit: gimbal angles, accelerometer counts;
- the landing radar: altitude, velocity, data-good flags;
- the crew's switches and controllers: abort, throttle mode, guidance control, mode control,
  rate-of-descent switch, hand-controller clicks;
- the engine and jet commands: descent engine on/off, throttle, gimbal trim, RCS jets;
- the passage of time.

Nothing else in the simulator needs to know which computer is fitted.

**Why this priority**: every later story of the epic (executive, verbs and nouns, P63–P68) and
the flight-dynamics epic plug into this seam. Without it, the two computers could not be swapped
(constitution principle II).

**Independent Test**: a test drives a computer only through the interface (keys, time steps with
sensor data) and reads back its display and commands. The same test code accepts any
implementation, including one chosen at run time.

**Acceptance Scenarios**:

1. **Given** a computer behind the interface, **When** the simulator hands it a key, **Then** the
   key reaches the computer as the same channel-15 keycode (or PRO discrete) as on the real DSKY.
2. **Given** a computer behind the interface, **When** the simulator advances it by one step with
   sensor data, **Then** the computer returns the engine and jet commands for that step.
3. **Given** two different implementations, **When** the simulator holds either one, **Then** it
   compiles and runs unchanged.

---

### User Story 2 - A stand-in computer for tests (Priority: P1)

A developer testing the terminal front-end or the simulation uses a stand-in computer. They can
set what it displays and what commands it returns, and afterwards check every key and step it
received, in order.

**Why this priority**: the front-end and the flight dynamics must be testable before a real
computer exists, and afterwards without depending on its behaviour.

**Independent Test**: set a display on the stand-in, run the application, and check the screen
shows it. Press keys and check the stand-in recorded them.

**Acceptance Scenarios**:

1. **Given** a stand-in showing VERB 16 NOUN 36, **When** the cockpit is drawn, **Then** the DSKY
   panel shows VERB 16 NOUN 36.
2. **Given** a stand-in, **When** the player keys V16N36 ENTR, **Then** the stand-in has recorded
   the seven keycodes in order.
3. **Given** a stand-in told to return "engine on, throttle 10%", **When** it is stepped, **Then**
   it returns exactly those commands and records the step with its sensor data.

---

### User Story 3 - The application runs on the interface (Priority: P2)

The running application holds a computer through the interface:

- keypad presses go to it;
- every 20 ms simulation step advances it;
- the DSKY panel shows its display.

Until the simplified computer exists, the application fits the stand-in, showing program 00
(the idle program P00).

**Why this priority**: it proves the seam end to end. APS-33 and later then only change which
computer is fitted.

**Independent Test**: run the application and key something. The DSKY still shows PROG 00, and
the application's tests check that keys and steps reach the computer.

**Acceptance Scenarios**:

1. **Given** the application at ×1 for 1 s of mission time, **When** it runs, **Then** the
   computer has been stepped 50 times, each with a 20 ms step.
2. **Given** the clock is paused, **When** time passes, **Then** the computer is not stepped.

---

### User Story 4 - The design is recorded (Priority: P2)

An architecture decision record explains the interface and the choices behind it:

- units versus hardware counts;
- which channels each signal comes from;
- how the emulator will map it.

**Why this priority**: the emulator (APS-80) will be written much later, against this record.

**Independent Test**: the record exists, is listed in the decision index and cites its sources.

### Edge Cases

- **Several keys in one frame**: they reach the computer in the order pressed.
- **Long frames**: a stall caught up in several steps gives one call per 20 ms step, never one
  large step.
- **No radar data**: altitude and velocity are present but flagged "not good". The computer must
  not use them.
- **Several hand-controller or ROD clicks in one step**: they are counted (signed), not lost.
- **Opposing commands in one step**: a command can never say "engine on" and "engine off" at once,
  nor drive + and − trim on one axis at once.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST define a single computer interface. A computer chosen at run time
  can be held through it.
- **FR-002**: The interface MUST accept DSKY key presses as the real keyboard delivered them:
  5-bit channel-15 keycodes, and PRO as a separate discrete (channel 32 bit 14).
- **FR-003**: The interface MUST expose the computer's DSKY display (the APS-21 display model).
- **FR-004**: The interface MUST advance the computer by a given step of mission time with that
  step's sensor data, and return that step's commands.
- **FR-005**: Sensor data MUST include the IMU:
  - the three gimbal (CDU) angles: outer, inner, middle;
  - the accelerometer (PIPA) counts accumulated since the previous step, one count per axis. One
    LM count is 1 cm/s (Luminary099 `SERVICER.agc`: "ABDELV = CM/SEC*2(-14)").
- **FR-006**: Sensor data MUST include the landing radar: altitude, velocity on three antenna
  axes, and the range-data-good and velocity-data-good flags (channel 33 bits 5 and 8).
- **FR-007**: Sensor data MUST include these crew inputs:
  - abort and abort stage (channel 30 bits 1 and 4);
  - engine armed (channel 30 bit 3);
  - auto throttle (channel 30 bit 5);
  - LGC (not AGS) in control (channel 30 bit 10);
  - the mode control switch, attitude hold or auto (channel 31 bits 13 and 14);
  - rate-of-descent clicks, signed (channel 16 bits 6 and 7);
  - hand-controller minimum-impulse clicks on pitch, yaw and roll, signed (channel 31 bits 1–6).
    Pitch and roll clicks are also the LPD elevation and azimuth changes.
- **FR-008**: Commands MUST include:
  - descent engine on and off (channel 11 bits 13 and 14);
  - the commanded descent engine thrust;
  - the gimbal trim drive on pitch and roll, each −, none or + (channel 12 bits 9–12);
  - the 16 RCS jets (channels 5 and 6).
  Opposing commands MUST NOT be expressible.
- **FR-009**: A stand-in computer MUST be available to all crates' tests. It MUST:
  - show a display set by the test;
  - return commands set by the test;
  - record every key and every step (step length and sensor data) in order.
- **FR-010**: The application MUST hold its computer through the interface:
  - keys go to it;
  - each simulation step advances it, with neutral sensor data until flight dynamics exist (APS-40);
  - the DSKY panel draws its display.
- **FR-011**: Until the simplified computer exists, the application MUST fit the stand-in, showing
  PROG 00.
- **FR-012**: The design MUST be recorded in the first architecture decision record under
  `docs/adr/`, with an index of the records.
- **FR-013**: The computer interface MUST NOT depend on the terminal front-end or on the
  simulation crate (constitution principle II).

### Key Entities

- **Computer**: anything implementing the interface. It receives keys and steps, and exposes its
  display.
- **Sensors**: one step's inputs:
  - IMU: gimbal angles, accelerometer counts;
  - landing radar: altitude, velocity, good flags;
  - crew inputs: discretes and click counters.
- **Commands**: one step's outputs: engine on/off, thrust, trim drive, RCS jets.
- **Stand-in computer**: a test double. Its display and commands are set by the test, and it keeps
  a log of keys and steps.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every signal named in the story's acceptance criteria maps to a field of the
  interface, traced to its LGC channel and bit in the decision record. The mapping covers 100% of
  those signals.
- **SC-002**: The same test drives two different implementations, the stand-in and a second test
  implementation, through the interface alone.
- **SC-003**: The application's tests check, through the stand-in:
  - the DSKY panel shows the computer's display;
  - 100% of keypad presses reach the computer in order;
  - one second at ×1 steps it 50 times.
- **SC-004**: No user-visible change: the cockpit looks the same as before (PROG 00), and the
  screenshots are unchanged.

## Assumptions

- **Units**: the interface uses physical units (radians, metres, m/s) where the simplified
  computer reasons in them. It uses hardware counts where the hardware delivered counts:
  accelerometer pulses, click counters, keycodes. The emulator (APS-80) converts the units to its
  counter scaling. This is recorded in the decision record.
- **Throttle**: commanded descent-engine thrust is given as a fraction of rated thrust (0 to 1).
  The real LGC sent thrust increments to the throttle (channel 14 bit 4, thrust drive). The
  emulator will integrate those increments into the same fraction.
- **Not included yet**: the rendezvous radar, the AGS, uplink/downlink, the crosspointer and tape
  meter outputs, and the IMU alignment/coarse-align commands. Later stories will add them when they
  are needed. Each is a deliberate omission, listed in the decision record.
- **Restarts and alarms**: these are internal to the computer (APS-32). They show only through the
  display, so they need nothing more in the interface.

## Sources

- SRC-01, Luminary099:
  - `INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc` (pages 54–60) for channels 5, 6, 11, 12, 14, 15,
    16, 30, 31, 32 and 33;
  - `SERVICER.agc` for the PIPA scaling.
