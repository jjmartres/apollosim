# Feature Specification: Rendezvous with Columbia

**Feature Branch**: `aps-103-rendezvous`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Roadmap APS-103 (epic APS-100, depends on APS-102): "As a player, I want to chase
Columbia from insertion to station-keeping, so that I fly the whole way back to the command
module."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Eagle catches Columbia (Priority: P1)

On the mission select screen the player picks Apollo 11's phase 08, "Rendezvous & docking", and
launches it. Eagle is in lunar orbit at 124:51:00, twenty minutes after insertion, in its 47.3 by
9.5 n.mi. orbit, with Columbia ahead and above in its 62.4 by 56.6 n.mi. orbit. The computer idles
in P00. As Aldrin did, the player selects P20: the LM turns its front toward Columbia, the
rendezvous radar locks on and the computer tracks. The player then selects P32 and loads the
PAD read up by Houston (CSI at 125:19:34.70, TPI at 126:57:00); the computer computes the
coelliptic sequence initiation burn, about 51.5 ft/s posigrade. At the burn time the player
translates with the thrust/translation controller until the velocity still to be gained, shown on
the DSKY in body axes, is near zero. P33 computes and the player flies the constant differential
height burn; P34 finds the terminal phase initiation time on the 26.6° elevation angle and its
burn; P35 computes the two midcourse corrections fifteen and thirty minutes later. Then the player
brakes on the radar's range and range rate, as the crew did on their braking gates, until Eagle
holds station near Columbia. The flight ends in station-keeping.

**Why this priority**: this is the story: Eagle flies all the way back to the command module.

**Independent Test**: fly the rendezvous with either computer, keying only the checklist steps
above, and check that Eagle ends within station-keeping distance of Columbia, with burns close to
Apollo 11's.

**Acceptance Scenarios**:

1. **Given** the rendezvous phase is launched with the simplified computer, **When** the crew
   keys P20, then P32 with the PAD, P33, P34 and P35, answers PRO where asked and nulls each burn
   with translations, then brakes on the gates, **Then** Eagle is within 200 ft of Columbia with
   a relative speed below 1 ft/s before 128:15:00.
2. **Given** the same with Luminary099, **When** the crew does the same, **Then** the flight
   software's own P20, P32, P33, P34, P35 and RCS thrusting program bring Eagle to station-keeping
   by the same time.
3. **Given** either computer, **When** the burns are computed, **Then** CSI is within 5 ft/s of
   51.5 ft/s, CDH's total within 8 ft/s of 19.9 ft/s, TPI's total within 6 ft/s of 25.1 ft/s and
   each midcourse correction below 5 ft/s.
4. **Given** station-keeping is reached, **When** the flight ends, **Then** the outcome is
   "Station-keeping".

---

### User Story 2 - The rendezvous radar and the hand controllers (Priority: P2)

The LM carries what the crew used: a rendezvous radar that finds Columbia when its antenna points
close enough to it and it is within range, then tracks it and measures range, range rate and the
line-of-sight angles; a thrust/translation controller that fires the RCS jets to move the LM along
its body axes without turning it. The computer drives the antenna and reads the radar as the real
one did. During the rendezvous the tapes show the radar's range and range rate, the DSKY the
nouns the crew called up, and the window Columbia, a small bright shape that grows as Eagle
closes in.

**Why this priority**: the chase is flown on these instruments; without them there is nothing to
fly.

**Independent Test**: drive the radar and the translations in isolation, and look at the cockpit
during a flight.

**Acceptance Scenarios**:

1. **Given** the antenna points within its beam of Columbia and Columbia is within 400 n.mi.,
   **When** the computer enables tracking, **Then** the radar locks on, reports data good, and
   its range and range rate match the true ones within the radar's resolution.
2. **Given** the antenna points away from Columbia, or Columbia is beyond range or hidden by the
   Moon, **When** the radar is read, **Then** it reports no data.
3. **Given** the LM at rest in attitude hold, **When** the player translates forward, **Then** the
   LM gains speed along its +Z axis and its attitude changes by less than a degree.
4. **Given** the rendezvous under way, **When** the player looks at the cockpit, **Then** the
   tapes read range and range rate, and Columbia appears in the window when it is in the field of
   view.

---

### User Story 3 - Debriefed against Apollo 11 (Priority: P3)

After the flight the debrief lists each burn, its time and size, against Apollo 11's from the
mission report; charts range and range rate against the crew's call-outs, and the RCS propellant;
and scores the rendezvous. CAPCOM speaks Ron Evans' calls and Columbia Mike Collins'. The flight
can be saved, resumed and replayed like the other phases.

**Why this priority**: it closes the loop for the player, as the descent's and the ascent's
debriefs do.

**Independent Test**: fly the rendezvous, open the debrief, save and reload the flight.

**Acceptance Scenarios**:

1. **Given** a finished rendezvous, **When** the debrief opens, **Then** it shows CSI, CDH, TPI
   and the two midcourse corrections with their times and velocity changes beside Apollo 11's,
   the outcome and a score.
2. **Given** the flight under way, **When** a sourced event comes (a burn done, a time in the
   transcript), **Then** CAPCOM or Columbia speaks the matching call.
3. **Given** a rendezvous saved mid-flight, **When** it is resumed, **Then** it continues
   bit-for-bit from where it stopped, still a rendezvous.

---

### Edge Cases

- The player never selects P20: the radar stays off and nothing locks on; the burns can still be
  computed from the computer's state vectors.
- The antenna points away or Columbia is behind the Moon: the radar loses lock and reports no
  data until it is pointed again.
- The player skips a burn or flies it badly: the next program computes from where Eagle is; if
  station-keeping is not reached by 128:15:00 the outcome is "Missed rendezvous".
- The RCS runs dry: the outcome is "Missed rendezvous".
- Eagle's orbit meets the Moon: the outcome is a crash.
- The player translates with no program running: the LM moves; nothing else happens.
- Warp is raised during a burn: the burn goes on at the higher rate, as the player chose.
- A saved rendezvous is loaded for a mission without a rendezvous: the file is refused, naming
  the line.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 08 "Rendezvous & docking" MUST be flyable for Apollo 11; for Apollo 12 and 14
  it stays "coming soon".
- **FR-002**: The phase MUST start at 124:51:00 GET with Eagle in its post-insertion orbit
  (47.3 by 9.5 n.mi.), Columbia in its orbit (62.4 by 56.6 n.mi.) in the same plane, placed so
  that the nominal coelliptic sequence follows (CSI near 125:19:35, CDH near 126:17:46, TPI near
  127:03:30), with the ascent stage's masses at insertion (5,928.6 lb, 402 lb of ascent
  propellant) and the RCS propellant left after the ascent, and the computer in P00.
- **FR-003**: Columbia MUST coast on its orbit under the same lunar gravity as Eagle; it makes no
  burns.
- **FR-004**: A rendezvous radar MUST measure Columbia's range, range rate and line-of-sight
  angles when locked on; it locks on only when its antenna points within its beam of Columbia,
  Columbia is within 400 n.mi. and not hidden by the Moon, and the computer has enabled tracking;
  it then follows Columbia while the angles stay within the antenna's limits.
- **FR-005**: The computer MUST be able to point the antenna (designation), enable tracking and
  read the radar's data and its data-good signal.
- **FR-006**: A thrust/translation controller MUST let the player translate the LM in six
  directions along its body axes with the RCS jets; the computer sees its position and fires the
  translation jets.
- **FR-007**: The simplified computer MUST provide P20 (rendezvous navigation: point the LM's front
  at Columbia, designate and track with the radar, show range, range rate and angle), P32 (CSI),
  P33 (CDH), P34 (TPI, its time found on the elevation angle), P35 (midcourse corrections) and
  RCS thrusting with the velocity still to be gained in body axes, with the nouns the crew used
  (the burn time, the TPI time, the elevation angle, the burn in local vertical axes, the velocity
  to be gained in body axes, range and range rate).
- **FR-008**: Luminary099 MUST run its own P20, P32, P33, P34, P35 and RCS thrusting program on the
  emulator, with the radar and the hand controllers wired to it as hardware.
- **FR-009**: During the rendezvous the tapes MUST show the radar's range and range rate (no data
  when the radar has none).
- **FR-010**: The out-the-window view MUST show Columbia where it is, as a small bright shape that
  grows as Eagle nears it.
- **FR-011**: Time warp MUST go beyond ×10 (×50 and ×100) so the long coasts can be shortened.
- **FR-012**: The flight MUST end in "Station-keeping" when Eagle is within 200 ft of Columbia with
  a relative speed below 1 ft/s; in "Missed rendezvous" at 128:15:00 or when the RCS runs dry; in a
  crash if Eagle meets the Moon.
- **FR-013**: CAPCOM MUST speak Evans' calls and Columbia Collins' calls at their sourced events.
- **FR-014**: The debrief MUST list CSI, CDH, TPI and both midcourse corrections (time, velocity
  change) beside Apollo 11's, chart range, range rate and RCS propellant against Apollo 11's
  call-outs, give the outcome and score the rendezvous.
- **FR-015**: Saved flights MUST record the rendezvous phase and resume bit-for-bit.
- **FR-016**: Every historical value MUST cite its source (SRC-08 for the burns and orbits, SRC-39
  for the PAD, the call-outs and the calls, SRC-01 for the flight software).

### Key Entities

- **Columbia**: the command module, a point coasting on its orbit; its position and velocity.
- **Rendezvous radar**: antenna angles (shaft and trunnion), lock, range, range rate, data good.
- **Translation command**: the hand controller's position on each body axis (minus, centre,
  plus).
- **Burn**: a manoeuvre of the sequence: name, time of ignition, velocity change in local vertical
  axes; Apollo 11's values to compare with.
- **Rendezvous outcome**: station-keeping or missed, with the range and relative speed at the end.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the scripted crew, both computers reach station-keeping before 128:15:00
  (Apollo 11: 127:52:05).
- **SC-002**: With both computers, CSI is within 5 ft/s of 51.5 ft/s, CDH within 8 ft/s of
  19.9 ft/s, TPI within 6 ft/s of 25.1 ft/s and each midcourse below 5 ft/s.
- **SC-003**: The radar locks on within a minute of P20 pointing the LM at Columbia, and its range
  is within 1 % of the true range while locked.
- **SC-004**: A translation changes the LM's attitude by less than 1° per 1 ft/s gained.
- **SC-005**: Columbia's orbit stays 62.4 by 56.6 n.mi. within 0.1 n.mi. over the whole flight.
- **SC-006**: A player can shorten the three hours of the flight to under five minutes of coasting
  at the highest warp.

## Assumptions

- Docking, the command module's computer and burns, VHF ranging, the abort guidance system and
  the platform alignment are out of scope; Eagle and Columbia are coplanar (Apollo 11's −1 ft/s
  out of plane is left out).
- The phase starts at 124:51:00 from a sourced orbit rather than from the end of the ascent
  flight, as each phase starts from its own initial conditions.
- Columbia's position along its orbit at the start is placed so that the nominal sequence
  reproduces Apollo 11's times; its line of apsides is chosen so that CDH is not zero, as
  Columbia's ellipticity made it in flight.
- With no player input other than the checklist keys and the translations, nothing burns: the
  scripted test crew is what flies the burns and the braking "with no input".
- The braking gates are the usual range/range-rate schedule (e.g. 30 ft/s at 1.5 n.mi., 20 ft/s
  at 1 n.mi., 10 ft/s at 0.5 n.mi., 5 ft/s at 1,000 ft) and the crew's call-outs.
