# Feature Specification: Lunar surface

**Feature Branch**: `aps-124-lunar-surface`

**Created**: 2026-12-23

**Status**: Draft

**Input**: Roadmap story APS-124 (epic APS-120): "As a player, I want to live Eagle's stay at
Tranquility Base on the computer's side, so that the landing and the lift-off are joined." Phase 06
of Apollo 11, today "coming soon", becomes flyable in the lunar module.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Align the platform on the stars (Priority: P1)

The player launches Apollo 11's phase 06. Eagle stands at Tranquility Base at GET 102:46:00, a few
seconds after touchdown, the computer in P00. Houston calls "Stay for T1" at 102:47:06 and
"Stay for T2" at 102:51:45. The player then flies the first lunar surface alignment as Buzz Aldrin
did: P57 with the REFSMMAT option and the two-star technique, on Rigel and Navi. For each star the
player turns the alignment optical telescope (AOT) to the detent the computer suggests, turns the
reticle's cursor line onto the star and reads its angle, turns the spiral onto the star and reads
its angle, presses MARK, and loads the two angles. The computer shows the star angle difference
(N05) and the torquing angles (N93); PRO torques the gyros.

**Why this priority**: it is the phase's core: the surface alignment is the computer work of the
stay, and the AOT is a new instrument.

**Independent Test**: launch phase 06, key P57, sight Rigel and Navi, read N05 and N93.

**Acceptance Scenarios**:

1. **Given** phase 06 launched, **When** it starts, **Then** the clock reads 102:46:00, Eagle is
   at rest at the site and the computer is in P00; CAPCOM calls T1 and T2 at Apollo 11's times.
2. **Given** P57 with option 3 and technique 2, **When** the player sights two stars with the AOT
   as the computer asks, **Then** the star angle difference is under 0.1° when the sightings are
   read to the reticle's precision, and the torquing angles show the platform's misalignment.
3. **Given** a star outside the AOT's field at the chosen detent, **When** the player looks for it,
   **Then** it is not seen, and the computer's acquisition aid names a detent where it is.
4. **Given** either computer (simplified or Luminary099), **When** the alignment is flown,
   **Then** the DSKY sequence is Luminary's and the results agree within 0.05°.

---

### User Story 2 - Through the EVA and the rest to the lift-off alignment (Priority: P2)

After the first alignment the player presses `j` through the stay's events: Stay for T3
(104:21:16), the EVA (depress, the hatch open at 109:07:33, the first step at 109:24:15, the hatch
closed at 111:39:13, the jettison and repress), the rest (114:53 to 121:40). After the rest the
player flies the drift check, P57 with one star (Capella) and gravity: the torquing angles show
how far the gyros drifted in seventeen hours (Apollo 11: about 0.7° on each axis). Houston reads
up the ascent PAD at 122:51:36 and the CSI PAD at 122:54:52. The player flies the lift-off
alignment, P57 with the landing site option and one star plus gravity, which turns the platform to
the lift-off orientation. The phase ends at 124:18:00, where phase 07 starts.

**Why this priority**: it joins the landing to the lift-off; needs the alignment first.

**Independent Test**: after the first alignment, jump to the drift check, fly it, fly the lift-off
alignment, jump to the end, read the debrief.

**Acceptance Scenarios**:

1. **Given** the first alignment done, **When** the player jumps, **Then** each jump lands on the
   next event of the timeline, the log shows the events passed, and no jump passes an alignment
   still to fly.
2. **Given** the rest over, **When** the player flies the drift check, **Then** the torquing
   angles are within 0.1° of Apollo 11's (−0.699, +0.695, −0.628) for a sighting read to the
   reticle's precision.
3. **Given** the lift-off alignment flown, **When** the phase ends at 124:18:00, **Then** the
   platform is within 0.1° of the lift-off orientation and the LM has phase 07's masses at the
   site; the debrief shows each alignment's N05 and N93 against Apollo 11's.
4. **Given** the lift-off alignment not flown by 124:18:00, **When** the phase ends, **Then** the
   outcome is "Not aligned" with the platform's misalignment.

---

### User Story 3 - Guidance and fidelity (Priority: P3)

The NEXT line guides each step (P57's displays, the AOT detent, the cursor and spiral, MARK, the
loads, the jumps), the log shows CAPCOM's calls and the timeline's events at Apollo 11's times,
the AOT view shows the stars in the sky at the site as the Moon turns, and save, resume and replay
work as in the other phases.

**Why this priority**: comfort and fidelity on top of a playable phase.

**Independent Test**: follow only the NEXT line from the start to the end; save and resume halfway.

**Acceptance Scenarios**:

1. **Given** any moment of the phase, **When** an action is expected, **Then** the NEXT line names
   it with its exact keys and, in a sighting, the detent and the angles to aim for.
2. **Given** a flight saved during the drift check, **When** it is resumed, **Then** it continues
   from the same state and time.
3. **Given** the AOT at a detent, **When** an hour passes, **Then** the stars have moved by the
   Moon's rotation (about half a degree an hour) and the computer's acquisition aid follows them.

---

### Edge Cases

- The player marks before turning the cursor or spiral onto the star: the sighting is off by the
  error and the star angle difference shows it; V32 recycles the sightings.
- The player chooses a star the computer cannot see from any detent: the computer flashes alarm
  404 (Luminary) and asks for another star.
- The player skips the first alignment and jumps: the jumps stop before the first alignment is
  flown; the drift check then shows the misalignment since landing.
- The player never flies the lift-off alignment: the phase ends at 124:18:00 "Not aligned".
- The player keeps the default (simplified) computer or chooses Luminary099: both follow
  Luminary's P57 display flow.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 06 of Apollo 11 MUST be selectable and flyable in the lunar module, shown as
  "LM · P57" on the mission select screen.
- **FR-002**: The phase MUST start at 102:46:00 with Eagle at rest at the landing site, phase 07's
  masses aboard, the computer in P00, and end at 124:18:00.
- **FR-003**: CAPCOM MUST call Stay for T1, T2 and T3, P00 and Accept with the state vector
  uplinks, the ascent PAD and the CSI PAD at Apollo 11's times; the EVA and the rest MUST be
  timeline events in the log.
- **FR-004**: Both computers MUST fly P57 with options 3 and 4 and techniques 2 and 3: option and
  technique (V04N06/V05N06), alignment time (V06N34), gravity (V06N04), sightings (V01N71, V54N71,
  V06N79), star angle difference (V06N05), torquing angles (V06N93) and landing site (V06N89).
- **FR-005**: The AOT MUST be an instrument: six detents at 45° elevation, a 60° field, a reticle
  whose cursor and spiral the player turns and reads, MARK X and MARK Y, the computer's catalogue
  stars and the bright stars at their places in the sky at the site.
- **FR-006**: The platform MUST stay inertial (the site turns under it with the Moon), drift as
  Apollo 11's gyros did (about 0.7° per axis in seventeen hours), sense the lunar gravity and be
  torqued by the computer.
- **FR-007**: `j` MUST jump to the next event of the timeline (the T2 call, the first alignment,
  the T3 call, each EVA event, the end of the rest, the drift check, the PADs, the lift-off
  alignment, the end); never past an alignment still to fly, nor during a P57.
- **FR-008**: The phase MUST end at 124:18:00; the outcome MUST be "Ready for lift-off" when the
  platform is within 0.1° of the lift-off orientation, else "Not aligned"; the debrief MUST show
  each alignment's star angle difference and torquing angles against Apollo 11's and the
  platform's final misalignment.
- **FR-009**: The NEXT line, save, resume and replay MUST cover the phase as in the other phases.

### Key Entities

- **Surface alignment**: the option, technique, stars, sightings, star angle difference and
  torquing angles, as flown and as Apollo 11 flew them.
- **AOT**: the detent, the reticle's cursor and spiral angles, the stars in the field.
- **Platform**: its orientation against the site, the gyro drift and the torquing applied.
- **Timeline event**: a time, a call or event, and whether a jump may land on it.
- **Outcome**: Ready for lift-off or Not aligned, with the final misalignment.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A player following the NEXT line flies the whole phase on either computer and ends
  "Ready for lift-off", the platform within 0.1° of the lift-off orientation.
- **SC-002**: Sightings read to the reticle's precision give a star angle difference under 0.1°.
- **SC-003**: The drift check's torquing angles are within 0.1° of Apollo 11's.
- **SC-004**: With the jumps, the phase takes under 20 minutes of play.
- **SC-005**: Every CAPCOM call and timeline event of the phase comes within 5 seconds of its
  Apollo 11 time.

## Assumptions

- Houston always says Stay; the stay/no-stay choice and the T3 ignition are not flown.
- The first gravity-only P57 (103:05) and the Rigel-plus-gravity P57 (104:03) are left out; the
  three flown are the two-star alignment, the drift check and the lift-off alignment.
- The LM's P22 tracking of Columbia, the CSM's landing site tracking, the AGS alignment, the LGC
  self-test, the V74 dump and the partial power-down are out of scope; the computer stays in P00
  between the alignments.
- The EVA is only its timeline; nothing is flown outside the cabin.
- The simulated Moon keeps not rotating for the bodies (the LM stays at the site); the Moon's
  rotation appears as the platform's turn against the site and the sky's motion.
- Phase 07 keeps its own start; this phase reports how close it ends to it.
