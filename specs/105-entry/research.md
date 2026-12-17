# Research: Entry and splashdown

## R1 · The entry as a phase of the command module's flight

- **Decision**: `FlightPhase::Entry` flown by `cruise::Cruise` (the CM's flight type since
  APS-104): same computers (`CmComputer`), DSKY, recordings, resume, replay and debrief; the
  world gains the CSM-alone and CM-alone stages, the atmosphere and the landing system.
- **Rationale**: the cruise already carries everything a CM flight needs; a separate flight type
  would duplicate the app's plumbing.
- **Alternatives**: a new `entry::Flight` beside `Cruise` — more code for no gain.

## R2 · Start state [SRC-08 table 7-VII, table 3-I]

- Entry interface 195:03:05.7 GET: geodetic 3.19°S 171.96°E (the OCR's "deg south" for the
  latitude; table 7-VI's EI after MCC-2 also gives 3.17°S 171.99°E), 400,000 ft, 36,194.4 ft/s
  space-fixed, −6.48° space-fixed flight path, heading 50.18°. The state is built with
  `earth::from_flight` at that time and coasted back (gravity of the Earth, the Moon and the
  Sun) to 194:40:00, as `start_state` does for TLI.
- Masses: the CSM before separation 26,656.5 lb, the CM after 12,107.4 lb, 12,095.5 lb at entry,
  11,603.7 lb at drogues, 11,318.9 lb at mains, 10,873.0 lb at landing; CM inertias at entry
  Ixx 6,253, Iyy 5,463, Izz 4,994 slug·ft² [SRC-08 mass properties table].
- The CSM's attitude at the start: the entry attitude's neighbourhood (heat shield forward);
  the maneuvers before P62 are not flown.

## R3 · Atmosphere [US Standard Atmosphere 1976]

- **Decision**: the seven layers to 86 km geopotential (base temperatures and lapse rates of
  the standard), pressure by the hydrostatic layer formulas, density ρ = p/(R T), speed of sound
  √(γ R T) with γ 1.4, R 287.053; above 86 km an exponential density from the 86 km value with a
  scale height fitted to the 1976 table at 120 km (placeholder: 0 above 150 km). No winds.
- **Rationale**: the standard is public, small and smooth; the entry's density errors are well
  under the guidance's corrections.

## R4 · Aerodynamics [SRC-45 table I, SRC-46]

- Trim CL and CD by Mach, linear interpolation between the rows of table I (Mach > 29.5, 10, 4,
  3, 2, 1.2, 0.9, 0.4; held outside); reference area 129.35 ft²; trim α 160.06° hypersonic.
- Forces: drag against the relative wind (velocity less ω×r); lift perpendicular to it, in the
  plane of the wind and the body Z axis, turned by the bank (the body roll about the wind).
- Attitude: the CM is a rigid body; the aerodynamics add a restoring moment toward trim in pitch
  and yaw (stiffness proportional to dynamic pressure, with damping), placeholder fitted for a
  short period of a few seconds at peak q; roll is free (jets only), as the real CM.
- The lift side: the c.g. offset (+Z, 5.9 in at entry, SRC-08) trims the CM with the lift
  toward +Z body; checked against Comanche's CM/POSE roll (lift-up roll 0 at the PAD's 0.05 g
  attitude) in the wiring test.

## R5 · CM reaction control [SRC-02 CM_ENTRY_DIGITAL_AUTOPILOT]

- 12 jets, 93 lbf each (handbook value, placeholder), two systems; the entry DAP's codes:
  channel 5 +P 00005, −P 00012, +Y 00120, −Y 00240; channel 6 +R 00005, −R 00012. The emulator
  keeps decoding channels 5 and 6 to jet numbers (`CSM_JETS`); in the `Cm` stage the simulation
  maps each channel bit to the CM jet couple it drives (the RCS transfer rewires the same
  outputs). Moment arms are placeholders chosen so that the roll acceleration matches the
  entry DAP's assumption.
- The simplified CMC's entry DAP writes the same bits.

## R6 · Separation

- **Decision**: the SM separates when the crew presses PRO on the flashing V50N25 00041 (P62),
  read from the display as the P52 watcher does; the CSM's stage becomes `Cm`, the mass the CM's.
- If the CSM reaches 300,000 ft unseparated, the flight ends as `Lost` (the SM's entry is not
  modelled).

## R7 · Blackout [SRC-43 PAD, Apollo 8 X-550-69-277 via research]

- Window: altitude below the plasma onset (fitted so that it starts EI+17 s on Apollo 11's
  trajectory; Apollo 8 lost ARIA at 329,000 ft) and relative speed above a threshold fitted so
  that it ends EI+3:51. Display only; the radio is not modelled.

## R8 · Earth landing system [SRC-44]

- Forward heat shield jettisoned at 24,000 ft (baroswitch, pressure altitude), drogues 1.6 s
  later, reefed 10 s; released at 11,000 ft, three mains reefed, disreefed at 6 and 10 s.
- Drag areas: mains full fitted to 32 ft/s at sea level with 10,873 lb; reefed stages 10 % and
  35 % of full (placeholder); drogues placeholder (two 16.5-ft conical ribbon) checked against a
  drogue-to-mains time near Apollo 11's (195:12:06.9 → ~195:13:00). Splashdown when the altitude
  reaches 0.
- Mass steps at the SRC-08 table's events.

## R9 · Simplified CMC entry [SRC-02 P61-P67, REENTRY_CONTROL, ENTRY_LEXICON]

- Flow and displays as Comanche: P61 V06N61, V06N60, V06N63; P62 V50N25 00041, V06N61,
  V06N22; P63 V06N64; P64 (V06N64, V16N69 with HUNTEST's solution); P65; P66 only if the Kepler
  phase is entered; P67 V06N66 then flashing V16N67.
- Guidance, a condensed port of REENTRY_CONTROL on the 2 s cycle: TARGETNG (range to target on
  a rotating Earth, the cross-range), INITROLL (lift up/down by HEADSUP until KA1·… then
  constant drag until ṙ > −VRCONTRL), HUNTEST (the analytic range prediction at L/D LEWD, within
  25 n.mi.), UPCONTRL, KEP2 (drag below Q7), PREDICT3 (the final phase reference table of
  VREF, RDOTREF, DREF, RTOGO and the gains F1, F2, F3, read from REENTRY_CONTROL), lateral
  logic (roll reversal when the cross-range exceeds K LAT), VQUIT 1000 ft/s ends steering.
- Constants from ENTRY_LEXICON: LAD 0.3, LOD 0.18, L/DCMINR LAD cos 15°, KLAT LAD/24, LEWD 0.15,
  VFINAL1 27,000 ft/s, VLMIN 18,000 ft/s, VRCONTRL 700 ft/s, C18 500 ft/s, KA1 1.3 g, KA2 0.2 g,
  Q7F 6 ft/s², GMAX 8 g.
- Entry DAP: roll toward ROLLC (shortest way unless the guidance forces the direction), rate
  limited, with jet pulses ≥ 14 ms; pitch and yaw rate damping.

## R10 · Comanche055 entry set-up [SRC-02 erasable assignments, Comanche055.map]

- Pad loads: LADPAD E6,1407 = 0.3, LODPAD E6,1410 = 0.18, ALFAPAD E6,1411 = α trim/180
  (negative: −19.94°), EMSALT E4,1417 (the 0.05 g altitude, 297,431 ft above the Fischer
  ellipsoid, placeholder from the PAD's EI to 0.05 g time), LAT(SPL) and LNG(SPL) 13.32°N
  169.15°W; the state vector and the REFSMMAT as the cruise's set-up does.
- REFSMMAT: chosen so that the attitude at 0.05 g (lift up, trim α) reads the PAD's gimbal
  angles 000/152/001 [SRC-43].

## R11 · Jumps and time

- Before entry interface: jumps coast without the computer (as the cruise's), to the CM/SM
  separation time (194:48:00, two minutes before Apollo 11's 194:49:12.7) and to EI−2 min; the
  computer gets a new state vector as after a cruise jump.
- After P67 ends (flashing V16N67) and under the parachutes: the jump steps the world without
  steering (the CM's attitude held by aerodynamics) to drogues, mains and splashdown.
- During steering no jump; the time controls run faster.

## R12 · Entry monitor system

- The g-meter reads the sensed deceleration along the body −X; the range-to-go counter starts at
  the PAD's 1,404.5 n.mi. when the sensed deceleration first reaches 0.05 g and counts down by the
  EMS's speed (36,275 ft/s at 0.05 g less the integrated deceleration) times the step; the
  V-g trace plots g against that speed.

## R13 · Result and score

- `Outcome::Splashdown { miss_target, miss_apollo }` (n.mi.), `Outcome::Lost` (no separation, a
  skip-out past the phase end, or a 15 g overload); the entry result keeps the peak g, the
  drogue, main and splashdown times and the place.
- Score: a splashdown within 2 n.mi. of the target and a peak g below 10 g earn the top marks;
  graded below.

## R14 · Front-end

- `EntryPanel`: EMS g-meter (0–10 g), RTGO counter, V-g trace, altitude, speed, flight path,
  bank, g and peak g, annunciators BLACKOUT, DROGUE, MAIN, SPLASH.
- `EntryMap`: a latitude–longitude plot from the entry interface to the target with the track,
  the target and Apollo 11's landing point.
- Manual roll: the mode control key `a` (AUTO ↔ ATT HOLD, the existing crew switch) and, at
  ATT HOLD, the existing RHC roll keys fire the CM roll jets directly (the SCS's direct roll);
  the help's Crew section shows in phase 09.
