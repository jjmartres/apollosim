# Feature Specification: CM navigation — sextant, telescope and P52

**Feature Branch**: `aps-112-sextant`

**Created**: 2026-12-17

**Status**: Draft

**Input**: Roadmap APS-112 (epic APS-100, depends on APS-114 and APS-104, ADR 0003): "As a
player, I want to sight stars with the sextant and telescope, so that I can align the platform as
Collins did." Acceptance: the sextant and telescope views show the star catalogue; P52 aligns the
IMU from two sightings, on Comanche055 and on a simplified CMC.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Look through the optics (Priority: P1)

In the translunar cruise (phase 02 of Apollo 11) the player opens the optics view. The scanning
telescope shows a wide patch of sky (60°) and the sextant a narrow one (1.8°, magnified 28×)
around its star line of sight, both following the optics' shaft and trunnion angles. The 37
navigation stars of the computer's catalogue show with their codes, over a background of the
bright stars; the Earth, the Moon and the Sun show where they are, and the Sun's glare hides the
stars near it. With the optics mode switch at MANUAL the player drives the shaft and trunnion
with the optics hand controller, at a slow and a fast rate, and reads their angles.

**Why this priority**: without the optics nothing can be sighted; it is also the roadmap's first
acceptance criterion.

**Independent Test**: open the cruise, open the optics view, drive the optics onto a known star
and check that it sits at the reticle centre at the angles the geometry predicts.

**Acceptance Scenarios**:

1. **Given** the cruise is running, **When** the player toggles the optics view, **Then** the
   trajectory map gives way to the telescope view with the reticle, the visible navigation stars
   labelled with their octal codes, bright background stars and the optics angles; a second
   toggle shows the sextant view, a third the map again.
2. **Given** the optics at MANUAL, **When** the player drives the shaft or trunnion, **Then** the
   view turns accordingly at the chosen rate, the trunnion stays within 0–90° and the shaft
   within ±270°.
3. **Given** the optics mode switch at ZERO for 15 s, **Then** shaft and trunnion return to zero.
4. **Given** a star within 15° of the Sun, **Then** it is not drawn (glare).

---

### User Story 2 - Realign the platform with P52 on the simplified CMC (Priority: P1)

The IMU platform drifts slowly from the start of the phase, as a real one does. At GET 24:02,
before MCC-2, Houston calls for a P52 and the jump key brings the spacecraft there, at the P52
and optics cal attitude read up by McCandless (roll 330.5, pitch 086.3, yaw 000.0). The player
keys P52 and follows the computer: option 3 (V04N06, PRO), V50N25 00015 (ENTR: the crew picks
the stars), star code on V01N70 (36, Vega — the codes are octal: catalogue star 30), the computer drives the optics to the star
(V06N92, optics at CMC), the player switches to MANUAL, centres the star in the sextant and
presses MARK (V51, then V50N25 00016 PRO, V01N71 PRO); the same for the second star (37, Nunki: catalogue star 31).
The computer shows the star angle difference (V06N05, PRO) and the gyro torquing angles (V06N93,
PRO torques the gyros), then V50N25 00014 (ENTR ends). The platform is aligned again.

**Why this priority**: it is the story's purpose, flyable with the default computer.

**Independent Test**: with a scripted crew, run P52 at 24:02 and compare the platform's
misalignment before and after.

**Acceptance Scenarios**:

1. **Given** the cruise at 24:02 with the drifted platform (about −0.49°, −0.19°, −0.02° in X,
   Y, Z), **When** the crew completes P52 option 3 on two stars, **Then** N93 shows torquing
   angles close to the drift, and after torquing the residual misalignment is below 0.02°.
2. **Given** marks with the star centred, **Then** N05 shows a star angle difference of at most
   0.02°; **Given** a mark made far off the star, **Then** N05 shows the larger difference and
   the crew can ENTR to redo the sightings without torquing.
3. **Given** an invalid star code (over 45 octal), **Then** OPR ERR lights and V01N70 is shown
   again.
4. **Given** P52 done, **When** MCC-2 is flown, **Then** it is within 2 ft/s and 0.6° of its PAD;
   **Given** P52 skipped, **Then** MCC-2 is flown on the drifted platform and is off by about
   half a degree.
5. **Given** MARK REJECT after a mark, **Then** V51 asks for a new mark.

---

### User Story 3 - The same P52 with Comanche055 (Priority: P2)

With Comanche055 chosen, the same P52 runs on the real program: the optics count into its
optics CDUs, the auto optics drive the sextant, MARK reaches it as on board, and its gyro
torquing turns the platform.

**Why this priority**: the roadmap asks for both computers; it builds on stories 1 and 2.

**Independent Test**: the scripted crew's P52 with Comanche055, same checks as story 2.

**Acceptance Scenarios**:

1. **Given** Comanche055 in the cruise at 24:02, **When** the crew keys P52 option 3 on Vega and
   Nunki, **Then** the program drives the optics toward each star, accepts the marks, shows N05
   and N93 and torques the platform, leaving a residual below 0.02°.
2. **Given** the phase started with Comanche055, **Then** its optics are zeroed by the set-up
   (no alarm 120 when the auto optics run).

---

### User Story 4 - The P52 in the debrief and the replay (Priority: P3)

The debrief lists the P52: the stars, the star angle difference and the torquing angles beside
Apollo 11's (stars 36 and 37, N05 all balls, N93 −0.493, −0.191, −0.024), and the score rewards
a P52 whose star angle difference is within 0.05°. CAPCOM's calls around the P52 appear in the
log. A saved flight replays the optics, the switch positions and the marks exactly.

**Why this priority**: completes the phase's feedback loop.

**Independent Test**: fly a P52, save, resume and replay; check the debrief lines.

**Acceptance Scenarios**:

1. **Given** a P52 flown, **When** the debrief opens, **Then** it shows the P52 line beside
   Apollo 11's and the score includes the P52 reward.
2. **Given** a recording with optics moves and marks, **When** it is replayed, **Then** the
   result is identical to the bit.

### Edge Cases

- MARK pressed when the computer does not ask for a mark: ignored by the simplified CMC (as the
  real one ignores it outside R53).
- The optics driven against their stops: they stop there.
- The star chosen hidden by the Earth, the Moon or the Sun's glare: it is not drawn; the
  sighting can still be marked (the computer does not know), giving a poor N05.
- P52 keyed without a REFSMMAT: does not happen in the cruise (the platform is aligned at start).
- Jumping (`j`) during a P52: the jump is refused while the computer waits for a mark.
- The TVC and the optics share their drive counters: the optics are not driven during a burn.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The cruise MUST offer a P52 event at GET 24:02:00 as a jump target before MCC-2's
  PAD read-up, with CAPCOM's call, placing the spacecraft at the P52 and optics cal attitude
  [SRC-41 GET 022:55:09, 024:02:10].
- **FR-002**: The IMU platform MUST drift from the phase's start at a constant rate fitted so
  that its misalignment at 24:16 equals Apollo 11's N93 (−0.493°, −0.191°, −0.024° in X, Y, Z)
  [SRC-41 GET 024:16:22]; the drift MUST affect what the IMU reports and so the burns.
- **FR-003**: The optics MUST be modelled as a shaft and a trunnion with the star line of sight
  of the sextant and the telescope's field around the same direction, with Comanche055's
  geometry [SRC-02]; shaft ±270°, trunnion 0–90°.
- **FR-004**: The optics mode switch MUST have ZERO, CMC and MANUAL; at ZERO for 15 s the optics
  return to zero; at MANUAL the optics hand controller drives them at a slow and a fast rate; at
  CMC the computer drives them.
- **FR-005**: MARK and MARK REJECT MUST be crew inputs reaching the computer.
- **FR-006**: The optics view MUST show the telescope (60°) or the sextant (1.8°) field with the
  reticle, the 37 navigation stars with their octal codes, bright background stars to about
  magnitude 3.5 from a public-domain catalogue, the Earth, the Moon and the Sun, hiding stars
  within 15° of the Sun, and the shaft and trunnion angles.
- **FR-007**: The simplified CMC MUST run P52 option 3 with Comanche055's DSKY flow: V04N06,
  V50N25 00015 (ENTR; the automatic star pair is not offered), V01N70, the automatic optics drive
  with V06N92 when the switch is at CMC, V51, V50N25 00016, V01N71, then V06N05, V06N93 and V50N25
  00014; it MUST compute the star angle difference and the torquing angles from the marks and
  torque the gyros.
- **FR-008**: Comanche055 MUST run its own P52 with the optics wired as on board: the optics
  CDUs (shaft and trunnion counts), the optics drive commands, the mode switch, MARK and MARK
  REJECT with their interrupt, and the gyro torquing (one pulse 0.618″, 3200 pulses a second);
  its set-up MUST leave the optics zeroed [SRC-02].
- **FR-009**: Gyro torquing MUST turn the simulated platform by the commanded angles.
- **FR-010**: The debrief MUST list the P52 beside Apollo 11's, and the score MUST reward a P52
  with a star angle difference within 0.05°.
- **FR-011**: Optics inputs, switch positions and marks MUST be recorded so that a saved flight
  replays and resumes exactly.
- **FR-012**: A jump MUST be refused while a P52 waits for a mark, with a notice.
- **FR-013**: The optics MUST NOT be driven by the computer while the SPS's TVC is enabled.

### Key Entities

- **Optics**: shaft and trunnion angles, mode switch position, hand controller input, the star
  line of sight in body axes.
- **Platform drift**: the rate about each stable-member axis; the accumulated misalignment.
- **Mark**: the time, the optics angles and the IMU gimbal angles when MARK was pressed, the star
  code.
- **Alignment result**: the two stars, the star angle difference, the torquing angles, the
  residual misalignment.
- **Sky catalogue**: the 37 navigation stars (codes 01–45 octal) and the background stars
  (direction, magnitude).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the scripted crew, both computers complete P52 option 3 on Vega and Nunki with
  a star angle difference of at most 0.02°.
- **SC-002**: After torquing, the platform's residual misalignment is below 0.02° (from about
  0.5°), for both computers.
- **SC-003**: After a P52, MCC-2 is flown within 2 ft/s and 0.6° of its PAD and the phase ends on
  course, for both computers.
- **SC-004**: The optics view keeps the cockpit within the existing rendering budget (8 ms a
  frame in release builds).
- **SC-005**: A recorded flight with a P52 replays to an identical outcome and debrief.

## Assumptions

- The maneuver to the P52 attitude is not flown: the jump places the spacecraft there.
- Only the sextant's star line of sight is modelled; the landmark line, the optics calibration,
  P23, P51, P52 options 1, 2 and 4 and the coarse alignment are out of scope, as is the passive
  thermal control roll.
- The drift is a placeholder fitted to Apollo 11's N93 at 24:16, constant from the start (the
  real platform had been realigned at about 5:35 and 9:22 to other REFSMMATs, which the phase
  does not model).
- The bright-star background comes from the Yale Bright Star Catalogue (public domain), a new
  source; the sextant's 28× magnification and the fields of view are from the CSM documentation
  where found, otherwise placeholders named in the research.
- The simplified CMC does not offer the automatic star pair; ENTR at V50N25 00015 goes to the
  crew's choice.
- Keys for the optics (view toggle, mode switch, hand controller, MARK, MARK REJECT) are chosen
  among the free keys and listed in the help.

## Sources

- SRC-41 (Apollo Flight Journal, with the page 04nav-housekeep): the P52s, stars, N05, N93,
  attitude and calls.
- SRC-02 (Comanche055): P51-P53, R52–R55, STAR_TABLES, T4RUPT (optics drive), MARKRUPT, IMU
  mode switching (gyro torquing), the channels.
- SRC-01 / sky::CATALOGUE: the 37 navigation stars (same table).
