# Feature Specification: Launch and Earth orbit

**Feature Branch**: `aps-121-launch-earth-orbit`

**Created**: 2026-12-23

**Status**: Draft

**Input**: User description: "Roadmap story APS-121 (epic APS-120): As a player, I want to ride the
Saturn V to Earth orbit with the command module computer monitoring the boost, then check out the
spacecraft in orbit, so that the mission starts where it really started. Phase 01 of Apollo 11
becomes flyable in the command module (CM · P11), on the simplified CMC by default and Comanche055
on `c`, from lift-off (GET 000:00:00) to phase 02's start (GET 002:34:00)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ride the Saturn V to orbit with P11 (Priority: P1)

The player picks phase 01 of Apollo 11 on the mission select screen and launches it. The flight
starts on pad 39A at GET 000:00:00 with the command module computer gyrocompassing (P02). At
lift-off the computer sees the lift-off signal and starts P11 by itself: its clock zeroes, its
platform reference becomes the launch-pad orientation and the DSKY shows V06N62 (inertial velocity,
altitude rate, altitude above the pad) refreshed every 2 seconds. The Saturn V flies itself: the
roll and pitch program, the S-IC's inboard and outboard cutoffs, staging, the S-II with its
interstage and the tower jettisoned, its centre cutoff and mixture ratio shift, the S-IVB's first
burn and orbit insertion at 0:11:49, each at Apollo 11's time. The cockpit shows the boost (stage,
altitude, velocity, acceleration in g, the abort mode) and the mission log carries CAPCOM's and the
crew's calls at their times. If P11 did not start (the lift-off signal missed), the player keys V75
as the crew's backup.

**Why this priority**: the launch is what the phase is about; it is the start of the whole mission
and, once delivered, every phase of Apollo 11 can be flown.

**Independent Test**: launch phase 01, let the boost run to insertion, and compare the insertion
with the Flight Evaluation Report's: time, altitude, velocity, flight path angle and the orbit.

**Acceptance Scenarios**:

1. **Given** phase 01 is launched, **When** the clock passes 0:00:00.6, **Then** the computer is in
   P11, its clock reads from lift-off and V06N62 shows a growing velocity and altitude.
2. **Given** the boost runs, **When** each staging event's time comes (roll 13.2–31.1 s, Mach 1
   66.3 s, max Q 83.0 s, inboard cutoff 2:15.2, outboard cutoff 2:41.6, S-II ignition 2:43–2:44,
   interstage 3:12.3, tower 3:17.9, S-II centre cutoff 7:40.6, mixture ratio shift 8:18, S-II
   cutoff 9:08.2, S-IVB ignition 9:12.2, S-IVB cutoff 11:39.3), **Then** the event happens within
   2 s of Apollo 11's and is shown in the cockpit and the log.
3. **Given** insertion at 0:11:49.3, **When** the S-IVB has cut off, **Then** the spacecraft is at
   103.2 n.mi. within 1 n.mi., 25,567.9 ft/s within 15 ft/s inertial, a flight path angle within
   0.1° of 0.012°, on an orbit of about 100.4 × 98.9 n.mi. within 2 n.mi. at an inclination within
   0.1° of 32.52°.
4. **Given** P11 has not started by lift-off, **When** the player keys V75 ENTR, **Then** P11
   starts as if the lift-off signal had come.

---

### User Story 2 - Check the orbit and realign the platform (Priority: P2)

In orbit the player checks the orbit with V82 (V16N44: apogee, perigee, time of free fall), as
Collins read 101.4 by 103.6 at SECO. CAPCOM passes the delta azimuth correction (+0.22 at 0:18:42)
and recommends the P52. In the first night pass the player realigns the platform in P52 option 3 to
the REFSMMAT on Menkent (30) and Nunki (37), as Apollo 11 did from 0:45 to 0:48, with the existing
sextant and telescope: the star angle difference (N05) and the torquing angles (N93), whose Z angle
of about +0.15° comes from the gyrocompassing misalignment (Apollo 11: N05 0.01°, N93 +0.016
(voice) or +0.018 (Mission Report), +0.033, +0.152). At 1:43:57 Houston uplinks the state vector
(P00 and Accept). `j` jumps between the events: insertion, the ΔAZ call, the night pass of the P52,
the uplink, Go for TLI at 2:26:38 and the end at 2:34:00.

**Why this priority**: the checkout in orbit is the flight plan's work for the computer and gives
the player something to do after the boost.

**Independent Test**: from a flight past insertion, key V82, then jump to the night pass, fly the
P52 on Menkent and Nunki, and compare N05 and N93 with Apollo 11's.

**Acceptance Scenarios**:

1. **Given** the spacecraft in orbit, **When** the player keys V82, **Then** V16N44 shows an apogee
   and perigee within 2 n.mi. of Collins's 103.6 and 101.4 and a time of free fall.
2. **Given** the night pass, **When** the player flies P52 option 3 on Menkent and Nunki, **Then**
   N05 is under 0.05° and N93 matches Apollo 11's within 0.05° per axis, and PRO torques the gyros.
3. **Given** the player keys `j`, **When** no burn or P52 is running, **Then** the flight jumps to
   the next event and the calls between are logged.
4. **Given** 1:43:57, **When** CAPCOM asks for P00 and Accept, **Then** the uplink completes and the
   computer's state vector matches the spacecraft's.

---

### User Story 3 - Reach phase 02's start, debrief, save and replay (Priority: P3)

The phase ends at 2:34:00, where phase 02 starts. The end state is compared with phase 02's start
state: the parking orbit and the aligned platform. The debrief shows the insertion against Apollo
11's, the orbit, and the P52's star angle difference and torquing angles against Apollo 11's, with a
score. Save, resume, replay (jumps included) and NEXT hints work as in the other phases, on both
computers.

**Why this priority**: the phase joins the next; the debrief and the save tools make it practisable.

**Independent Test**: fly the whole phase on each computer and compare the end state with phase
02's start state; save, resume and replay it.

**Acceptance Scenarios**:

1. **Given** the flight reaches 2:34:00, **When** the phase ends, **Then** the spacecraft is within
   5 km and 5 m/s of phase 02's start state and the outcome says whether the platform is aligned
   (within 0.1° of the REFSMMAT).
2. **Given** the debrief, **When** the player opens it, **Then** it shows the insertion (time,
   altitude, velocity, flight path angle, orbit) and the P52's N05 and N93 beside Apollo 11's.
3. **Given** a saved flight, **When** the player resumes or replays it, **Then** it continues or
   replays exactly, jumps included.

---

### Edge Cases

- The player keys V75 after P11 has already started: the computer refuses it as Comanche does
  (alarm 1521 when P01 is asked after P11) or ignores it, without disturbing P11.
- The player keys another program during the boost: P11 ends as Comanche allows; the Saturn V still
  flies to orbit (the computer only monitors).
- The player never flies the P52: the platform keeps its insertion misalignment and drift; the
  outcome says it is not aligned and the score is lower.
- The player keys `j` during the boost or a P52: no jump, with a notice.
- V82 during the boost (Average G on): V16N44 is recomputed every 2 s.
- The terminal is too small: the existing compact layout and minimum size rules apply.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Phase 01 of Apollo 11 MUST be flyable from the mission select screen in the command
  module ("CM · P11"), on the simplified CMC by default and on Comanche055 when chosen.
- **FR-002**: The flight MUST start at GET 000:00:00 on pad 39A, the computer in P02, and MUST send
  the lift-off signal at 0:00:00.6.
- **FR-003**: On the lift-off signal (or V75 as the backup) the computer MUST start P11: zero its
  clock, set its platform reference to the launch-pad orientation and show V06N62 every 2 s.
- **FR-004**: The Saturn V MUST fly itself to orbit with its three stages, the roll and pitch
  program, the staging events at the Flight Evaluation Report's times (within 2 s) and an insertion
  within the tolerances of User Story 1, scenario 3.
- **FR-005**: The cockpit MUST show the boost: the stage, altitude, velocity, acceleration in g and
  the abort mode (I-B, I-C, II, III, IV), in place of the cruise's trajectory map during the boost.
- **FR-006**: CAPCOM's (Bruce McCandless) and the crew's calls MUST come at Apollo 11's times
  [Flight Journal]: roll program, One Bravo, Mode One-Charlie, Go for staging, inboard cutoff, tower
  jettison, guidance converged, S-IVB to COI capability, Mode IV, Go for orbit, the insertion
  velocity, the ΔAZ correction, the stations' acquisitions and losses of signal, the uplink, Go for
  TLI.
- **FR-007**: V82 MUST show V16N44 (apogee and perigee above the launch-pad radius, time of free
  fall) on both computers.
- **FR-008**: The platform MUST start with a small misalignment from gyrocompassing that P52 option
  3 on Menkent and Nunki measures as Apollo 11's torquing angles (within 0.05° per axis).
- **FR-009**: Houston MUST uplink the state vector at 1:43:57 (P00 and Accept).
- **FR-010**: `j` MUST jump to the next event (insertion, the ΔAZ call, the P52's night pass, the
  uplink, Go for TLI, the end) except during the boost or a P52.
- **FR-011**: The phase MUST end at 2:34:00 with an outcome (aligned or not) and a score on the
  insertion, the P52 and the end state's miss from phase 02's start.
- **FR-012**: The debrief MUST show the insertion, the orbit and the P52's N05 and N93 beside
  Apollo 11's.
- **FR-013**: Save, resume, replay (jumps included) and NEXT hints MUST work for the phase.
- **FR-014**: The documentation (README, crate READMEs, CHANGELOG, sources SRC-50 and SRC-51,
  roadmap with APS-121 and epic APS-120 delivered, site) MUST present the phase.

### Key Entities

- **Boost timeline**: the Saturn V's events with their times and the stage and abort mode between
  them.
- **Saturn V**: three stages with their thrust, propellant and masses, flown on its own guidance to
  the insertion state.
- **Earth-orbit ground**: CAPCOM's calls, the ΔAZ correction, the uplink and the jumps' targets.
- **Launch outcome**: aligned or not, with the insertion, the P52's results and the end miss, and a
  score.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the full-flight test on each computer, every staging event happens within 2 s of
  Apollo 11's and insertion is within 1 n.mi., 15 ft/s and 0.1° of the Flight Evaluation Report's.
- **SC-002**: In the full-flight test on each computer, the P52 on Menkent and Nunki gives N05 under
  0.05° and N93 within 0.05° of Apollo 11's per axis.
- **SC-003**: In the full-flight test on each computer, the phase ends within 5 km and 5 m/s of
  phase 02's start state, aligned, with a score of at least 90.
- **SC-004**: All nine phases of Apollo 11 can be flown from the mission select screen.
- **SC-005**: A full flight with jumps takes under 5 minutes of real time.

## Assumptions

- The Saturn V's guidance is modelled to reproduce the reported trajectory (its pitch program and
  the iterative guidance to the insertion target), not the launch vehicle digital computer itself.
- The S-IVB's venting in orbit is modelled only as far as needed to reach phase 02's start state.
- Without a source for the state at 2:34:00, phase 02's start state (the TLI ignition state coasted
  back) is the end target; the insertion state flown forward should reach it within the tolerance,
  helped by the venting model.
- The voice readback's X torquing angle (+0.016) and the Mission Report's (+0.018) are both within
  the tolerance; the debrief shows the Mission Report's.
- That Collins's "101.4 by 103.6" came from V82 is an inference (the journal does not name the
  display); V82 is the flight plan's way to check the orbit.
- The existing CM cockpit, optics, stars, P52 and debrief tools serve the phase.
- Out of scope: steering the Saturn V by hand, launch aborts and the escape tower's use, the
  countdown and gyrocompassing itself (P01/P02), the SCS/GDC checks, the PADs' contents, the SM RCS
  hot fire, V66, and the TLI preparation (phase 02).
