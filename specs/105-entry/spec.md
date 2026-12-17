# Feature Specification: Entry and splashdown

**Feature Branch**: `aps-105-entry`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Roadmap APS-105 (epic APS-100, depends on APS-114, after APS-112, ADR 0003): "As a
player, I want to fly the entry from the entry interface to splashdown, so that the crew comes
home." Acceptance: P61–P67 fly the entry with lift steering; the g-load, the blackout and the
drogue and main parachutes are shown; with no input the splashdown is within the sources'
distance of Apollo 11's.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fly Apollo 11's entry on the simplified CMC (Priority: P1)

The player picks phase 09 of Apollo 11, "Transearth & entry". It opens at 194:40:00 GET with
Columbia, still joined to its service module, coasting home on the trajectory that reaches the
entry interface (400,000 ft) at 195:03:06 GET. The player keys P61 and reads the splash target,
the predicted maximum g and the entry speed and range, PRO by PRO. P62 asks for CM/SM separation
(V50N25 00041): PRO jettisons the service module and the computer turns the command module to
its entry attitude, heat shield forward, lift vector up. P63 waits for the atmosphere: at 0.05 g
P64 takes over, rolls the lift vector to steer the range, P65 controls the exit of the skip, and
P67 steers the final phase down to 1,000 ft/s. The drogues open at 24,000 ft, the mains at
11,000 ft, and the command module splashes down in the Pacific near 13.3°N 169.15°W at about
195:18 GET.

**Why this priority**: it is the story's purpose, flyable with the default computer.

**Independent Test**: with a scripted crew (PRO at each P61 display, PRO at the separation
request, then hands off), fly the phase to splashdown and compare the landing point, the peak g
and the event times with Apollo 11's.

**Acceptance Scenarios**:

1. **Given** phase 09 is started, **When** the player keys V37E61E, **Then** the DSKY flashes
   V06N61 (splash latitude, longitude, lift vector up/down), V06N60 (maximum g, predicted
   speed, flight-path angle at entry interface) and V06N63 (range to go, entry speed, time to
   entry interface) in turn, each PRO moving on, and P62 follows.
2. **Given** P62, **When** the DSKY flashes V50N25 00041 and the player presses PRO, **Then**
   the service module separates and the command module turns to the entry attitude (V06N61 then
   V06N22 desired angles), and P63 shows V06N64 (g, speed, range to splash).
3. **Given** P63, **When** the sensed deceleration reaches 0.05 g, **Then** P64 starts and the
   computer steers the bank angle; when an up-control solution exists V16N69 shows and P65
   follows; then P67 shows V06N66, and the entry ends on a flashing V16N67 (range to go,
   latitude, longitude).
4. **Given** no player input after separation, **Then** the splashdown lies within 5 n.mi. of
   Apollo 11's landing point and the peak deceleration is between 5.5 and 7.5 g.

---

### User Story 2 - The same entry on Comanche055 (Priority: P2)

The player who chose the real command module computer (Comanche055) flies the same phase: the
real P61–P67 run with their own displays, sensing the deceleration on the accelerometers and
firing the command module's reaction control jets through the computer's jet channels to roll
the lift vector.

**Why this priority**: the second computer of the roadmap; it depends on the world and the
displays of story 1.

**Independent Test**: the scripted crew of story 1 on Comanche055 reaches splashdown with the
same bounds.

**Acceptance Scenarios**:

1. **Given** Comanche055 at the phase start, **When** the crew keys P61 and answers as in story
   1, **Then** the programs go P61, P62, P63, P64, P65, P67 (no P66) and the CM splashes down
   within 5 n.mi. of Apollo 11's landing point, peak g between 5.5 and 7.5 g.
2. **Given** Comanche055 commands roll, pitch or yaw jets, **Then** the command module's jets
   fire and turn it.

---

### User Story 3 - Watch the entry from the cockpit (Priority: P2)

During the entry the cruise instruments give way to an entry panel: the entry monitor system's
g-meter and its range-to-go counter (set to the PAD's 1,404.5 n.mi., counting down from 0.05 g)
with a trace of g against speed, the altitude, speed, flight-path angle and bank angle, the
g-load and its peak, a BLACKOUT annunciator while the plasma cuts communications (from about 17 s
to 3 min 51 s after the entry interface), and DROGUE and MAIN annunciators for the parachutes.
The map shows the ground track running to the target. CAPCOM's calls (Evans), the loss and the
recovery of the signal (Hawaii Rescue 2), the crew's "Drogues" and the splashdown come in the
event log. The jump key goes from one event to the next (separation, entry interface, drogues,
splashdown).

**Why this priority**: the roadmap asks for the g-load, the blackout and the parachutes to be
shown.

**Independent Test**: run the entry and check the panel's values against the simulation state
at the key moments (entry interface, peak g, blackout, drogues, mains, splashdown).

**Acceptance Scenarios**:

1. **Given** the entry, **When** the CM is in the plasma window, **Then** BLACKOUT shows and the
   event log reports the loss of signal, then its return.
2. **Given** the CM descends through 24,000 ft, **Then** DROGUE shows; through 11,000 ft MAIN
   shows; the descent rate settles near 32 ft/s on three mains.
3. **Given** a jump, **Then** the flight moves to the next entry event, the computer following.

---

### User Story 4 - Steer by hand and read the debrief (Priority: P3)

With the attitude control at manual the player rolls the command module with the rotational
hand controller to fly the lift vector up or down instead of the computer, as the crew could. At
splashdown the debrief lists the peak g beside Apollo 11's 6.56 g, the miss from the target and
from Apollo 11's landing point, and the drogue time; the score rewards a splashdown within
2 n.mi. of the target and a peak g below 10. Saved flights replay the entry.

**Why this priority**: play value on top of the automatic entry.

**Independent Test**: fly an entry holding lift vector down by hand and check a steeper, shorter
entry with a higher peak g; run the debrief and the replay.

**Acceptance Scenarios**:

1. **Given** manual roll, **When** the player holds the lift vector down, **Then** the peak g
   rises and the CM lands short of the target.
2. **Given** splashdown, **Then** the debrief shows peak g, miss distances and drogue time, and
   the score reflects the 2 n.mi. and 10 g criteria.
3. **Given** a saved entry, **When** it is replayed, **Then** it reaches the same splashdown.

---

### Edge Cases

- The player never separates the service module: the CSM enters as a whole, out of the
  computer's model; the flight ends at splashdown with the debrief marking the entry as failed
  (the SM's entry is not modelled).
- The player never keys P61: P63 is never started and the CM enters ballistically on its
  attitude; the debrief reports the result.
- A skip-out (the CM leaves the atmosphere again): the flight continues until it re-enters or the
  phase time runs out, and the debrief reports a miss.
- A peak above 10 g: shown in the debrief as an excessive load; the score withholds the g reward.
- Jumping during the blackout or while the parachutes deploy: the jump goes to the next event
  without skipping a deployment.
- Apollo 12 and 14 keep phase 09 as not flyable.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 09 of Apollo 11 MUST become flyable, starting at 194:40:00 GET on a coasting
  CSM whose trajectory reaches the entry interface at Apollo 11's time, place, speed,
  flight-path angle and heading (table 7-VII), and ending at splashdown. The transearth
  injection and coast are not flown; the briefing says so.
- **FR-002**: The world MUST model a rotating Earth, a standard atmosphere (density, temperature
  and speed of sound by altitude) and the CM's drag and lift from Apollo 11's trim aerodynamics
  by Mach number, the lift vector rolled about the relative wind by the CM's bank angle, the CM's
  mass from the mission report.
- **FR-003**: The CSM MUST separate into the CM and the SM on the crew's response to P62's
  separation request; after separation only the CM is flown, with its own reaction control jets
  (roll for the bank, pitch and yaw for rate damping).
- **FR-004**: The Earth landing system MUST deploy the drogues at 24,000 ft and the mains at
  11,000 ft and bring the CM to about 32 ft/s at splashdown; splashdown ends the flight.
- **FR-005**: The simplified CMC MUST run P61–P67 with Comanche055's displays and flow (story 1's
  acceptance scenarios), and entry guidance following Comanche055's phases: initial
  roll, constant drag, the range-prediction test, up-control, the ballistic phase if selected,
  and the final phase down to 1,000 ft/s, with the pad-loaded lift-to-drag ratios (0.30 and
  0.18) and the splash target 13.32°N 169.15°W.
- **FR-006**: Comanche055 MUST fly its own P61–P67: the CM's jets MUST follow its jet channels,
  the accelerometers and the IMU angles MUST reach it, and the separation MUST happen on its
  request.
- **FR-007**: The cockpit MUST show during the entry the EMS g-meter and range-to-go counter, a
  g against speed trace, altitude, speed, flight-path angle, bank angle, g-load and peak g, and
  the BLACKOUT, DROGUE and MAIN annunciators; the map MUST show the ground track and the target.
- **FR-008**: The communications blackout MUST be shown from about 17 s to 3 min 51 s after the
  entry interface on Apollo 11's trajectory, as a plasma window by altitude and speed.
- **FR-009**: The jump key MUST move the flight to the next entry event (separation, entry
  interface, drogues, splashdown) with the computer following.
- **FR-010**: With the attitude control at manual the player MUST be able to roll the CM with
  the rotational hand controller.
- **FR-011**: The event log MUST carry CAPCOM's calls, the loss and the recovery of the signal,
  the drogues and the splashdown.
- **FR-012**: The debrief MUST list the peak g (beside Apollo 11's 6.56 g), the miss from the
  target and from Apollo 11's landing point and the drogue time; the score MUST reward a
  splashdown within 2 n.mi. of the target and a peak g below 10 g.
- **FR-013**: Saved entries MUST replay to the same splashdown.

### Key Entities

- **Entry state**: the CM's position and velocity, its bank angle and rates, its mass, whether
  the SM is attached, the deceleration sensed, the peak g.
- **Atmosphere**: density, temperature and speed of sound by altitude.
- **Trim aerodynamics**: lift and drag coefficients by Mach number, reference area.
- **Earth landing system**: drogue and main parachute stages, their deployment altitudes and
  drag.
- **Entry PAD / pad load**: splash target, lift-to-drag ratios, trim angle, EMS range to go and
  entry speed.
- **Entry result**: splashdown time and place, misses, peak g, drogue and main times.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the scripted crew, both computers bring the CM down within 5 n.mi. of Apollo
  11's landing point (13.30°N 169.15°W).
- **SC-002**: The peak deceleration of those flights is between 5.5 and 7.5 g (Apollo 11:
  6.56 g).
- **SC-003**: The programs go P61 → P62 → P63 → P64 → P65 → P67, without P66, as on Apollo 11.
- **SC-004**: The drogues open between 195:11:00 and 195:13:30 GET (Apollo 11: 195:12:06.9) and
  the CM splashes down between 195:16:30 and 195:20:30 GET (Apollo 11: 195:18:35).
- **SC-005**: The blackout shown starts within 10 s and ends within 30 s of Apollo 11's PAD
  times (EI+00:17, EI+03:51).
- **SC-006**: A player reaches splashdown from the phase start in under 45 minutes of real
  time, or in a few jumps.

## Assumptions

- The transearth injection, coast and midcourse burns are not flown (out of scope); the phase
  starts after the second midcourse correction on a state fitted to table 7-VII's entry
  interface.
- Apollo 11's actual entry pad load is unverified: the lexicon's nominal LAD 0.30 and LOD 0.18
  are used, and the trim angle comes from the trim aerodynamics (α 160.06°).
- The blackout is a display window fitted to the PAD's times; the radio itself is not modelled.
- The atmosphere is the US standard atmosphere 1976 (with an exponential above 86 km); no winds.
- The SM's own entry, the apex cover, the uprighting bags, the recovery and the P37 return to
  Earth are out of scope; "Stable 2" is reported only.
- Apollo 12 and 14 keep phase 09 as "soon".

## Sources

- SRC-08 Apollo 11 Mission Report: table 7-VII, section 7.5, section 8.6.7, the mass table.
- SRC-02 Comanche055: P61-P67, REENTRY_CONTROL, CM_ENTRY_DIGITAL_AUTOPILOT, ENTRY_LEXICON.
- SRC-43 (new) Apollo Flight Journal, Apollo 11 day 9: approach and entry pages (Entry PAD,
  event times).
- SRC-44 (new) NASA TN D-7437, Apollo Experience Report – Earth Landing System.
- SRC-45 (new) NASA TN D-6725, Apollo Experience Report – Mission Planning for Apollo Entry
  (table I trim aerodynamics, guidance phases).
- SRC-46 (new) NASA TN D-5399, Entry Aerodynamics at Lunar Return Conditions (Apollo 4):
  reference area.
