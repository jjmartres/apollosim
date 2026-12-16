# Feature Specification: Lunar ascent and orbit insertion

**Feature Branch**: `aps-102-ascent`

**Created**: 2026-12-16

**Status**: Draft

**Input**: Roadmap APS-102 (epic APS-100): "As a player, I want to lift off from Tranquility Base
and fly back to lunar orbit, so that Eagle can go home."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Eagle flies back to orbit (Priority: P1)

On the mission select screen the player picks Apollo 11's phase 07, "Ascent to orbit", and
launches it. Eagle sits at Tranquility Base four minutes before lift-off, its computer in P12 with
the ascent PAD already keyed: the lift-off time flashing, then the insertion targets. The player
answers PRO to both. Five seconds before lift-off, as Armstrong and Aldrin did, the player presses
ABORT STAGE (the descent stage separates and stays on the surface), arms the ascent engine and
answers PRO at the flashing V99. The ascent engine lights at full, fixed thrust; P12 flies the
vertical rise, pitches over once the LM climbs at 40 ft/s, and steers to the insertion point,
where it shuts the engine down. The flight ends in lunar orbit.

**Why this priority**: this is the story: Eagle going home, and the first phase flown after the
descent.

**Independent Test**: fly the ascent with either computer, answering only the steps above, and
check the insertion conditions against the Apollo 11 mission report.

**Acceptance Scenarios**:

1. **Given** the ascent phase is launched with the simplified computer, **When** the player
   answers PRO at the flashing displays and stages, arms and proceeds at V99, **Then** the
   engine lights at 124:22:00, the LM rises vertically, pitches over and is shut down at an
   altitude within 1,500 ft of 60,000 ft, a radial velocity within 5 ft/s of 32 ft/s and a
   horizontal velocity within 10 ft/s of 5,534.9 ft/s, after a burn within 15 s of 435 s.
2. **Given** the same with Luminary099, **When** the player does the same, **Then** the flight
   software's own P12 reaches the same insertion within the same tolerances.
3. **Given** the engine has shut down at insertion, **When** the flight ends, **Then** the
   outcome is "in orbit" and the resulting orbit (apolune by perilune) is reported.

---

### User Story 2 - The ascent stage behaves as the real one (Priority: P2)

The ascent starts from the sourced masses and engine: the LM weighs 10,776.6 lb at lift-off with
5,238 lb of ascent propellant; staging leaves the descent stage on the surface; the ascent
engine gives its rated thrust with no throttle. The instruments, the out-the-window view and the
DSKY follow the ascent as they follow the descent.

**Why this priority**: the ascent is only believable if the vehicle is the real ascent stage.

**Independent Test**: inspect the vehicle before and after staging and during the burn.

**Acceptance Scenarios**:

1. **Given** the LM on the surface, **When** ABORT STAGE is pressed, **Then** the vehicle's
   mass drops by the descent stage's (its structure and remaining propellant) and the descent
   engine no longer acts.
2. **Given** the ascent engine is lit, **When** the computer asks for any thrust level, **Then**
   the thrust stays at the ascent engine's rated value until cutoff.
3. **Given** the descent stage still attached, **When** the computer commands ignition, **Then**
   the ascent engine does not fire and the LM stays on the surface.
4. **Given** the ascent burning, **When** the player looks at the cockpit, **Then** the tapes,
   attitude indicator, out-the-window view and DSKY show the climbing, accelerating ascent stage.

---

### User Story 3 - Debriefed against Apollo 11 (Priority: P3)

After the flight the debrief compares the ascent with Apollo 11's: the insertion altitude,
radial and horizontal velocity against the mission report's targets and actual values, the orbit
reached, and charts of altitude, altitude rate and ascent propellant against Aldrin's call-outs
and the mission report. CAPCOM speaks Ron Evans' calls during the ascent. The flight can be saved,
resumed and replayed like the descent.

**Why this priority**: it closes the loop for the player, as the descent's debrief does.

**Independent Test**: fly the ascent, open the debrief, save and reload the flight.

**Acceptance Scenarios**:

1. **Given** an ascent flown to insertion, **When** the debrief opens, **Then** it shows the
   insertion altitude, radial and horizontal velocity beside SRC-08's targets, the orbit
   reached, and three charts against Apollo 11's points.
2. **Given** the ascent burning, **When** a minute, two, three and four minutes pass after
   lift-off, **Then** CAPCOM says Evans' calls at those times.
3. **Given** an ascent saved mid-flight, **When** it is reloaded, **Then** it resumes as the
   ascent phase, to the bit.

### Edge Cases

- The player never stages: the ascent engine stays inhibited and the LM stays on the surface;
  the flight can still be ended (quit) and the debrief says no lift-off.
- The player stages long before TIG: the ascent stage stands on the surface (held) until the
  engine lights.
- The player shuts the engine down early (ENGINE STOP / disarm): the LM falls back or ends in a
  low orbit; the debrief reports the insertion state reached and "not in orbit" if the perilune
  is below the surface.
- The ascent stage hits the surface after lift-off: the flight ends as a crash.
- Apollo 12 and Apollo 14 keep the ascent phase as "coming soon".

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The mission select screen MUST let the player fly Apollo 11's phase 07 "Ascent to
  orbit"; its briefing names the crew's steps (PRO, PRO, ABORT STAGE, engine arm, PRO at V99).
- **FR-002**: The ascent MUST start at 124:18:00 GET with Eagle at rest at the descent
  scenario's landing site, P12 selected at its flashing lift-off time display (TIG 124:22:00)
  and the insertion targets of the ascent PAD (5,534.9 ft/s, 32.2 ft/s, 1.7 n.mi.).
- **FR-003**: The LM MUST weigh 10,776.6 lb at lift-off with 5,238 lb of ascent propellant
  [SRC-08]; the descent stage's mass MUST be left on the surface at staging.
- **FR-004**: The ascent engine MUST give 3,464 lbf at a specific impulse of 309.4 s [SRC-08],
  with no throttle, and only after staging.
- **FR-005**: ABORT STAGE MUST stage the LM during the ascent phase (and not end the flight as an
  abort while on the surface).
- **FR-006**: The LM MUST stay on the surface until the ascent engine lifts it.
- **FR-007**: The simplified computer MUST fly P12: V06N33 (TIG), V06N76 (targets, loadable),
  the ignition sequence (blank at TIG−35 s, V99 at TIG−5 s), the vertical rise until the
  radial rate passes 40 ft/s, the pitch-over and the steering to the targets at 60,000 ft, and
  the cutoff.
- **FR-008**: Luminary099 MUST fly its own P12 on the emulator to the same insertion.
- **FR-009**: The flight MUST end at engine cutoff after lift-off (outcome "in orbit" if the
  orbit's perilune is above the surface, otherwise "not in orbit") or at a crash.
- **FR-010**: The debrief MUST show the insertion altitude, radial and horizontal velocity, the
  orbit (apolune by perilune) and the propellant left, against SRC-08's values, and chart
  altitude, altitude rate and ascent propellant against Apollo 11's points [SRC-08, SRC-38].
- **FR-011**: CAPCOM MUST speak Evans' ascent calls at their times after lift-off [SRC-38].
- **FR-012**: Saved flights MUST record the phase; older saves load as the descent.
- **FR-013**: Docs (README, crate READMEs, CHANGELOG, roadmap, site, sources with SRC-38) MUST
  describe the ascent and its adaptations.

### Key Entities

- **Ascent stage**: dry mass, ascent propellant, RCS propellant; the ascent engine (fixed thrust,
  specific impulse); staged or not.
- **Ascent scenario**: start time, site, masses, TIG, insertion targets.
- **Insertion**: time, altitude, radial and horizontal velocity, orbit, propellant left.
- **Ascent profile**: Apollo 11's reference points for the debrief.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With no input but the documented steps, both computers reach insertion within
  1,500 ft of 60,000 ft, 5 ft/s of 32 ft/s radial and 10 ft/s of 5,534.9 ft/s horizontal.
- **SC-002**: The burn lasts within 15 s of Apollo 11's 435 s.
- **SC-003**: The ascent propellant left at cutoff is within 2 percentage points of the mission
  report's 402 of 5,238 lb.
- **SC-004**: The orbit reached has a perilune above the surface and an apolune within 5 n.mi.
  of 47.3 n.mi.
- **SC-005**: Without staging, the LM never leaves the surface.

## Assumptions

- Apollo 11 only: Apollo 12 and 14's ascents stay "coming soon".
- The 69 lb of ascent propellant used by the RCS through the interconnect is not modelled; the
  RCS draws on its own tanks.
- The Moon does not rotate in the simulation; the computer's surface position is adapted as for
  the descent, and the CSM's state only sets the orbit plane.
- The crossrange to correct (1.7 n.mi.) is loaded but the site lies in the target plane, so it
  plays a small part.
- The descent stage's mass at staging is the landed LM less the ascent stage (SRC-08 masses).
- The ascent stage's inertia follows its mass through the flight software's ascent fits.
- Rendezvous (APS-103) and the CM side are out of scope.
