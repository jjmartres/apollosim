# Research: Launch and Earth orbit

Sources: the Mission Report (SRC-08), the Saturn V Flight Evaluation Report AS-506 (new SRC-51,
"FER"), the Flight Journal's day 1 launch and Earth orbit pages (new SRC-50, "AFJ"), the Flight
Plan pages 3-i to 3-2, Comanche055 (SRC-40/SRC-02). Notes kept from the research pass (times, calls,
stations) are summarised here; the timeline itself lives in the code with its citations.

## R1. The Saturn V model

- **Decision**: a point-mass vehicle with three stages. Each stage has a thrust (vacuum, with the
  sea-level loss for the S-IC through the nozzle exit area against the atmosphere's pressure) and a
  mass flow, from FER sections 5 to 7 and the masses of section 20 (ignition, cutoff, separation).
  Events at FER table 2-2's times: lift-off 0.6 s, S-IC inboard cutoff 135.2 s (one engine of five
  off), outboard cutoff 161.6 s, separation 162.3 s (the S-IC's dry mass dropped), S-II ignition
  164.0 s, interstage 192.3 s and tower 197.9 s (their masses dropped), S-II centre cutoff
  460.6 s, mixture ratio shift 498.0 s (the thrust and flow dropped by the FER's ratio), S-II cutoff
  548.2 s, S-IVB ignition 552.2 s, then the S-IVB's cutoff by guidance (FER 699.3 s). Drag: a
  cylinder of 10.06 m diameter with a Mach-dependent drag coefficient (placeholder table, tuned so
  that max Q is about 735 psf near 83 s), through `atmosphere`.
- **Rationale**: the timed events then come at their times by construction; only the S-IVB's
  cutoff and the trajectory depend on the model, and the FER's masses and thrusts put them close.
- **Alternatives**: playing back the FER's trajectory (no time history in our sources; the CMC's
  P11 would monitor a table, not a flight).

## R2. Guidance and the insertion target

- **Decision**: the S-IC flies vertically to 13.2 s, rolls to the flight azimuth 72.058° (13.2 to
  31.1 s) and pitches over on a time-tilt programme (a polynomial in time, placeholder coefficients
  fitted so that the state at S-IC separation matches FER table 4-3: 36.0 n.mi., 9,100.7 ft/s,
  19.02°), arrested at 160 s. From 3:24 (IGM start, FER table 2-2) the S-II and the S-IVB fly a
  linear-tangent law (pitch and yaw as `atan(a + b·t)`) solved once a second by shooting a coarse
  prediction of the rest of the burn to the target's radius, radial velocity, plane and speed; the
  S-IVB cuts off when the speed reaches the target's. The **target** is FER table 4-5's insertion
  in the plane (radius 6378.165 km + 191.1 km, 7,793.1 m/s, 0.012°), in the plane of phase 02's
  start state coasted back to 0:11:49.3 with J2 (inclination 32.553°, FER 32.521°).
- **Probe (T002)**: phase 02's start state coasted back to 0:11:49.3 gives, without J2, 112.0 n.mi.,
  25,517 ft/s, 114.4 × 105.6 n.mi., 50.04°W; with J2, 106.5 n.mi., 25,553 ft/s, 112.3 × 105.3
  n.mi., 51.15°W, against the FER's 103.2 n.mi., 25,567.9 ft/s, 100.4 × 98.9 n.mi., 52.69°W. The
  difference is the S-IVB's venting, which raised the orbit during the coast (the PAO's 107 × 105.7
  at 2:08), and the stack's earlier lower orbit made up the 1.5° along the track.
- **Rationale**: the boost then ends on Apollo 11's insertion; the guidance is a simple stand-in
  for the IGM, which also cut off on velocity.
- **Alternatives**: aiming at phase 02's start coasted back (an insertion 3 n.mi. high and 15 ft/s
  slow, outside the spec's tolerances).

## R3. Earth's rotation and the pad

- **Decision**: pad 39A at 28.6084°N, 80.6041°W, 0 m altitude (to the ellipsoid; the pad is near
  sea level); the vehicle starts with the pad's velocity (ω × r) at GET 0, via `earth::local_axes`.
  Lift-off when the thrust exceeds the weight from 0.3 s (hold-down release), the lift-off signal at
  0.6 s.
- **Rationale**: the existing Earth frame and GMST give the right plane at 13:32 UTC.

## R4. The S-IVB's venting and the end state

- **Decision**: from the S-IVB's cutoff to 2:34:00 the stack coasts under the cruise's gravity
  with J2 (the parking orbit only; phase 02 keeps its point-mass Earth) plus a constant inertial
  acceleration in each of four equal spans (twelve unknowns), solved once at the cutoff so that the
  coast reaches phase 02's start state exactly: the least-norm solution, by Newton's method with
  the Jacobian taken once on a coarse coast (the Earth and J2, 20 s RK4 steps) and two corrections
  on the fine coast (about 0.3 s, once). A test checks the largest acceleration stays under
  5 mm/s². Jumps coast with it. Implementation finding: phase 02's start orbit is 112 × 105 n.mi.
  (back-coasted to the insertion), against Apollo 11's 100.4 × 98.9 at insertion, and the flight
  reaches the insertion about 146 km behind the back-coasted state along the orbit: two spans
  (six unknowns, an exact solve) needed 8.6 mm/s² back and forth; four spans at least norm peak at
  2.7 mm/s².
- **Rationale**: the MR says the low-level hydrogen venting perturbed the orbit until 2:34:38; the
  solved thrust stands in for it and absorbs the guidance's residuals.
- **Alternatives**: none that joins phase 02 within 5 km and 5 m/s.

## R5. The platform and the P52

- **Decision**: at lift-off the stable member is the launch-pad orientation (Z down, X downrange at
  72.058°) as gyrocompassing leaves it, released inertial; the REFSMMAT is the same orientation
  without the misalignment. The misalignment is set so that P52 option 3 on Menkent and Nunki at
  0:48 measures Apollo 11's torquing angles (MR table 8.6-I: +0.018, +0.033, +0.152) with the
  cruise's existing drift; the Z angle is the gyrocompassing error MR §8.6.8 describes. The P52 is
  flown with the existing optics and both computers' P52 (APS-112).
- **Rationale**: the platform then reproduces the only alignment of the phase.

## R6. P11 and the computers

- **Decision**:
  - Simplified CMC: program 02 shown at the start (the platform held); the lift-off input (a new
    `Inputs.lift_off`) or V75 starts P11: the clock zeroed (it is already GET), the REFSMMAT set,
    Average G started, V06N62 every 2 s (R1 inertial velocity ft/s, R2 altitude rate ft/s, R3
    altitude above the pad radius n.mi. in tenths). V82 shows V16N44 (HAPO, HPER above the pad
    radius in tenths of n.mi., TFF mm:ss to 300,000 ft, −59:59 when none) once (Average G off) or
    every 2 s (in P11); PRO ends it. V37E00E ends P11.
  - Comanche055: started with V37E01E after the erasable load (LAUNCHAZ 72.058° as revolutions,
    LATITUDE, AZIMUTH of ZNB, the IMU compensation zero), which coarse-aligns and goes to P02; the
    lift-off discrete is channel 30 bit 5 (read inverted by CHKCOMED); P11 then runs by itself.
    **Probe (T001)**: with LAUNCHAZ (E5,1633), LATITUDE (E5,1403) and AZIMUTH (E5,1401) loaded,
    V37E01E runs P01, which coarse-aligns (alarms 211 and 1601 until the CSM's coarse alignment
    was wired as the LM's: channel 12 bits 4 and 6, CDUXCMD–CDUZCMD while channel 14 bits 15–13)
    and goes to P02 after about 25 s; with the lift-off discrete (channel 30 bit 5, absent on the
    pad through `Crew.on_pad`) P11 starts within a second and shows V06N62. V75 is the backup.
- **Rationale**: both computers then show what Apollo 11's showed.

## R7. Ground, jumps and outcome

- **Decision**: calls at the AFJ's times (lift-off, clock, roll, One Bravo 0:00:44, Mode One-Charlie
  0:01:58, Go for staging 0:02:03, inboard cutoff, staging, tower 0:03:17, guidance converged
  0:03:44, S-IVB to COI 0:05:27, Mode IV 0:09:00, staging, SECO 0:11:42, Go for orbit 0:12:06,
  25,568 0:12:29, ΔAZ +0.22 0:18:42, the P52 readback, uplink 1:43:57–1:47:06, Go for TLI 2:26:38)
  and the stations' AOS/LOS. Jump targets after insertion: 0:18:30 (ΔAZ), 0:45:00 (the P52's night
  pass), 1:43:50 (uplink), 2:26:30 (Go for TLI), 2:34:00 (end); none during the boost or a P52.
  Outcome at 2:34:00: "Parking orbit" when the platform is within 0.1° of the REFSMMAT, else "Not
  aligned"; score 40 + insertion (30, full within the spec's tolerances) + P52 (30, full when N05
  ≤ 0.05° and the platform within 0.05° at the end).
- **Rationale**: as the other CM phases.

## Findings during implementation

- **Comanche055 on the pad**: rewinding the clock to zero after P01/P02 (`write_clock`) left P11's
  DSKY blank. The clock is left running from the set-up and TEPHEM is moved back by the keying
  and prelaunch lead instead, so the AGC's GET still reads zero at lift-off; after P11 zeroes the
  clock it reads 0.6 s behind the simulation's GET (the lift-off time), which the uplink at
  1:43:57 resyncs.
- **The roll programme** (13.2–31.1 s) turns the vehicle from the pad's 90° azimuth to the flight
  azimuth of 72.058°; the pad attitude and the pitch programme follow it, so the CDUs on the pad
  match P01's coarse alignment (outer ≈ 342°, inner 90°, middle 0°).
- **The platform's misalignment** is set at lift-off and drifts with the gyros. Fitting it from the
  P52's N93 overshot because of the marks' noise; measuring the world's misalignment vector at
  0:45 (linear in the initial error plus the drift) gave (−0.034, −0.040, −0.153)°, and both
  computers then torque within 0.02° of Apollo 11's +0.016 +0.033 +0.152.
- **V82 in orbit** differs from the truth by up to about 4 n.mi.: the CMC navigates on the
  misaligned platform from lift-off, as Apollo 11's did until the uplink. The test allows 6 n.mi.
- **The venting**: a fine Jacobian stalled the step at the cutoff for 3.3 s; a coarse coast
  (Earth and J2, 20 s RK4) for the Jacobian and two fine corrections solve it in about 0.3 s,
  and both full-flight tests end within 0.2 km and 0.3 m/s of phase 02's start.
