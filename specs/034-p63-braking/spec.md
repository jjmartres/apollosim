# Feature Specification: P63 braking phase guidance

**Feature Branch**: `aps-34-p63-braking`

**Created**: 2026-12-14

**Status**: Draft

**Input**: Roadmap APS-34 (epic APS-30): "As a commander, I want P63 to fly the braking phase
automatically from PDI, so that I reach high gate on a correct trajectory."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ignition sequence (Priority: P1)

Before powered descent initiation, the commander selects P63 (V37E63E). The computer computes the
time of ignition (TIG) from its state vector and the landing site, shows it (N61), turns the LM
to the burn attitude, then counts down: DSKY blanked 5 s at TIG−35, V06N62 from TIG−30, ullage
(+X jets) from TIG−7.5, V99N62 flashing "please enable engine" at TIG−5. When the commander
presses PRO, the engine lights at minimum thrust at TIG, ullage stops half a second later and
the throttle goes to the fixed throttle position (FTP) 26 s after TIG.

**Why this priority**: there is no braking phase without an ignition.

**Independent Test**: load a state 10 minutes before PDI, select P63, press PRO at V99, and check
the displays, the ullage jets and the engine and throttle commands against the clock.

**Acceptance Scenarios**:

1. **Given** a loaded state vector and LM mass, **When** P63 is selected, **Then** PROG shows 63,
   a TIG is computed by the flight software's ignition algorithm and V06N61 is shown.
2. **Given** an unknown LM mass or no state vector, **When** P63 is selected, **Then** the
   computer refuses it (OPR ERR) and stays in its current program.
3. **Given** the countdown, **When** TIG−35, TIG−30, TIG−7.5 and TIG−5 pass, **Then** the DSKY
   blanks, shows V06N62, the four +X jets fire, and V99N62 flashes, respectively.
4. **Given** PRO pressed before TIG, **When** TIG comes, **Then** ENGINE ON is commanded at 10%
   thrust, ullage stops 0.5 s later, and the thrust command goes to the FTP at TIG + 26 s.
5. **Given** no PRO by TIG, **When** PRO is pressed later, **Then** the engine lights at once.
6. **Given** V99 flashing, **When** V34 is entered, **Then** the computer goes to P00, ullage off,
   engine never lit.

---

### User Story 2 - Braking phase guidance and throttle (Priority: P1)

Once lit, the computer guides every 2 s: it computes the time to go and the acceleration that
reaches the high-gate targets (quadratic guidance with the Apollo 11 targets), points the thrust
along it through the autopilot, and commands the thrust: the FTP until the needed thrust falls
inside the throttleable range, then the needed thrust, back to FTP if the need climbs again
(hysteresis). V06N63 is refreshed; the crew can call N68.

**Why this priority**: it is the story itself: the trajectory to high gate.

**Independent Test**: fly the whole braking phase from the pre-PDI state with only PRO pressed,
and record the throttle-down time, the high-gate time, altitude, speed and position.

**Acceptance Scenarios**:

1. **Given** the burn, **When** the needed thrust is above the throttleable range, **Then** the
   command stays at the FTP; it never lies between the throttleable limit (65%) and the FTP.
2. **Given** the nominal pre-PDI state, **When** the burn runs, **Then** throttle-down happens
   between 360 s and 410 s after ignition (Apollo 11: 386 s).
3. **Given** the burn, **When** each guidance pass runs, **Then** N63 shows speed, altitude rate
   and altitude, and N68 slant range to the site, time to go in the braking phase and the LR
   minus computed altitude.

---

### User Story 3 - High gate: switch to P64 (Priority: P1)

When the time to go reaches the end of the braking phase (62 s), the computer selects P64
(PROG 64) and continues with the approach-phase targets.

**Why this priority**: the braking phase ends at high gate, handing over to the approach.

**Independent Test**: same run as story 2, observe the program change.

**Acceptance Scenarios**:

1. **Given** the nominal run, **When** high gate is reached, **Then** PROG shows 64 between 480 s
   and 560 s after ignition, at an altitude between 2.0 and 2.7 km, a speed below 200 m/s and
   a slant range to the site between 7 and 9.5 km (Apollo 11: about 7,500 ft and 4.5 nmi).
2. **Given** P64, **When** guidance continues, **Then** it uses the approach targets and the
   throttle control continues.

---

### User Story 4 - Landing radar altitude updates (Priority: P2)

After V57 (permit landing radar updates), each 2 s with good radar range data and below
50,000 ft, the computer corrects its position along the local vertical by a weighted share of
the difference between the radar altitude and its own (weight 0.35 × (1 − H/50,000 ft)).

**Why this priority**: the navigation's altitude is only as good as the state vector loaded.

**Independent Test**: offset the loaded altitude by 100 m, enable V57, and watch the error.

**Acceptance Scenarios**:

1. **Given** a 100 m altitude error and V57, **When** 60 s pass with good radar data, **Then**
   the error is below 30 m.
2. **Given** no V57, **When** radar data are good, **Then** the position is never changed.
3. **Given** V57 above 50,000 ft or without good range data, **Then** no update.

### Edge Cases

- P63 selected with TIG already past: the countdown events past are skipped; V99 appears at once.
- V37 to another program during the burn: P63 ends (the engine command is left to the program
  selected; in P00 the engine is commanded off).
- The needed thrust exceeds what the engine can give: the horizontal part is cut first, the
  vertical part kept.
- The autopilot switch is not at AUTO: guidance still runs but the vehicle is not pointed.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: V37E63E MUST select P63 when a state vector and the LM mass are known, else refuse
  with OPR ERR.
- **FR-002**: TIG MUST be computed by the flight software's ignition algorithm (coasting state at
  TIG + 26 s meeting the Apollo 11 ignition criterion) and shown in N61 with the time to go in
  the braking phase and the crossrange.
- **FR-003**: The countdown MUST follow the flight software: blank at TIG−35 for 5 s, V06N62
  each second from TIG−30, ullage from TIG−7.5, V99N62 flashing at TIG−5, ignition on PRO at
  TIG (or at once if later), ullage off 0.5 s after, FTP at TIG + 26 s; V34 ends in P00.
- **FR-004**: Guidance MUST run every 2 s after navigation: guidance frame from the landing site,
  time to go from the braking-phase cubic, quadratic guidance with lead-time compensation
  towards the Apollo 11 braking targets, commanded acceleration minus gravity, limited to what
  the engine can give.
- **FR-005**: The autopilot MUST be told to point the thrust along the commanded acceleration
  each pass, and to the burn attitude before ignition.
- **FR-006**: The thrust command MUST stay at the FTP until the needed thrust falls below
  5,985 lbf, follow it within the throttleable range, and return to the FTP above 6,615 lbf.
- **FR-007**: At time to go −62 s the program MUST become P64 with the approach targets.
- **FR-008**: After V57, the altitude MUST be updated from good radar range data below
  50,000 ft with the weight 0.35 (1 − H/HMAX).
- **FR-009**: Nouns 61, 62, 63 and 68 MUST show the sourced quantities.
- **FR-010**: Runs MUST be bit-identical; the default player run MUST be unchanged.

### Key Entities

- **Landing guidance**: phase (braking, approach), targets, time to go, guidance frame, commanded
  acceleration, throttle state (FTP or throttleable).
- **Ignition sequence**: TIG, countdown stage, crew go-ahead, ullage.
- **Display quantities**: time to go, time from ignition, crossrange, speed, accumulated Δv,
  altitude, altitude rate, slant range, ΔH.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From the nominal pre-PDI state with only PRO pressed, ignition happens at the
  computed TIG (within one computer step).
- **SC-002**: Throttle-down between 360 s and 410 s after ignition.
- **SC-003**: P64 between 480 s and 560 s after ignition, altitude 2.0–2.7 km, speed below
  200 m/s, slant range to the site 7–9.5 km (the switch comes 62 s before the high-gate target
  point).
- **SC-004**: The thrust command is never between 65% and the FTP.
- **SC-005**: With V57, a 100 m altitude error falls below 30 m within 60 s.
- **SC-006**: Runs bit-identical (pinned bits); existing tests and screenshots unchanged.

## Assumptions

- The Moon does not rotate in the simulation: the landing site is fixed.
- The burn attitude maneuver is done by the autopilot in AUTO without the crew's V50N18.
- The roll about the thrust axis is left free (windows-up and yaw-around not modelled).
- Not modelled: radar velocity updates and the reasonableness test (the simulated navigation
  only drifts by quantization), the antenna position-1 check (alarm 500), the throttle lag
  compensation, the auto-throttle monitor (APS-36).
- P64 here is the phase switch only; its displays, the LPD and the antenna position 2 are APS-35.
- The engine-arm switch is the crew's business.
- N68 R3 is ΔH as in the flight software (the roadmap's "velocity" is N63's).
