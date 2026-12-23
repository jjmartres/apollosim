# apollosim-agc

The **Apollo Guidance Computer**: the `Agc` trait — the only interface between the simulator and
the computer (APS-31) — and its implementations, a simplified Lunar Guidance Computer (APS-30)
and a cycle-level emulator running Luminary099 (APS-80).

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-rope` |
| Must never depend on | `apollosim`, `apollosim-tui`, `apollosim-sim`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`.

AGC emulator (`emulator`, APS-80, in progress):
- `word`: 15-bit words, the 16-bit A and Q (overflow in the top bits), ones'-complement addition
  with end-around carry, sign extension and overflow correction.
- `cpu::Cpu` (APS-82):
  - registers A, L, Q, EB, FB, Z and BB, and the editing registers CYR, SR, CYL and EDOP;
  - erasable banks E0–E7, the 36 fixed banks with the superbank bit, and the 512 channels;
  - every basic instruction and extracode, timed in memory cycles (11.72 µs);
  - INDEX through the B register, as on the hardware;
  - interrupts in priority order, with ZRUPT/BRUPT and RESUME.
- Counters and alarms (APS-83): the scaler (1/3200 s) drives TIME1–TIME6 and channels 3–4;
  counter sequences steal one memory cycle each (`Cpu::count`); the TC trap, rupt lock and night
  watchman restart the computer (GOJAM), latching their bit in channel 77.
- Behaviour the manual leaves open follows the Virtual AGC engine (SRC-31).
- `computer::Computer` (APS-84): the CPU behind the `Agc` trait, wired to the DSKY model.
  Channel 10 relay words drive the display, channels 11 and 13 the lamps, and keys go in on
  channels 15 (KEYRUPT1) and 32 (PRO).
- `spacecraft::Spacecraft` (APS-86): the LM's sensors and effectors on the counters and
  channels, and the Apollo 11 rendezvous radar CDU jitter.
- Comanche055 (APS-114) runs on the same `Computer` unchanged: it cold starts with alarm 1107,
  selects P00 and passes its own self-check ([ADR 0003](../../docs/adr/0003-command-module.md)).
  `Computer::wire_csm` (APS-104) wires it to the command and service modules: channels 30 and 31
  (SPS ready, liftoff, ISS on; the CMC mode and the THC), the SPS on channel 11 bit 13, the TVC
  increments on TVCPITCH and TVCYAW under the TVC enable, the SM RCS jets on channels 5 and 6.
  `comanche::Comanche::apollo11(&Setup)` boots it, keys the DAP data (V48: CSM and LM docked,
  the weights; V46) and writes the state vectors, REFSMMAT, the lunar and solar ephemerides
  (VECOEM, RESO, VESO) and the clock; `uplink` writes a new state after a jump, `csm_state`
  reads it back. APS-112 adds the optics and the gyros to the wiring: the optics CDUs CDUT
  (trunnion, 90° over 2^15) and CDUS (shaft), not counting while channel 12 bit 1 zeroes them;
  the optics drive from CDUTCMD and CDUSCMD under channel 12 bit 2, released by channel 14 bits
  12 and 11; the optics mode switch on channel 33 bits 4 and 5; MARK and MARK REJECT on channel
  16 bits 6 and 7 with KEYRUPT2; gyro torquing from GYROCMD on channel 14 bits 6 to 10, 3,200
  pulses a second of 2^-21 revolution. The set-up zeroes the optics (ZERO 16 s, then CMC), and
  `place` turns the IMU CDUs and THETAD to an attitude set outside the simulation.
  `Comanche::apollo11_launch(&Setup, cdu)` (APS-121) puts it on the pad: the pad loads
  (LATITUDE, PADLONG, PGNCSALT, LAUNCHAZ, AZIMUTH, AZO, UNITW), the optics zeroed, then V37E01E:
  P01 coarse-aligns the stable member through the IMU coarse alignment now wired on the CSM
  (CDUXCMD to CDUZCMD under channel 12 bits 4 and 6, released by channel 14 bits 15 to 13) and
  goes to P02, gyrocompassing; the lift-off discrete (channel 30 bit 5, absent while
  `Crew.on_pad`) starts its own P11, which computes the REFSMMAT and the state vector, zeroes the
  clock and shows V06N62.
- `luminary::Luminary` (APS-87): Luminary099 from `apollosim-rope`, started, its DAP data loaded
  (V48), then LM-5's prelaunch erasable load (SRC-26, IMU compensation left out), the LM and CSM
  state vectors, the landing REFSMMAT, mass, TLAND and clock written from a `Descent`. The
  simulated Moon does not rotate: once P63 has set the landing site, it is put back on the
  simulation's +X axis and the lunar rotation vector held at zero while a landing program runs.
  `Luminary::apollo11_ascent(&Surface)` (APS-102): the same start for the ascent, the LM at rest
  on the site (its state vector's epoch TIG − 29.9 s, when the ignition sequence starts
  average-G), the CSM overhead, APSFLAG set, the ascent stage's mass and TIG loaded; WM is held
  at zero while P12 runs. `Luminary::apollo11_rendezvous(&Orbit)` (APS-103): both state vectors
  in lunar orbit, APSFLAG, the mass, the clock and ATIGINC (15 min); the reference frame is the
  simulation's turned a quarter about X, the orbit's normal on −Z as Luminary's Lambert routine
  expects of a lunar orbit, the REFSMMAT keeping the stable member on the simulation frame.
  `Luminary::apollo11_doi(&Orbit)` (APS-123): the same orbit set-up for undocking and DOI, with
  `uplink_orbit` for Houston's state vectors and `set_get` for the jumps.
  `Luminary::apollo11_surface(Stay)` (APS-124): Eagle landed, the LM and CSM state vectors, the
  REFSMMAT, the mass and the clock for the lunar surface, with `uplink_surface` after each jump
  (without fresh vectors P00 integrates hours of orbit and refuses V37) and `set_tig` for the
  ascent's TIG.
- The rendezvous radar and the THC (APS-103) as hardware: the antenna's shaft and trunnion on the
  CDUS/CDUT counters, the drive through the error counters (channels 12 and 14), lock-on on
  channel 12 bit 14, RR DATA GOOD, range scale and power on channel 33, the range and range rate
  answered on RNRAD through RADARUPT; the THC on channel 31 bits 7–12.
- `debug::Location` and `Computer` breakpoints, `halt`, `resume` and `single_step` (APS-88): a
  halted computer runs nothing and its mission time waits; single steps run ahead of it.
- DOWNRUPT comes every 20 ms (the telemetry's pace), and keys pressed together reach the program
  0.15 s apart (APS-87).

DSKY display model (`dsky`):
- `Display` holds what the Apollo 11 LM DSKY shows:
  - PROG, VERB and NOUN (`Pair`);
  - R1–R3 (`Register`: a sign and five digits, each `Digit` blankable);
  - the 14 status lights (`Light`, in panel order), COMP ACTY, and VERB/NOUN flashing.
- Both computer implementations will write it; the screen reads it.
- `Key` lists the 19 keypad keys. `Key::input()` gives what a press sends: the 5-bit channel-15
  keycode, or `Input::Pro` for PRO, which is a discrete on channel 32.

The `Agc` trait (`lib.rs`):
- The interface every computer implements:
  - `key(Input)`: DSKY keys;
  - `display()`;
  - `step(dt, &Sensors) -> Commands`: one fixed simulation step;
  - `reference()`: the verbs, nouns and programs it understands (none by default).
- It is object-safe, so the application holds `&mut dyn Agc`.
- The design and the channel-by-channel signal map are in
  [`docs/adr/0001-agc-trait.md`](../../docs/adr/0001-agc-trait.md).

Reference (`reference`):
- `Reference` lists a computer's `Verb`s, `Noun`s and `Program`s.
- Each noun has three `Component`s, each with a name and a `Format` that gives its digit layout
  and unit.
- The application's cheat sheet is drawn from it.

Deterministic trigonometry (`trig`):
- `atan`, `atan2`, `asin`, `sin` and `cos` built only from exactly rounded operations (the Cephes
  approximations), so they give the same bits on every platform, unlike the platform's libm.
- The simulation uses them for the IMU gimbal angles, the computer for its attitude matrix.

I/O types (`io`):
- `Sensors`:
  - IMU gimbal angles and accelerometer (PIPA) pulses;
  - the landing radar with its data-good, antenna position and low-scale bits;
  - the crew's switches and click counters.
- `Commands`: descent engine on/off, thrust, gimbal trim, RCS jets, landing radar position 2,
  FDAI error needle drive, altitude meter drive, X-pointer drive.
- Each field cites its Luminary099 channel and bit.
- The command module's (APS-104, APS-112): `Sensors.optics` (shaft and trunnion, the optics
  mode switch, MARK and MARK REJECT), `Commands.optics` (the optics drive) and
  `Commands.gyro` (the gyro torquing).

Simplified command module computer (`simplified::cmc`, APS-104): P00, P30, P40 and P47 for the
translunar cruise, and P52 option 3 (`simplified::p52`, APS-112) on the same DSKY flow as
Comanche055's: the star codes keyed (octal), the auto optics driving the sextant every 480 ms
as OPTDRIVE does, the marks, the star angle difference (N05), the torquing angles (N93) found
from the two stars (TRIAD) and the gyros torqued at 3,200 pulses a second.
On the pad (APS-121, `Cmc::launch`) it shows P02; the lift-off discrete (or V75, the backup)
starts P11, whose V06N62 (inertial velocity, altitude rate, altitude above the pad radius) is
recomputed every 2 s; V82 (R30) flashes V16N44, the apogee, the perigee and the time of free fall
to 300,000 ft, and PRO ends it.
In lunar orbit (APS-122) it navigates about the Moon (`Primary::Moon`, `uplink_about`): lunar
gravity, P30's local vertical axes and N42's apolune and perilune about the Moon. P40 turns the
external ΔV forward by half the angle swept during the burn, as Comanche's S40.1 does
(`vg_at_ignition`). Comanche055 takes a Moon-centred state vector (`Setup.moon`,
`Comanche::uplink_about`): CMOONFLG and MOONFLAG set, positions at B27 and velocities at B5, and
the average-G with the Moon's μ.

Entry (`simplified::entry`, APS-105): P61–P67 on Comanche055's DSKY flow (V06N61, V06N60,
V06N63, V50N25 00041, V06N22, V06N64, V06N74, V16N69, V06N66, V16N67) and its entry guidance
ported from REENTRY_CONTROL (initial roll, constant drag, HUNTEST with the Kepler and
reference-trajectory range, up-control, Kepler, the final phase on the VREFER table, the lateral
logic), with an entry DAP rolling to ROLLC and damping pitch and yaw on the CM jets. Comanche055's
set-up (`emulator::comanche::Setup.entry`, an `EntryPad`) pad-loads LADPAD, LODPAD, ALFAPAD, EMSALT, the splash
target, AZO and the polar axis; its uplink keeps average-G's 2 s cycle.

Stand-in computer (`mock`):
- `MockAgc` shows the display and returns the commands a test sets, and records every key and
  step.
- `MockAgc::p00()` idles in P00, like a freshly started computer, without logging.

Simplified Lunar Guidance Computer (`simplified`):
- `Lgc` implements `Agc`, and the application fits it. It holds:
  - the computer clock (TIME2);
  - the alarm codes (FAILREG);
  - the guidance quantities the descent nouns show, in SI units;
  - the current program;
  - the radar-update flag;
  - its navigation.
- Navigation (`Navigation`, Luminary099 `SERVICER`, CDUTRIG):
  - every step, the body-to-stable-member matrix from the CDU angles (inverse of the Y-Z-X order);
  - once a state vector (position, velocity, epoch) is loaded, as by an uplink, the accelerometer
    pulses are summed and every 2 s the average-G step of CALCRVG brings it forward with the
    Moon's central gravity (μ = 4.902778 × 10¹² m³/s²); earlier epochs catch up, later ones wait;
  - the LM mass (set as N47) drops by m·|Δv|/VE each cycle (MASSMON, VE 2,955.89 m/s);
  - simplifications: REFSMMAT is the identity; coasting also uses average-G (no conic
    integration).
- Digital autopilot (`Dap`, Luminary099 `P-AXIS_RCS_AUTOPILOT`, `Q_R-AXIS_RCS_AUTOPILOT`,
  `TRIM_GIMBAL_CONTROL_SYSTEM`, `AOSTASK_AND_AOSJOB`):
  - runs every 100 ms with the mode control switch at ATT HOLD (holds the attitude at engagement)
    or AUTO (holds, or turns the thrust axis to a commanded direction at 0.5, 2, 5 or 10°/s,
    default 2°/s), once the LM mass is known (N47); at OFF it commands nothing;
  - deadbands 0.3°, 1° (powered flight) or 5°; roll by two-jet P couples (+P 7 15, −P 3 11), pitch
    and yaw about the U and V axes (+U 5 14, −U 6 13, +V 1 10, −V 2 9), on-times in 20 ms steps;
  - jet accelerations and the pivot-to-centre-of-gravity distance from the mass by the flight
    software's curve fits; with thrust, the engine trim is driven every 2 s for |offset
    acceleration / ACCDOT|, at most 2 s;
  - simplifications: a three-state estimator per axis, a single switching curve, the trim
    drive-time law only, no translation jets, no hand-controller rate command (APS-36).
- P63, braking phase (`Burn`, `Landing`; Luminary099 `THE_LUNAR_LANDING`, `BURN_BABY_BURN`,
  `LUNAR_LANDING_GUIDANCE_EQUATIONS`, `THROTTLE_CONTROL_ROUTINES`; Apollo 11 erasable load):
  - V37E63E (refused without a state vector and a mass) runs the ignition algorithm IGNALG (the
    coasting state at TIG + 26 s meets the Apollo 11 ignition criterion), shows V06N61 and turns
    the thrust to the burn direction with the 1° powered-flight deadband;
  - countdown: DSKY blank at TIG−35, V06N62 each second from TIG−30, ullage (+X jets 2, 6, 10, 14)
    from TIG−7.6, V99N62 flashing at TIG−5; PRO lights the engine at TIG at minimum thrust (at once
    if TIG has passed), V34 goes back to P00; ullage off 0.5 s after light-up;
  - from TIG + 26 s, every 2 s: quadratic guidance with the lead-time compensation of QUADGUID
    towards the high-gate targets, time to go from the phase's cubic, the thrust pointed along the
    commanded acceleration; the throttle holds the FTP until the needed thrust falls below
    5,985 lbf and returns to it above 6,615 lbf; V06N63 refreshed;
  - the autopilot also turns the window (+Z) about the thrust axis: up in the braking phase;
  - the FDAI error needles (`DAPIDLER_PROGRAM` ALTDSPLY, NEEDLER): every other 100 ms cycle the
    autopilot's errors, command minus present on P, Q and R, go to the needles in IMU error
    counter counts (384 = 42 3/16°, limited to 384; full deflection 5 1/16°); zero at OFF;
  - the landing analog displays (`LANDING_ANALOG_DISPLAYS.agc` R10): from descent ignition, with
    the MODE SEL switch at PGNCS, altitude rate (0.5 ft/s counts) then altitude (2.345 ft counts,
    extrapolated from the last navigation update, never negative) go to the altitude meter, one
    every 250 ms; on every pass the X-pointer gets forward and lateral velocity: the velocity on
    the cross-range and downrange axes (UHYP, UHZP) turned by the outer gimbal angle (GPMATRIX), in
    0.5571 ft/s counts limited to 359;
  - at time to go −68 s the landing radar antenna is commanded to position 2, its data ignored
    until it gets there;
  - after V57, the altitude is updated from good landing radar range data below 50,000 ft with
    the weight 0.35 (1 − H/HMAX); N68 shows ΔH;
  - N61 (time to go, time from ignition, crossrange), N62 (speed, time from ignition, Δv), N63 and
    N68 show the flight software's quantities;
  - simplifications: the Moon does not rotate; the guidance frame leaves out CGCALC's velocity
    term; no crew V50N18 for the burn attitude; no radar velocity updates, antenna position check
    or throttle lag compensation.
- P64 and P65, approach and velocity nulling (`Landing::redesignate`, `lpd_angle`, `tredes`;
  Luminary099 `LUNAR_LANDING_GUIDANCE_EQUATIONS`, `SERVICER`; Apollo 11 erasable load):
  - at braking time to go −62 s, P64: the time to go moves by DELTTFAP (−110 s), the approach
    targets are flown, and the window turns toward a blend of downrange and the line of sight to
    the site (EXNORM);
  - V06N64 flashes until PRO, which permits redesignation, then shows each pass: R1 the time left
    to redesignate (−TTF − 34 s, 99 at most) and the LPD angle (the site's depression below the
    plane normal to the thrust axis), R2 the altitude rate, R3 the altitude;
  - while time is left, each hand-controller click in AUTO moves the site (REDESIG): roll 2° in
    azimuth, pitch 0.5° in elevation (forward is farther), the line of sight kept below the
    horizon;
  - after high gate, radar altitude data off by more than 200 ft + H/8 are not used;
  - at approach time to go −12 s, P65 and V06N60: the velocity is nulled toward 3 ft/s down with
    a 10 s time constant;
  - simplifications: clicks are counted per step; no ENTER recycle or V34 at V06N64.
- P66 and P68, rate of descent and landing confirmation (`rod_acceleration`, `coordinates`;
  Luminary099 `LUNAR_LANDING_GUIDANCE_EQUATIONS` R13, RODCOMP, `THE_LUNAR_LANDING` LANDJUNK;
  Apollo 11 erasable load):
  - at each pass of P63, P64 or P65, the mode control at ATT HOLD and a rate-of-descent click
    start P66 (R13): the current altitude rate becomes the command, steering and redesignation
    stop; clicks are otherwise dropped;
  - every second, each click moves the command by 1 ft/s (DESCENT+ slower) and the throttle
    follows ((command − altitude rate)/1.5 s + g) over the thrust axis's vertical component,
    with the throttle-lag lead LAG/TAU 0.413, between 980 and 6,300 lbf; V06N60;
  - in ATT HOLD the hand controller commands body rates by the flight software's
    linear/quadratic law, 20°/s at full deflection (42 counts);
  - V37E68E (P68): guidance ends and the engine is shut, attitude held with the 5° deadband,
    V06N43 flashing (latitude and longitude from the Apollo 11 RLS, altitude) until PRO; V34 goes
    to P00;
  - simplifications: no P67; the hand-controller rate command works in ATT HOLD only; N43 takes
    the guidance frame's across axis as north and downrange as west; touchdown detection is
    APS-45.
- P12, powered ascent guidance (`Ascent`; Luminary099 `P12`, `ASCENT_GUIDANCE`,
  `BURN_BABY_BURN` P12TABLE; APS-102): V37E12E with a state vector and a mass; V06N33 flashes
  the time of ignition (loadable), PRO; V06N76 flashes the targets, reset to VINJNOM 5,509.5 ft/s
  and RDOTDNOM 19.5 ft/s (loadable: the crew keys the PAD's), PRO; the DSKY blanks at TIG − 35 s,
  V06N74 from TIG − 30 s (time from ignition, yaw and pitch after the vertical rise), V99N74 from
  TIG − 5 s until PRO; ENGINE ON at TIG (no ullage), then V06N63. The vertical rise lasts until
  the altitude rate passes 40 ft/s; then each navigation cycle the time to go comes from the
  rocket equation (APSVEX 3,030 m/s, the measured acceleration) and linear radial and
  out-of-plane accelerations bring the altitude to HINJECT (60,000 ft) and the rates to the
  targets; under 4 s to go the cutoff is scheduled and the attitude held. The autopilot takes the
  ascent stage's jet accelerations (APSFLAG) and the mass monitor the ascent engine's exhaust
  velocity, from ignition. Simplifications: the target plane is the stable member's X–Z plane
  (the landing REFSMMAT's), not the CSM's orbit plane; the guidance keeps Luminary's intent, not
  its equations.
- P20, P32–P35 and P41, the rendezvous (`rendezvous`; Luminary099 `P20-P25.agc`,
  `P32-P35_P72-P75.agc`, `P34-35_P74-75.agc`, `P40-P47.agc`; APS-103): P20 points the LM's +Z
  at the command module (R61, V50N18 when more than 15° off, V06N18 while turning), designates
  and locks the radar on, then tracks it, counting the marks (V16N54 range, range rate, θ); P32
  iterates CSI on the PAD's TIG (N11) and TPI time (N37) with N55's apsis count and elevation
  angle (N75, N81, N82, N45); P33 computes CDH at the apsis for a constant differential height;
  P34 finds TPI's time on the 26.6° elevation angle and solves Lambert for the 130° transfer
  (N58, N59, N81); P35 corrects the intercept 15 minutes on; P41 shows the velocity to gain in
  body axes (V16N85: blank at TIG − 35 s, flashing at TIG, PRO ends). Conics (`conic`):
  universal-variable Kepler, short-way Lambert, apsides and elevation angle. The DAP gains
  translation jets (4 for ±X, 2 for ±Y and ±Z) with the attitude held.
- P30 and P40, DOI with the descent engine (`p40`; Luminary099 `P30-P37.agc`, `P40-P47.agc`;
  APS-123), on Luminary's flow as the emulator shows it: P30 takes TIG (V06N33) and the ΔV in
  local vertical axes (V06N81), shows the apsides (V06N42) and V16N45, and ends with V37
  flashing; P40 asks for the burn attitude (V50N18: PRO turns, ENTR accepts), counts down on
  V06N40 (blank at TIG − 35 s), ullages from TIG − 7.6 s, flashes V99 at TIG − 5 s and lights the
  engine at its minimum throttle; the velocity to gain is cut by the PIPAs' sensed ΔV and the
  engine cut off a quarter second early for its tail-off; V16N85 shows the residuals. The crew's
  manual throttle (`Crew.throttle`) adds to the computer's command, as the DPS takes the higher.
- P57, the lunar surface alignment (`p57`, `aot`; Luminary099 `P51-P53.agc`, `AOTMARK.agc`;
  APS-124), on Luminary's flow as the emulator shows it: option (V04N06) and technique (V05N06;
  option 4 shows the alignment time on V06N34 first); technique 3 determines gravity (V06N04) and
  V06N22; each star's code at V01N70, R59's acquisition aid on V06N79, the detent and code on
  V01N71, MARK X or Y at V54N71, the cursor and spiral loaded in V06N79; V06N05 the star angle
  difference, V06N93 the torquing angles (PRO torques the gyros), V50N25 00014 (PRO aligns again,
  ENTR ends), and after technique 2 the landing site on V06N89. The AOT's geometry (`aot`): six
  detents at 45° elevation, the reticle's cursor line and spiral as R59 measures them (the cursor
  is the polar angle of the normal to the plane of the optic axis and the star, a quarter turn
  from the star's own).
- Verb/noun processor, a subset of PINBALL (Luminary099):
  - display verbs V01–V06 and monitor verbs V11–V16 (refreshed once a second);
  - load verbs V21–V25 (decimal values need a sign and five digits, otherwise octal);
  - V32 recycle, V33 proceed, V34 terminate, V35 light test (5 s), V36 fresh start, V37 change
    program, V57 permit landing radar updates;
  - CLR, RSET and KEY REL as on the real DSKY; program display requests wait behind the crew with
    KEY REL lit.
- Executive, waitlist and restarts (`Executive`, Luminary099 `EXECUTIVE`, `WAITLIST`,
  `ALARM_AND_ABORT`):
  - **Limits**: jobs with priorities in at most 7 core sets, those needing one in 5 VAC areas; at
    most 9 timed tasks.
  - **Overflow**: 1201 (no VAC area, checked first), 1202 (no core set) or 1203 (waitlist full).
  - **BAILOUT**: the code goes in the N09 registers as FAILREG records it. The first alarm lights
    PROG; a repeat in R3 adds octal 40000. Then a software restart:
    - jobs and tasks cleared;
    - guidance, program, clock and display kept;
    - the descent cycle re-established;
    - the crew's monitor verb stopped.
  - RESTART stays dark: only a hardware restart lights it. RSET zeroes the alarm codes.
  - **Time model**: each step gives the jobs its duration, minus the time counter interrupts steal
    (`CycleSteal`). COMP ACTY is lit while jobs wait.
  - **Workloads** (`Workload`):
    - `Idle`, in P00;
    - `Descent`, every 2 s: SERVICER at priority 20 with a VAC area, the landing radar read at 32,
      and a display job.
    - A running monitor verb adds a display job at each refresh.
  - `Lgc::apollo11_alarms()` carries the descent workload with the rendezvous radar stealing 15%.
    A monitor verb overloads it into a 1202 within about 10 s; without the monitor, or without the
    radar, it fits.
  - **Simplification**: the job costs and the display priority are tuned, not measured.
- One set of tables (`VERBS`, `NOUNS`, `PROGRAMS`), named as in Luminary099, both decides what is
  accepted and is what `reference()` returns. Removing an entry removes both the behaviour and its
  line in the cheat sheet.
- Nouns, in the flight software's units and digit layout:

  | Noun | R1 | R2 | R3 |
  | --- | --- | --- | --- |
  | N01 | the word at the address keyed first, in R3 (octal) | the next word | the one after |
  | N07 | ECADR of the word (octal) | ones for the bits | 1 to set or 0 to reset |
  | N09 | alarm code 1 (octal) | alarm code 2 (octal) | alarm code 3 (octal) |
  | N33 | time of ignition, hours | minutes | seconds (0XX.XX) |
  | N36 | clock hours | minutes | seconds (0XX.XX) |
  | N60 | horizontal velocity (XXXX.X ft/s) | altitude rate (XXXX.X ft/s) | computed altitude (XXXXX. ft) |
  | N63 | absolute velocity | altitude rate | computed altitude |
  | N64 | LPD time left and LPD angle (D1D2, D4D5) | altitude rate | computed altitude |
  | N68 | slant range (XXXX.X nmi) | time to go (MM SS) | LR minus computed altitude (ft) |
  | N74 | time from ignition (MM SS) | yaw after vertical rise (XXX.XX°) | pitch after vertical rise (XXX.XX°) |
  | N76 | desired horizontal velocity (XXXX.X ft/s) | desired radial velocity | crossrange (XXXX.X nmi) |

- Erasable words (APS-113), for N01 and N07: MODREG (1011) is the program checked, loaded
  without changing PROG, as Luminary099 does; FLAGWRD9 (105) bit 400 is LETABORT, which P63IGN
  sets at ignition and P68 clears; any other erasable word is kept as loaded. At TIG-0 the
  throttle-up and the landing guidance are scheduled only if the program is 63 (`CHECKMM 63`).
  The abort check of R10 (routine 10,11 of `P70-P71.agc`): with LETABORT set and the program not
  71, ABORT STAGE starts P71, else ABORT starts P70 unless the program is 70. The abort programs
  are shown, not flown: the flight ends as an abort. The burn goes on while the mode register
  says 70 or 71.
- Deviations, deliberate:
  - **N69**: not implemented; it is SPARE in Luminary099.
  - **Verbs and nouns outside the subset**: OPR ERR, where the flight software did more.
  - **V37**: accepts only the programs the simplified computer has, P00 for now.
  - **V32**: recycles loads only.
