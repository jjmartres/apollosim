# Feature Specification: Apollo 14 abort-switch workaround

**Feature Branch**: `aps-113-apollo14`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-113 (epic APS-100, after APS-106): "As a player, I want to face Apollo 14's
faulty abort switch before PDI, so that I can live the workaround that saved the landing."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The workaround saves the landing (Priority: P1)

On the mission select screen the player picks Apollo 14 and launches the powered descent. Antares
starts ten minutes before powered descent initiation, on its way to Fra Mauro, and the ABORT
switch is failed: the computer sees an abort command that nobody gave. The briefing and CAPCOM
read up the workaround, adapted to the computer flown. At the flashing V99 the player lets the
ignition time pass, keys the first entry, then PRO; once the engine is lit, two more entries
complete it. The descent goes on to a landing near the target, with the abort switch ignored.

**Why this priority**: this is the story: living the workaround that saved Apollo 14's landing.

**Independent Test**: fly the Apollo 14 descent with either computer, keying the workaround at the
documented moments and otherwise answering only PRO, and check the outcome and the distance from
the target.

**Acceptance Scenarios**:

1. **Given** the Apollo 14 descent with Luminary099, **When** the workaround is keyed as
   documented, **Then** the descent goes through P63, P64, P65 and P66 to a nominal landing within
   200 m of the target.
2. **Given** the same descent with the simplified computer, **When** the same keys are keyed at
   the same moments, **Then** it lands nominally within 200 m of the target.
3. **Given** the Apollo 14 descent, **When** it starts, **Then** the clock reads 107:52:26 GET
   (PDI − 10 min) and the state at PDI matches the mission report's (altitude 7.8 n.mi.,
   5,565.6 ft/s, +0.08°).
4. **Given** the workaround complete, **When** the descent goes on with the failed switch still
   sending its discrete, **Then** no abort program starts.

---

### User Story 2 - Without the workaround the computer aborts (Priority: P2)

A player who does nothing sees what Houston feared: at ignition the computer believes the crew
pressed ABORT and starts the abort program. The flight ends as an abort.

**Why this priority**: it shows what the workaround prevents and proves the fault is modelled.

**Independent Test**: fly the Apollo 14 descent answering only PRO, with either computer.

**Acceptance Scenarios**:

1. **Given** the Apollo 14 descent with either computer, **When** it is flown answering only PRO,
   **Then** the computer starts P70 within seconds of ignition and the flight ends with an abort
   outcome.
2. **Given** the workaround complete, **When** the crew re-enables aborts with the documented
   entry, **Then** the computer starts P70 at once (the switch is still failed).
3. **Given** the first entry keyed before the ignition time, as Apollo 14 did on its later
   software, **When** the descent goes on, **Then** the landing guidance never starts (Luminary099
   arms it only in P63), as documented in the adaptation.

---

### User Story 3 - Mission choice, briefing, CAPCOM and debrief (Priority: P3)

`m` now cycles Apollo 11, Apollo 12 and Apollo 14. The Apollo 14 briefing names Fra Mauro, the
failed switch and the keys. CAPCOM (Fred Haise) speaks the Apollo 14 calls with the call sign
Antares and reads up the workaround keys at the right moments. The debrief compares the flight
with Apollo 14's altitude, altitude-rate and propellant points and gives the distance to the
target. The +2,800 ft landing site update of Apollo 14 is uplinked, as for Apollo 12, and `u`
turns it off.

**Why this priority**: it makes the scenario playable without reading the documentation.

**Independent Test**: on the mission select screen, cycle to Apollo 14 and read the subtitle,
briefing and options; fly and read CAPCOM's log and the debrief.

**Acceptance Scenarios**:

1. **Given** the mission select screen, **When** `m` is pressed twice from Apollo 11, **Then** the
   subtitle reads Apollo 14 · February 1971 and the descent briefing names Fra Mauro and the keys.
2. **Given** the Apollo 14 descent, **When** it is flown, **Then** the mission log shows CAPCOM's
   read-ups of the keys before TIG and after ignition, and Haise's calls ("Go at 3", "go for
   landing", "Low level", "60 seconds").
3. **Given** a flight saved during the Apollo 14 descent, **When** it is resumed, **Then** it is
   Apollo 14 with the failed switch, at the same point.

---

### Edge Cases

- The crew presses PRO at V99 before the ignition time, as on Apollo 11: the computer ignites at
  TIG, and the abort program starts.
- The first entry keyed before TIG: no throttle-up, no landing guidance; the LM falls short or
  crashes (Luminary099's own behaviour, reproduced by the simplified computer).
- The crew presses ABORT or ABORT STAGE: the flight ends as an abort, as in every mission.
- An address other than MODREG or the flag word is loaded on the simplified computer: it is kept
  and shown back, with no other effect.
- The re-enable entry keyed: the computer aborts at once, since the switch is still failed.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The mission select screen MUST offer Apollo 14 among the missions; its descent is
  named for Fra Mauro and its LM is Antares.
- **FR-002**: The Apollo 14 descent MUST start at PDI − 10 min from the mission report's PDI state
  (108:02:26.5 GET; 7.8 n.mi.; 5,565.6 ft/s; +0.08°; 7.38° S 1.57° W) with the LM's masses at
  PDI ignition (34,067.8 lb, 18,417.2 lb descent propellant, 5,225.2 lb ascent propellant,
  634 lb RCS).
- **FR-003**: The target MUST be the LROC position of the Apollo 14 LM moved 55 ft south and
  165 ft west, so that the real landing lies where the mission report puts it.
- **FR-004**: In the Apollo 14 descent the ABORT discrete MUST reach the computer from the start,
  without the crew pressing ABORT; it MUST NOT by itself end the flight.
- **FR-005**: Both computers MUST start the abort program P70 when, after ignition, the abort
  programs are enabled, the ABORT discrete is present and the mode register is neither 70 nor 71
  (Luminary099's R10 check); the flight MUST then end with the abort outcome.
- **FR-006**: The simplified computer MUST accept loads of noun 01 (the address first, in R3,
  then the data) and noun 07 (address, bits, 1 to set or 0 to reset) over its modelled words: the
  mode register at 1011 and the flag word at 105, whose bit 400 enables the abort programs.
- **FR-007**: The simplified computer MUST, like Luminary099, enable the abort programs at
  ignition, and schedule the throttle-up and the landing guidance at the ignition time only if
  the mode register then reads 63.
- **FR-008**: The workaround keys MUST be, for both computers: at the flashing V99, after the
  ignition time, `V21 N01 E 1011 E 107 E`, then PRO; after ignition `V25 N07 E 105 E 400 E 0 E`,
  then `V21 N01 E 1011 E 77 E`. `V25 N07 E 105 E 400 E 1 E` re-enables the abort programs.
- **FR-009**: A landing program MUST go on while the mode register reads 70 or 71 by the crew's
  load (it does not change the program the crew sees in PROG).
- **FR-010**: CAPCOM MUST speak Apollo 14's calls with the call sign Antares and read up the
  adapted keys before TIG and after ignition; read-ups that are adaptations MUST be documented as
  such.
- **FR-011**: The Apollo 14 landing site update (+2,800 ft, uplinked at 108:04:49.8) MUST be
  applied as for Apollo 12, and the `u` option MUST turn it off.
- **FR-012**: The debrief MUST chart Apollo 14's sourced altitude, altitude-rate and propellant
  points and give the distance to the target.
- **FR-013**: Saved flights MUST record the mission; an Apollo 14 flight resumes with the failed
  switch.
- **FR-014**: The documentation (README, roadmap, sources, site) MUST give the flown keys, the
  adapted keys and why they differ.

### Key Entities

- **Mission**: Apollo 11, 12 or 14, with its phases and its descent.
- **Descent**: PDI time and state, PDI point, target and its name, masses, landing time, site
  update, debrief profile, and whether the ABORT switch is failed.
- **Workaround**: the sequence of DSKY entries and when each is keyed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the workaround, both computers land nominally within 200 m of the target.
- **SC-002**: Without the workaround, both computers start the abort program within 5 s of
  ignition, every time.
- **SC-003**: After the workaround, re-enabling aborts makes the computer abort within 1 s.
- **SC-004**: A player following only the briefing and CAPCOM keys the workaround without other
  documentation.
- **SC-005**: Apollo 11 and Apollo 12 flights behave exactly as before.

## Assumptions

- The ABORT discrete is on for the whole scenario; on the day it came and went before PDI, and
  the workaround was built for it being on.
- Luminary099 replaces Luminary178. Its mode register is at 1011 (1010 in Luminary178) and it has
  no ZOOMFLAG, so the flown ZOOMFLAG entry and the manual throttle-up are replaced by keying the
  first entry after TIG, before PRO; the ignition is a few seconds late.
- The abort programs themselves are not flown: the flight ends when one starts.
- The residual 1,800 ft target error and the landing radar scale problem of Apollo 14 are not
  modelled.
