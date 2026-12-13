# Feature Specification: Verb/noun processor (PINBALL subset)

**Feature Branch**: `aps-33-pinball`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-33 (epic APS-30, depends on APS-31): "As a player, I want the
standard verbs and nouns to behave as in the flight software, so that procedures from the flight
plan work."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Display and monitor data (Priority: P1)

The player keys a verb and a noun the way the crew did, for example `VERB 1 6 NOUN 3 6 ENTR`.

- **Monitor verbs** (V11–V16): the computer shows the noun's data and refreshes it once a second.
  V16 N36 shows the computer clock running: hours, minutes, then seconds to the hundredth.
- **Display verbs** (V01–V06): show the data once.
- **Display only**: the descent nouns N60, N63, N64 and N68 show the guidance quantities in the
  units and digit layout of the flight software. They read zero until the landing programs
  (APS-34 to APS-36) compute them.

**Why this priority**: displays are the core of the DSKY language. Every later procedure (P63
monitoring with V16 N68, P64 with N64) depends on them.

**Independent Test**: key V16 N36 ENTR, let 3 s pass, and check R1–R3 show 0, 0 and 3.00 s.

**Acceptance Scenarios**:

1. **Given** the computer has run 1 h 2 min 3.45 s, **When** the player keys V06 N36 ENTR,
   **Then** R1 shows `+00001`, R2 `+00002` and R3 `+00345`, and VERB 06 NOUN 36 are shown.
2. **Given** V16 N36 is running, **When** 1 s passes, **Then** R3 increases by 1.00 s. **When**
   0.5 s more passes, **Then** the display has not changed.
3. **Given** alarm codes 1202, 0 and 1202 are stored, **When** the player keys V05 N09 ENTR,
   **Then** R1–R3 show `01202`, `00000` and `01202`, in octal with the sign blank.
4. **Given** a computed altitude of 1000 m and an altitude rate of −10 m/s, **When** the player
   keys V06 N63, **Then** R2 shows `-00328` (−32.8 ft/s, XXXX.X) and R3 `+03281` (3281 ft, XXXXX.).
5. **Given** V16 N36 is running, **When** the player keys a new VERB, **Then** monitoring stops.

---

### User Story 2 - Load data (Priority: P1)

- **Starting a load**: the player keys a load verb (V21–V25) with a noun. VERB and NOUN flash, and
  the register to load is blanked.
- **Typing a value**: a decimal value is a sign followed by exactly five digits. Digits typed
  without a sign are octal.
- **Storing**: ENTR stores the value. V24 and V25 then move to the next register, and the flashing
  stops after the last one.

**Why this priority**: crews loaded clock and target values this way, and the sandbox (APS-24)
relies on it.

**Independent Test**: key V25 N36 ENTR +00001 ENTR +00002 ENTR +00300 ENTR, then V16 N36 ENTR.
The clock now reads 1 h 2 min 3.00 s and runs on from there.

**Acceptance Scenarios**:

1. **Given** V21 N09 ENTR, **When** the player keys `1 2 0 2 ENTR`, **Then** the first alarm
   code is 1202 (octal), and the flashing stops.
2. **Given** a decimal load, **When** the player enters fewer than 5 digits after the sign,
   **Then** OPR ERR lights and the load is still pending (still flashing). The player can key CLR
   and retype.
3. **Given** a decimal-only noun (N36), **When** the player types digits without a sign, **Then**
   OPR ERR lights.
4. **Given** an octal load, **When** the player types 8 or 9, **Then** OPR ERR lights.
5. **Given** a load of N36 minutes, **When** the value is 60 or more, **Then** OPR ERR lights and
   nothing is stored.
6. **Given** a pending load, **When** the player keys V34 ENTR (terminate) or starts a new VERB,
   **Then** the load is abandoned and the flashing stops.

---

### User Story 3 - Errors and the special keys (Priority: P1)

These sequences light OPR ERR:

- an unknown verb or noun;
- a verb or noun with fewer than two digits;
- a verb used with the wrong kind of noun (octal display of a decimal-only noun, or loading a
  display-only noun);
- an out-of-range value.

**RSET** turns OPR ERR off. **CLR** blanks the register being loaded.

**KEY REL** gives the display back to the computer:

- When a program asks for a display while the crew is keying, KEY REL lights and the program's
  display waits.
- KEY REL shows the waiting display and turns the light off.
- With nothing waiting, KEY REL ends the crew's monitor display and does nothing else.

**Why this priority**: the acceptance criteria require OPR ERR and the KEY REL behaviour.

**Independent Test**: key V77 ENTR and see OPR ERR. Press RSET and see it go out.

**Acceptance Scenarios**:

1. **Given** any state, **When** the player keys V77 ENTR (unknown verb), **Then** OPR ERR lights.
2. **Given** OPR ERR is lit, **When** the player presses RSET, **Then** OPR ERR goes out.
3. **Given** the player is keying a verb, **When** a program requests a display, **Then** KEY REL
   lights and the display does not change. **When** the player presses KEY REL, **Then** the
   program's display appears and KEY REL goes out.

---

### User Story 4 - Special verbs (Priority: P2)

- **V35**: lights every lamp and shows 8 in every digit, flashing, for 5 s. Then it turns off the
  UPLINK ACTY, TEMP, OPR ERR and status lamps, leaving the 8s.
- **V36**: fresh start. The computer returns to P00 with the display cleared and the alarms reset.
- **V37**: change program. V37 ENTR flashes and blanks NOUN. The player keys two digits and ENTR,
  and PROG shows the new program.
- **V57**: permit landing radar updates. **V32**: recycle, which repeats the last load.
  **V34**: terminate.

**Why this priority**: V37 is how P63 is selected (APS-34). V35 is the classic DSKY check, and V57
is part of the descent procedure.

**Independent Test**: key V35 ENTR and check the display after 1 s and after 6 s.

**Acceptance Scenarios**:

1. **Given** V35 ENTR, **When** 1 s passes, **Then** the 12 labelled lamps are lit (the two
   spare positions have no lamp), all digits read 8, the signs read + and VERB/NOUN flash.
   **When** 5 s pass, **Then** every lamp except KEY REL is out, and the 8s and the flashing remain.
2. **Given** V37 ENTR 00 ENTR, **Then** PROG shows 00. **Given** V37 ENTR 6 ENTR (one digit),
   **Then** OPR ERR lights. **Given** V37 ENTR 99 ENTR (no such program), **Then** OPR ERR lights.
3. **Given** V57 ENTR, **Then** landing radar updates are permitted (the guidance stories read
   this).
4. **Given** a load with OPR ERR, **When** the player keys V32 ENTR, **Then** the load restarts:
   the register is blanked and the display flashes.

---

### User Story 5 - The cockpit runs the computer (Priority: P2)

The running application fits the simplified computer in place of the APS-31 stand-in. Keys typed
on the DSKY now act.

**Independent Test**: start the application, key V16 N36 ENTR, and watch the clock run in
R1–R3.

### Edge Cases

- **Extra digits**: a third digit of a verb or noun, or a sixth digit of a value, is ignored, as
  PINBALL ignores characters past the last display position.
- **ENTR alone**: with no verb keyed, ENTR repeats the last verb/noun pair.
- **PRO during a load**: proceeds without data (as V33), ending the load.
- **Paused clock**: keys still act at once. Monitor refreshes and the V35 timer follow mission
  time, so they wait while paused.
- **Large values**: a value that does not fit in five digits shows at its limit. MIN/SEC limits to
  59 59, as PINBALL does.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The computer MUST process keys as PINBALL does:
  - VERB and NOUN each take two digits, shown as typed;
  - ENTR executes the pair;
  - CLR, KEY REL and RSET are handled as in User Story 3.
- **FR-002**: Display verbs MUST show the noun's components:
  - V01 component 1 in R1, V02 component 2 in R1, V03 component 3 in R1, all in octal;
  - V04 components 1 and 2 in R1 and R2, V05 components 1 to 3 in R1 to R3, in octal;
  - V06 in decimal, in R1 to R3.
  Registers that the verb does not use are blanked.
- **FR-003**: Monitor verbs V11–V16 MUST work like V01–V06 and refresh once per second of mission
  time (Luminary099 MONDEL "1 SEC MONITOR INTERVALS"). They end on the next VERB or NOUN key, on
  KEY REL, or when a program takes the display.
- **FR-004**: Load verbs MUST work as follows:
  - V21, V22 and V23 load component 1, 2 or 3 into R1, R2 or R3;
  - V24 loads components 1 and 2, V25 components 1 to 3;
  - VERB and NOUN flash during the load;
  - decimal values need a sign and five digits; otherwise the value is octal;
  - out-of-range values, octal into a decimal-only noun, and decimal into an octal-only noun light
    OPR ERR.
- **FR-005**: The nouns MUST follow the Luminary099 noun tables (`PINBALL_NOUN_TABLES.agc`):

  | Noun | Contents | Format |
  | --- | --- | --- |
  | N09 | the three alarm codes | octal; loadable |
  | N36 | the computer clock | hours, minutes, seconds to 0.01 s; decimal only; loadable |
  | N60 | horizontal velocity, altitude rate, computed altitude | XXXX.X ft/s, XXXX.X ft/s, XXXXX. ft |
  | N63 | absolute velocity, altitude rate, computed altitude | as N60 |
  | N64 | LPD time left and LPD angle as two integers (D1D2 and D4D5, D3 blank), altitude rate, computed altitude | |
  | N68 | slant range, time to go, ΔH (LR minus computed altitude) | XXXX.X nmi, MM SS, XXXXX. ft |

  N60, N63, N64 and N68 are display only and decimal only.
- **FR-006**: N69 MUST NOT be implemented: it is SPARE in the Luminary099 noun table. This
  deviation from the roadmap is documented.
- **FR-007**: V35 MUST test the lights as in FR-008 (Luminary099 VBTSTLTS, SHOLTS "5 SEC").
- **FR-008**: The V35 sequence:
  - all lamps, all 8s, + signs and flashing for 5 s;
  - then the computer turns off UPLINK ACTY, TEMP and OPR ERR (TSTCON3), the NO ATT, GIMBAL LOCK,
    TRACKER, PROG, ALT and VEL lamps (DSPTAB+11D), and STBY and RESTART (the test alarm outbit,
    channel 13 bit 10);
  - KEY REL, the 8s and the flashing stay until the next display;
  - COMP ACTY is not part of the test (TSTCON1 does not include channel 11 bit 2).
- **FR-009**: V36 MUST perform a fresh start: P00, display cleared, alarm codes reset, lights out.
- **FR-010**: V37 MUST change program:
  - it uses the noun display for the new program number, demanding two digits;
  - it accepts only programs the simplified computer has (P00 in this story);
  - any other number lights OPR ERR.
- **FR-011**: V57 MUST set "landing radar updates permitted".
- **FR-012**: V32 MUST restart a pending load; with nothing to recycle it lights OPR ERR. V33 and
  PRO MUST proceed without data, ending a pending load. V34 MUST terminate a pending load or
  monitor.
- **FR-013**: Verbs and nouns outside this subset MUST light OPR ERR. This is a documented
  deviation: the flight software had more.
- **FR-014**: A program display request MUST:
  - be shown at once when the crew is not keying;
  - otherwise wait with KEY REL lit, until KEY REL is pressed.
- **FR-015**: The application MUST fit the simplified computer.

### Key Entities

- **Simplified computer**: holds:
  - the PINBALL state (verb, noun, entry in progress, load in progress, monitor);
  - the computer clock;
  - the alarm codes;
  - the guidance quantities;
  - the "radar updates permitted" flag;
  - the current program.
- **Noun**: an entry of the noun table: its components, each with a format, and whether it is
  octal only, decimal only or display only.
- **Verb**: display, monitor, load or special.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every verb and noun in the acceptance criteria, except N69, is reachable from the
  keypad and covered by a test, 100% of them.
- **SC-002**: The six descent nouns display known values with the documented digit layout, to the
  last digit, checked against hand-computed conversions (1 ft = 0.3048 m, 1 nmi = 1852 m).
- **SC-003**: Every invalid sequence listed in User Story 3 lights OPR ERR, and RSET clears it.
- **SC-004**: In the running application, V16 N36 shows the clock updating once a second.

## Assumptions

- **Programs**: V37 accepts only P00 now. The landing programs add themselves in APS-34 to APS-36.
- **Alarms**: COMP ACTY and the executive alarms (1201, 1202) come with APS-32. N09 holds whatever
  codes the computer stores.
- **Clock**: the computer clock starts at 0 when the application starts and follows mission time.
- **Unused registers**: a display verb blanks the registers it does not use.
- **Rounding**: values are rounded to the last displayed digit.
- **V32**: implemented only for the load case. Recycling of programs comes with them.

## Sources

- SRC-01, Luminary099:
  - `PINBALL_GAME_BUTTONS_AND_LIGHTS.agc`: verb table pp. 408–409, MONDEL, VBTSTLTS, MMCHANG;
  - `PINBALL_NOUN_TABLES.agc`: NNADTAB, NNTYPTAB, IDADDTAB, RUTMXTAB, SF codes;
  - `EXTENDED_VERBS.agc`: VB57 "PERMIT LANDING RADAR UPDATES".
