# apollosim-sim

The **simulation**: deterministic flight dynamics of the spacecraft (fixed time step, seedable
randomness), the lunar environment and the mission scenarios. No I/O, no terminal.

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-agc` (through the `Agc` trait) |
| Must never depend on | `apollosim`, `apollosim-tui`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`.

It holds:

- **Simulated time** (`time`): `SimClock` advances in fixed 20 ms steps; `TimeControl` turns the
  real time elapsed between frames into whole steps, with pause, time warp (×1, ×2, ×5, ×10) and a
  250 ms cap on the real time counted for one frame. The application loop feeds it real time; the
  crate never reads the clock itself.
- **Vehicle state** (`state`): position and velocity in a Moon-centred inertial frame, attitude as a
  unit quaternion (body → inertial), body angular rates and masses (dry, descent, ascent, and RCS
  propellant for systems A and B), all in SI units, and where each part's mass sits.
- **Force models and integrator** (`dynamics`): a `Model` gives the acceleration, angular
  acceleration, torque about the centre of gravity and propellant flow for a time and a state; two
  models side by side, `(A, B)`, add up; `rk4` advances the state over one step
  with the classic fourth-order Runge–Kutta method, renormalises the attitude and stops propellants
  at zero. `Coast` is the model with no force.
- **Descent engine** (`dps`): the DPS as a force model. It reads the computer's commands once per
  step (`Model::advance`): ENGINE ON/OFF, the thrust request (10–65% of rated, or the fixed
  throttle point at 92.5%), the gimbal trim drives (a positive drive turns the bell positively:
  +pitch tilts the thrust toward −Z, +roll toward +Y, as the flight software assumes; a stand-in
  trim loop serves runs without a computer and is turned off when the computer's autopilot trims).
  It gives the thrust and the propellant flow,
  and exposes fuel and oxidizer, the four tank gauges, the low-level light (5.6%), the centre of
  gravity and the engine torque. Every figure is cited to `docs/sources.md` in the code; the
  centre-of-gravity positions are placeholders until the LM-5 mass properties are checked.
- **Ascent engine** (`aps`, APS-102): 3,464 lbf at 309.4 s, burning the ascent propellant, on or
  off: no throttle. Armed only by staging (`Simulation::stage`), which drops the descent stage's
  structure and propellant and safes the descent engine; `Simulation::on_the_surface` holds the
  LM on its pads until the thrust lifts it. The attitude model takes the ascent stage's inertia
  once staged.
- **Insertion** (`insertion`, APS-102): altitude, radial and horizontal velocity at the ascent
  engine's cutoff, and the two-body orbit (apolune, perilune) they give.
- **Reaction control system** (`rcs`): the sixteen jets in four quads, as numbered, named and wired
  to channels 5 and 6 by the flight software, 100 lbf each (down-firing jets lose 10.4 lbf to the
  descent stage), firing the computer's jet command for the whole step; systems A and B drain their
  own propellant from the Apollo 11 load and expose their quantities for the gauges
  (`rcs::quantity`, percent of each system's load).
- **Rendezvous** (`rendezvous`, `rr`, APS-103): Columbia integrated beside the LM on its own
  orbit (`Simulation::with_target`), the rendezvous radar (slew from the drive, 2° lock-on cone,
  400 n.mi., Moon occultation, mode-1 limits, range and range rate), the THC's translation jets,
  the initial orbits (`initial`), the relative state (`relative`, `apsides`), the burns as flown
  (`Burns`: named CSI, CDH, TPI, MCC1, MCC2 when flown in P41, the rest the braking) and the end
  (`judge`: `Outcome::StationKeeping` or `MissedRendezvous`).
- **Translunar cruise** (`earth`, `ephemeris`, `csm`, `cruise`, APS-104): the Earth-centred
  frame, the Earth's rotation and flight-path states (`earth`), the Moon and the Sun from Meeus
  (`ephemeris`), the S-IVB stack and the docked CSM and LM (`csm`: the SPS with its mechanical
  bias and gimbal, the SM RCS, table B-1's inertia), the world (`cruise::world`: gravity of the
  three bodies, the TLI, the docking, jumps between events), the ground (`cruise::ground`: the
  PADs solved on the pericynthion, local vertical axes), Comanche055's ephemeris padload
  (`cruise::padload`) and the flight (`cruise::Cruise`: either computer, PADs, CAPCOM's calls, the
  burns as flown, recordings with jumps, replay and resume, `Outcome::OnCourse`, `OffCourse` or
  `Impact`, a score).
- **Lunar orbit insertion** (`cruise::lunar`, `FlightPhase::LunarOrbit`, APS-122): the
  Moon-fixed frame and selenographic states, table 7-II's LOI ignition state coasted back to
  GET 75:35:00, the LOI-1 and LOI-2 plans, the ground's solve of each PAD over the finite burn
  (Comanche's VGTIG turn) to table 7-V's orbits, the timeline (the loss and acquisition of
  signal, McCandless's calls), and the flight's `Outcome::LunarOrbit` or `NoLoi` with a score.
- **Undocking and DOI** (`doi`, `undocking`, `FlightPhase::Undocking`, APS-123): phase 05's
  start state flown back to 100:12:00 with Columbia 40 ft ahead, the DOI PAD solved on that
  orbit (TIG, N81, apsides), the ground (`undocking::Ground`: the Flight Journal's calls, the
  uplinks, Columbia's separation, the loss and acquisition of signal, the burn as flown), the
  jumps (`Flight::jump`), the manual throttle (`Crew.throttle`), and `Outcome::DescentOrbit` or
  `NoDoi` with a score on the perilune and the end miss.
- **Launch and Earth orbit** (`saturn`, `cruise::launch`, `FlightPhase::Launch`, APS-121): the
  Saturn V (`saturn::Saturn`: the stages' thrust, flow and masses, the hold-down, a drag table,
  the roll and pitch programmes, the iterative guidance to the insertion, the events at the flight
  evaluation report's times), the world on the pad with the lift-off discrete
  (`World::launch`, `Crew.on_pad`), the parking orbit with J2 and the S-IVB's venting solved at
  the cutoff to reach phase 02's start (`launch::Venting`), the boost reading for the cockpit, the
  Flight Journal's calls (`capcom::LaunchCall`) and the stations' AOS and LOS, the jumps, the P52
  on Menkent and Nunki, the insertion recorded (`launch::Insertion`), and
  `Outcome::ParkingOrbit` or `NotAligned` with a score on the insertion and the P52.
- **Lunar surface** (`surface`, `aot`, `FlightPhase::Surface`, APS-124): Eagle at Tranquility
  Base from 102:46:00 to 124:18:00, the Lunar Surface Journal's calls and the EVA's timeline
  (`surface::Stay`), the jumps between alignments, the platform inertial and drifting with the
  gyros' drift, the alignment optical telescope (`aot::Aot`: detent, cursor, spiral, the field's
  stars) and its moves recorded (`Act::Aot`), the P57s as flown read off the DSKY (option,
  technique, N05, N93, torqued), and `Outcome::ReadyForLiftOff` or `NotAligned` with a score on the
  stars and the final misalignment against the lift-off orientation.
- **CM navigation** (`optics`, `stars`, APS-112): the optics (`optics::Optics`: shaft and
  trunnion on Comanche's NB1NB2 geometry, the mode switch, the hand controller, the error
  counters the computer's drive fills; `optics::view` projects the sky into the telescope or the
  sextant, the Sun's glare hiding the stars within 15°), the 37 navigation stars and the bright
  stars to magnitude 3.5 (`stars`, generated by `scripts/bright-stars.py` from SRC-42), the
  platform drift fitted to Apollo 11's noun 93 and the gyro torquing (`cruise::world`), the P52
  event at 24:02:00 and the alignment flown (`cruise::flight::Alignment`).
- **Entry** (`atmosphere`, `entry`, `cruise::reentry`, APS-105): the US 1976 standard
  atmosphere, the CM's trim aerodynamics by Mach (SRC-45 table I), the Earth landing system
  (drogues at 24,000 ft, mains at 11,000 ft, 32 ft/s), the CSM alone and the CM stages with lift
  rolled by the bank angle and J2, the blackout, the EMS, the separation on P62's PRO, Apollo
  11's calls, `Outcome::Splashdown` or `Lost` and the entry's score.
- **Event log** (`events`): one `Observation` per step (the program on the DSKY's PROG display, its
  14 lights, the descent engine, the DES QTY light, lunar contact); `EventLog` records each change
  once with its mission elapsed time and keeps the last 256 events; `record` adds the CAPCOM
  call-outs.
- **Next-action hints** (`hints`, APS-115): `Flight::situation()` and `Cruise::situation()` give
  what the player sees (the DSKY display, program, latest alarm, GET, the PAD's loads, whether a
  jump is open, a few events); `hints::hint` turns it into the next expected action with its keys
  (`Hint`, of `Kind` Act, Watch, Fix or Done). A `Guide` keeps the little memory some answers need
  (the P41 burns flown, the PAD loaded in P30). Pure functions of the situation: they never change
  the flight, and answer alike for the simplified computers and the emulators.
- **Fast-forward** (`fast`, APS-125): `Flight::next_step()` and `Cruise::next_step()` give the
  phase's next step more than two minutes ahead (`fast::Step`, from the PADs, TIGs, calls and
  ends) or why there is none (`fast::Refusal`); `attention()` gives what needs the player
  (`fast::Attention`: a flashing display, PROG or an alarm, the engine, a PAD, the end), and
  `Attention::needs_player` says what came up since a fast-forward started.
- **CAPCOM** (`capcom`): Mission Control's call-outs triggered by the vehicle's state (alarms,
  throttle down, burn time, P64, DES QTY, shutdown after contact) with the delays of the Apollo 11
  transcript, or Apollo 12's or Apollo 14's (`Capcom::new(mission)`), each said once; Apollo 14's
  adds two read-ups of the workaround, an adaptation. The rendezvous (`Capcom::rendezvous`)
  follows the burns and the range: Evans' calls and Collins' from Columbia (`Callout::speaker`).
- **Missions** (`mission`): the catalogue (`Mission::Apollo11`, `Mission::Apollo12`, APS-106,
  `Mission::Apollo14`, APS-113), each with its phases and its `Descent`: PDI time and state, PDI
  point, target, masses, landing time, the ground's landing site update, the debrief profile and
  whether the ABORT switch is failed (`abort_fault`). `APOLLO14_WORKAROUND` and
  `APOLLO14_REENABLE` are the adapted keys.
- **Scenario** (`scenario`): the powered descent of the chosen mission. `Flight::new(Options)`
  builds the world ten minutes before PDI (Apollo 11: GET 102:23:05 from SRC-08's PDI point,
  target and LM-5 masses; Apollo 12: GET 110:10:38 from SRC-32's, LM-6 and Surveyor III; its
  computer's site starts 4,200 ft uprange until the update is uplinked at 110:22:27; Apollo 14:
  GET 107:52:26 from SRC-35's, LM-8 and Fra Mauro, the ABORT switch failed
  (`Simulation::set_abort_fault`: the discrete reaches the computer, the flight goes on) and the
  flight ending as an abort when the computer shows P70 or P71),
  with the simplified computer in P63, the event log and CAPCOM (with `FlightPhase::Ascent`,
  APS-102: Apollo 11 at Tranquility Base at GET 124:18:00 in P12, ABORT STAGE staging, the
  flight ending at the insertion as `Outcome::Orbit` or `NoOrbit`; with
  `FlightPhase::Rendezvous`, APS-103: Apollo 11 in lunar orbit at GET 124:51:00 with Columbia,
  `Flight::thc` holding the THC half a second a press, the flight ending at station-keeping or a
  missed rendezvous); `Flight::step` advances them
  together; `rod` and `rhc` take the crew's clicks for one step. Options: the mission and its site
  update, the Apollo 11 alarms,
  the boulder fields, the fuel margin (`FuelMargin`), the computer (`ComputerChoice`: the
  simplified one or Luminary099 on the emulator, APS-87; `Flight::display`, `program`, `alarms`
  read either). A flight records its inputs by step
  (`Recording`: options, seed, keys, control changes) and a one-second trace (`Sample`);
  `Flight::replaying` flies a recording again, to the bit. `Recording::to_text` and `from_text`
  write and read it as versioned text (a saved flight); `Flight::resume` flies it to its last
  step and hands it back to the player.
- **Debrief** (`debrief`): each mission's altitude, altitude rate and propellant points, each
  sourced (Apollo 11: SRC-08, the ALSJ commentary and call-outs; Apollo 12: SRC-32, SRC-33;
  Apollo 14: SRC-35, SRC-36), and
  `Debrief::of(flight)`: outcome, distance from
  the target, propellant left, touchdown speed and the score (a game rule, `score`).
- **Attitude** (`attitude`): `RigidBody<M>` turns a model's torque into angular acceleration with
  Euler's equations; the inertia follows the mass through the flight software's own one-jet
  acceleration fits. `simulation::Lm` is the LM in flight: `RigidBody<Gravity<(Dps, Rcs)>>`.
- **The Moon** (`moon`): the frame (Moon-centred, non-rotating, X through the landing site, Z
  downrange, Y cross-range), the flight software's gravitational parameter, the landing-site radius
  loaded in LM-5's computer, `Gravity<M>`, which adds central gravity to any force model, and the
  Sun's direction at touchdown, from the ephemeris.
- **The LM's shape** (`shape`): its outer volumes in body axes (octagonal descent stage, ascent
  stage, legs, footpads; 22 ft 11 in tall, 14 ft 1 in wide) and whether a ray meets them, for its
  shadow.
- **The sky** (`sky`): the flown computer's ephemeris (LSPOS), lunar orientation (MOONMX) and
  navigation-star catalogue, turned into the site's frame for a mission time: the Sun, the Earth
  (direction, phase, apparent size) and the 37 stars. At touchdown the Sun stands 10.9° high in the
  east and the Earth 58.7° high in the west, 67% lit.
- **Terrain** (`terrain`): a seeded crater field above the landing-site sphere, in tangent-plane
  coordinates around the site, with a flat disc of 200 m at the site. Heights are a pure function
  of the point and the seed, for the radar now and the window view later. Boulders 0.2 to 1.5 m
  high (at most one per 25 m cell, none reaching the flat disc) are felt by the footpads and probes
  only: the radar and the terrain height leave them out. West crater, 180 m across, lies 400 m
  uprange of the site with a field of boulders up to 2.5 m from its rim to 200 m beyond (the radar
  sees the crater, the footpads the boulders). `Terrain::surface` gives the height and slope as
  seen at a resolution: craters and boulders smaller than the footprint are left out, for the
  window view; `Sampler` reads it several times faster across neighbouring points, bit for bit.
- **Touchdown** (`touchdown`): four footpads 167.57 in from the X axis, 5.6 ft probes below all
  but the forward one (LM-5) [SRC-28]. A probe at the ground lights LUNAR CONTACT; the first
  footpad at the ground is touchdown: the vehicle rests there and the landing is assessed against
  the gear's design: crash above 1.35 × 10 ft/s down; tip-over above 12° of slope or tilt, or
  1.35 × 4 ft/s across; hard landing outside the 10-7-4 envelope, above 5.7° of tilt, 6°/s of
  pitch or roll rate, or on a boulder above 24 in; otherwise nominal. ABORT, ABORT STAGE or empty
  descent tanks before touchdown end the descent first. Simplifications: no strut stroke, sliding
  or toppling motion; the footpad depth below the gimbal pivot (nozzle exit 1.5 m below it, plus
  the 19 in skirt clearance) is a placeholder.
- **Landing radar** (`radar`): slant range along the altimeter beam, marched to the terrain, and
  velocity on the antenna axes, with noise; antenna positions 1 and 2 as loaded in LM-5's computer,
  5 s of travel between them; data good within 44,000 ft (range) and 28,000 ft (velocity, lost at
  zero Doppler); low scale below 2,500 ft.
- **Inertial measurement unit** (`imu`): a perfect IMU whose stable member is aligned with the
  simulation frame (the landing REFSMMAT). The gimbal angles follow the attitude in the flight
  software's order (inner about Y, middle about Z, outer about X), rounded to CDU counts of
  2⁻¹⁵ revolution; the PIPAs count the velocity change from every force but gravity in 1 cm/s
  pulses, the fraction carried. Force models tell the gravity they apply (`Model::gravity`) so the
  accelerometers can leave it out.
- **Random numbers** (`rng`): xoshiro256**, seeded through SplitMix64; independent streams per
  subsystem; approximately normal draws by sums of uniforms.
- **The simulation** (`simulation`): owns the mission elapsed time (MET), the state, the generator,
  the model, the terrain, the radar, the IMU, the crew's controls and the touchdown watch.
  `Simulation::step` integrates the vehicle (held at rest after touchdown), advances the MET,
  watches for touchdown, reads the radar and the IMU and steps the guidance computer (through the
  `Agc` trait) with that sensor data and the crew's controls, by the same 20 ms: the MET is the
  only clock of a run.

## Determinism

The same starting state, model, seed and inputs give a bit-identical run on Windows, macOS and
Linux (constitution III). To keep it so, simulation code uses only the floating-point operations
IEEE-754 rounds exactly (`+`, `-`, `*`, `/`, `sqrt`), never `mul_add` nor library functions such as
`sin`, `cos`, `exp` or `powf`, whose last bit differs between platforms. Random numbers are drawn
once per step, outside the integrator, never inside a model, each subsystem from its own stream. The test
`reference_run_bits_are_pinned` pins the exact bits of a 60 s reference run; the CI runs it on the
three platforms, and `lm_run_bits_are_pinned` those of an LM rolling on its jets.
