# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.1] - 2026-12-29

### Changed

- CI: `taiki-e/install-action` 2.91.8 (installs `cargo-llvm-cov` for the coverage job).

## [0.5.0] - 2026-12-25

### Added

- Fast-forward (APS-125): `>` runs the flight itself as fast as the machine allows, in every
  flight of every mission, to two minutes before the phase's next step (an ignition, a PAD
  read-up, a call, the night pass, the entry interface…), then returns to ×1 with a notice naming
  the step. Unlike `j`'s jump, the computer, CAPCOM's calls and the mission log keep running. It
  stops sooner when the computer flashes a display or raises an alarm, a PAD is read up, an
  engine lights or the flight ends; `space`, `+`, `-`, `>`, `j` and `Esc` stop it, and where
  nothing is ahead (or during a burn, the boost or an alignment) `>` says why. The header shows
  the step and the time left. About ×770 on the simplified command module computer and ×380 on
  Comanche055 (an hour of coast in 5 to 11 s). The NEXT hints that offer `j` offer `>` too. It is
  not recorded: saves, replays and scores are unchanged.

## [0.4.0] - 2026-12-24

### Added

- Launch and Earth orbit (APS-121): Apollo 11's phase 01 is flyable in the command module, so
  every phase of Apollo 11 can now be flown. It starts at GET 000:00:00 on pad 39A, the computer
  in P02. The Saturn V flies itself: the S-IC, S-II and S-IVB burns with their thrust, flow and
  masses, the hold-down, drag, the roll and pitch programmes and an iterative guidance, its events
  at the flight evaluation report's times, to the insertion at 11:49 within 1 n.mi., 15 ft/s and
  0.1° of Apollo 11's (103.2 n.mi., 25,567.9 ft/s). The lift-off discrete starts P11 on both
  computers (V06N62 every 2 s; V75 is the backup): the simplified CMC shows P02 and P11, and
  Comanche055 runs its own P01, P02 and P11 on the emulator from the pad loads, its IMU coarse
  alignment now wired on the CSM. The window shows the boost (stage, engines, acceleration,
  altitude, velocity, the abort mode, the next event). CAPCOM's and the crew's calls and the
  stations' AOS and LOS follow the Flight Journal, with the flight's own figures where they were
  read out ("SECO. We are showing…"). In orbit V82 (R30) shows V16N44, the apogee, the perigee
  and the time of free fall; `j` jumps to the ΔAZ call, the night pass, the uplink, Go for TLI
  and the end, never during the boost or a P52. At the night pass the P52 realigns the platform,
  which keeps the gyrocompassing's error, on Menkent and Nunki: it measures Apollo 11's torquing
  angles (N93 +0.016 +0.033 +0.152). The S-IVB's venting carries the stack to phase 02's start
  state at 2:34:00, where the debrief compares the insertion, the orbit and the P52 with Apollo
  11's. Save, resume and replay work as in the other phases.

- Lunar surface (APS-124): Apollo 11's phase 06 is flyable in the lunar module. It starts at GET
  102:46:00, Eagle at rest at Tranquility Base just after touchdown, the computer in P00; CAPCOM's
  calls follow the Lunar Surface Journal (Stay for T1 and T2, Stay for T3, the EVA's milestones,
  the ascent and CSI PADs). The player aligns the platform three times in P57 as the crew did: two
  stars (Rigel and Navi, option 3, technique 2), then after `j` jumps over the moonwalk and the rest
  the drift check on Capella and gravity (option 3, technique 3), which shows the gyros' drift of
  about 0.7° per axis, then the lift-off alignment (option 4, technique 3) to the orientation at
  TIG 124:22:00. The alignment optical telescope is a new instrument in place of the window (`e`):
  six detents at 45° elevation (`y`), a 60° field with the computer's stars and the bright stars,
  the reticle's cursor line and spiral turned with `B`/`N` and `G`/`T` (`F` coarse or fine), MARK X
  (`M`), MARK Y (`Y`) and MARK REJECT (`R`). The platform is inertial and drifts against the site as
  the Moon turns. Both computers run P57: the simplified LGC on Luminary's displays (V04N06,
  V05N06, V06N34, V06N04, V01N70, V06N79, V01N71, V54N71, V06N05, V06N93, V50N25, V06N89), and
  Luminary099 its own on the emulator, with R59's acquisition aid. The phase ends at 124:18:00,
  where phase 07 starts, ready for lift-off when the platform is within 0.1° of the lift-off
  orientation; the debrief shows each P57's star angle difference and torquing angles beside
  Apollo 11's. Save, resume and replay (jumps and the telescope's moves included) work as in the
  other phases.

- Undocking and descent orbit insertion (APS-123): Apollo 11's phase 04 is flyable in the lunar
  module. It starts at GET 100:12:00, Eagle just undocked 40 ft from Columbia; CAPCOM's calls
  follow the Flight Journal ("Eagle has wings", the DOI and PDI PADs, the state vector uplinks).
  Columbia flies its separation burn by itself (1.4 ft/s at 100:39:52.9) and stays in view. The
  player loads the DOI PAD in P30 (TIG 101:36:14, N81 −75.8 +0.0 +9.8) and flies it in P40 with
  the descent engine behind the Moon: 10% for 15 s, then `]` raises the throttle to 40% as the
  crew did, then trims the residuals with the THC. `j` jumps to the PAD, to 15 min before TIG, to
  the acquisition of signal and to the end at 102:23:05, where phase 05 starts. Both computers
  run the burn: the simplified LGC gains P30 and P40 on Luminary's displays (V06N33, V06N81,
  V06N42, V16N45, V50N18 with ENTR after the turn, V06N40, V99, V16N85), and Luminary099 runs
  its own on the emulator. Both reach the PAD's orbit (57.2 × 8.5 n.mi.) within 2 n.mi. on the
  perilune in the full-flight tests and end within 2 km and 2 m/s of phase 05's start. The
  debrief compares the burn with table 7-V and gives the end miss; save, resume and replay
  (jumps included) work as in the other phases.

- Lunar orbit insertion (APS-122): Apollo 11's phase 03 is flyable in the command module. It
  starts at GET 075:35:00, docked, with the LOI-1 PAD read up; the player loads it in P30 and
  flies the six-minute SPS burn in P40 behind the Moon, out of radio contact, to about
  169.7 × 60.0 n.mi.; `j` then jumps to the LOI-2 PAD, read up with a fresh state vector, and LOI-2
  circularises the orbit to about 66.1 × 54.5 n.mi. The ground solves each PAD on the flight's own
  trajectory. Both computers navigate about the Moon: the simplified CMC with lunar gravity and N42
  apolune and perilune, Comanche055 with its Moon-centred state vector at the lunar scaling. The
  trajectory panel becomes a Moon-centred orbit map, the PAD panel shows HA and HP, the log says
  when the signal is lost and acquired, and the debrief compares both burns and orbits with the
  mission report; the score rewards an orbit within 5 n.mi. of Apollo 11's. Save, resume and
  replay work as in the other phases.

### Fixed

- A saved entry was resumed as a lunar module flight; every command module phase now resumes as
  it was saved.

- Round art on any font (APS-116): the Moon and the Earth of the Earthrise art, the trajectory
  map, the sextant view and the commander's window were stretched on terminals whose cells are
  more than twice as tall as wide; the cell ratio is now read from the terminal at start and on
  resize (unchanged when the terminal does not report its size in pixels).
- The mission log wraps long entries, CAPCOM's call-outs included, under their text and keeps the
  newest entries whole instead of cutting them at the panel's edge.
- The translunar and entry logs name the S-IVB for the TLI burn and the SPS for later burns
  instead of the lunar module's descent engine.

## [0.3.0] - 2026-12-23

### Added

- Next-action hints (APS-115): a NEXT line above the key bar suggests the next expected action
  with its exact keys, in every phase of every mission, on the simplified computers and the
  emulators alike. It reads only what the player sees and never changes the flight; it explains
  an operator error or a program alarm, and points to the debrief at the end. `h` turns it on or
  off, `hints` in the settings file keeps the choice, and `--no-hints` wins over the file. At the
  minimum terminal sizes it shares the key bar's row.

## [0.2.1] - 2026-12-22

### Changed

- README: the outdated notes (pre-flight status, demo recording, mock-ups) are gone, and the
  vision says Comanche055 flies the CM.
- Website: the status says the project is released, the screens are no longer called mock-ups,
  and the download block shows the Homebrew and cargo install commands.
- Dependencies: `sha2` 0.11 for the rope checksum tests; CI actions `taiki-e/install-action`
  2.91.3, `actions/upload-pages-artifact` 5.0.1 and `github/codeql-action` 4.39.7.

## [0.2.0] - 2026-12-18

### Added

- Entry and splashdown (APS-105): phase 09 of Apollo 11 can be flown, from GET 194:40:00 on the
  coast home to splashdown (the transearth injection and coast are not flown). The world gains
  the US 1976 standard atmosphere (tabulated above 86 km), the CM's trim aerodynamics by Mach from
  NASA TN D-6725 table I on a 129.35 ft² reference area (SRC-45, SRC-46), the lift rolled about
  the relative wind by the bank angle, the CM RCS on the SM jets' channels, the Earth's J2 and
  rotation, and the Earth landing system from NASA TN D-7437 (SRC-44): the drogues at 24,000 ft,
  the mains at 11,000 ft, 32 ft/s at splashdown. P61–P67 fly it on both computers: the simplified
  CMC gains Comanche055's entry guidance (initial roll, constant drag, HUNTEST, up-control,
  Kepler, the final phase on the reference table) and its entry DAP; Comanche055 runs its own on
  new pad loads (LADPAD, LODPAD, ALFAPAD, EMSALT, the splash target, AZO and the polar axis), the
  CSM-alone DAP data and an uplink that keeps average-G's cycle. P62's PRO at V50N25 00041
  separates the SM. With the scripted crew Comanche055 reaches P64 at 195:03:35 (Apollo 11
  195:03:34), P65, P67, the drogues at 195:12 and splashdown about 195:18:30, 1.6 n.mi. from the
  target at a peak of 6.4 g, and the simplified CMC 1.0 n.mi. at 6.4 g. The cockpit shows the Entry PAD, the entry monitor system's g-meter
  and range to go, the flight's figures, the SM SEP, BLACKOUT, DROGUE, MAIN and SPLASH lights and
  the ground track; CAPCOM's and the crew's calls are Apollo 11's (SRC-43). `j` jumps to two
  minutes before separation, then before entry interface. `a` and the RHC's roll keys roll the CM
  by hand at ATT HOLD. The debrief lists the splashdown, its miss from the target and from Apollo
  11's, the peak load beside 6.56 g and the drogues' time; the score rewards a splashdown within 2
  n.mi. and a peak below 10 g.
- CM navigation, the sextant and P52 (APS-112): in the translunar cruise Columbia's optics can
  be used. `e` turns the cruise window to the scanning telescope (60°) or the sextant (1.8°): the
  37 navigation stars of the flight software's catalogue labelled with their DSKY codes (octal:
  Vega is 36), 287 bright stars of the Yale Bright Star Catalogue to magnitude 3.5 (SRC-42), the
  Earth, the Moon and the Sun, the Sun's glare hiding the stars within 15°, the reticle and the
  shaft and trunnion angles. `y` sets the optics mode switch (ZERO, CMC, MANUAL), `B`/`N` and
  `G`/`T` drive the shaft and the trunnion by hand (`F` slow or fast), `M` marks and `R`
  rejects. The IMU platform now drifts from the start, fitted so that at 24:16 it is off by
  Apollo 11's noun 93 (−0.493, −0.191, −0.024°). A P52 event at 24:02:00 places the spacecraft
  at an attitude where Vega and Nunki are in the auto optics' reach, with CAPCOM's calls; P52
  option 3 then aligns the platform from two marked stars: V04N06, V50N25 00015, V01N70, the
  auto optics on V06N92, V51 to mark, V50N25 00016, V01N71, the star angle difference on V06N05,
  the torquing angles on V06N93 and the gyros torqued, V50N25 00014. Both computers fly it: the
  simplified CMC gains P52 and Comanche055 runs its own on new wiring (the optics CDUs CDUT and
  CDUS, the optics drive on CDUTCMD/CDUSCMD under channel 12 bit 2, the mode switch on channel
  33, MARK and MARK REJECT on channel 16 with KEYRUPT2, gyro torquing from GYROCMD at 3,200
  pulses a second), its set-up zeroing the optics. With the scripted crew both find a star angle
  difference of 0.00 to 0.01° and torquing angles within 0.03° of Apollo 11's, the platform then
  within 0.011° of the REFSMMAT, and MCC-2 within 0.21° of its PAD. The debrief lists the P52
  beside Apollo 11's noun 93; a P52 within 0.05° adds 5 to the score. The help shows the optics
  keys in the cruise and the LM crew's elsewhere, in up to three columns.

- Translunar injection and the midcourse corrections (APS-104): phase 02 of Apollo 11 can be
  flown, the first command module phase. It starts at GET 2:34:00 in the parking orbit, Columbia
  and Eagle on the S-IVB, the Earth, the Moon and the Sun in an Earth-centred frame (Meeus
  ephemerides). The S-IVB's Instrument Unit flies TLI at 2:44:16 while the crew watches V16N62
  (cutoff at 173 n.mi., 6.9°, 35,570 ft/s against table 7-II's 173.3, 6.91°, 35,567); then the
  docked CSM and LM coast, `j` jumping to the next event with the ground uplinking the state
  vector. CAPCOM (Bruce McCandless) reads up the evasive burn's and MCC-2's PADs, solved so the
  pericynthion matches table 7-III's; the crew loads them in P30 and flies them in P40 with the
  SPS. The flight ends at LOI time on course (pericynthion 50 to 75 n.mi.), off course, or on
  the Moon. Both computers fly it: a new simplified CMC (P00, P30, P40, P47) and Comanche055 on
  the emulator, wired to the CSM (SPS, TVC, SM RCS jets, IMU with 5.85 cm/s pulses) and set up
  with the state vector, REFSMMAT, lunar and solar ephemerides, masses and DAP data. The SPS
  thrust line carries its mechanical bias (−2.15° pitch, +0.95° yaw) and both computers aim the
  nozzle, as P40 does. With the scripted crew both arrive within 50–75 n.mi., their burns within
  2 ft/s of the PADs. The cockpit shows the trajectory between the Earth and the Moon, the DSKY,
  the FDAI, the PAD and the SPS and EMS panel; the debrief charts the distances from the Earth
  and the Moon and lists the burns beside Apollo 11's. Comanche055 has no P15: the TLI is
  watched in P00, as on Apollo 11 (a deviation from the roadmap's wording).

- Comanche055 (APS-114): the rope flown in Columbia, Colossus 2A revision 055, joins the rope
  crate with its source map (`Rope::comanche055`, `SourceMap::comanche055`), both checked word
  for word. It runs on the same AGC emulator: it cold starts, selects P00, counts the clock and
  passes its own self-check. ADR 0003 decides how the command module side is built: the CSM
  wiring, a simplified CMC, the Earth–Moon system, the coasts, the vehicles and the cockpit.
  Story order: APS-104, APS-112, APS-105.

- Rendezvous with Columbia (APS-103): phase 08 of Apollo 11 can be flown. It starts in lunar
  orbit at GET 124:51:00, Eagle on its 47.3 by 9.5 n.mi. orbit and Columbia ahead on its 62.4
  by 56.6, phased so that the nominal coelliptic sequence falls on Apollo 11's times. P20 points
  the LM at Columbia and tracks it with the rendezvous radar; P32 (CSI), P33 (CDH), P34 (TPI on
  the 26.6° elevation angle) and P35 (midcourse corrections) compute the burns from the CSI
  PAD, and P41 shows the velocity to gain (N85) while the crew translates with the RCS. Then the
  braking, flown on the radar's range and range rate, ends in station-keeping (within 200 ft,
  under 1 ft/s) or a missed rendezvous (128:15:00, RCS dry, crash). Both computers fly it: the
  simplified one gains P20, P32–P35, P41 and their nouns; Luminary099 runs its own, the
  rendezvous radar and the THC wired as hardware. With the scripted crew both reach
  station-keeping, CSI within 0.1 ft/s of Apollo 11's 51.5. The tapes read RNG and RNG RT,
  Columbia shows in the window, CAPCOM speaks Ron Evans' calls and Michael Collins calls from
  Columbia, and the debrief charts the range and range rate against the crew's call-outs, lists
  the burns beside Apollo 11's and scores the rendezvous. Saved flights record the phase and the
  THC.
- THC translation keys (APS-103): `U`/`O`, `L`/`J`, `I`/`K` push the thrust/translation
  controller up/down, right/left, forward/aft for half a second a press.
- Time warp ×50 and ×100 (APS-103), for the rendezvous' long coasts.

- Apollo 12 (APS-106): `m` on the mission select screen chooses Apollo 12's powered descent to
  Surveyor III. It starts at GET 110:10:38 from the Apollo 12 mission report's PDI state and
  LM-6's masses; the computer's navigation is 4,200 ft off downrange until the ground uplinks the
  landing site update at 110:22:27 (`u` turns it off: the landing then falls about 1.3 km short).
  Both computers land within 200 m of the Surveyor. CAPCOM speaks Pete Conrad's descent as Gerry
  Carr called it; the debrief charts the flight against Apollo 12 and gives the distance to
  Surveyor III. Saved flights record the mission; older saves load as Apollo 11.
- Apollo 14 (APS-113): `m` also chooses Apollo 14's descent to Fra Mauro, from GET 107:52:26
  with the Apollo 14 mission report's PDI state and LM-8's masses, and its failed ABORT switch.
  Without the workaround both computers start P70 at ignition and the flight ends as an abort;
  with it, keyed as adapted to Luminary099 (at the flashing V99 after TIG `V21N01E 1011E 107E`
  then PRO; after ignition `V25N07E 105E 400E 0E` and `V21N01E 1011E 77E`), Antares lands within
  200 m of its target. `V25N07E 105E 400E 1E` enables the aborts again. CAPCOM speaks Fred
  Haise's calls and reads the keys up; the debrief charts the flight against Apollo 14.
- Simplified computer: nouns 01 (machine address, then the word) and 07 (set or reset bits) over
  a small erasable model (MODREG at 1011, LETABORT in FLAGWRD9 at 105); P63IGN sets LETABORT,
  TIG-0 schedules the throttle-up only in P63, and R10 starts P70 or P71 on the ABORT or ABORT
  STAGE discrete.
- Ascent to orbit (APS-102): phase 07 of Apollo 11 can be flown. It starts at Tranquility Base
  at GET 124:18:00, the LM at rest with the ascent stage's masses (10,776.6 lb at lift-off) and
  the computer in P12: PRO at V06N33 (TIG 124:22:00), load the PAD's insertion targets at
  V06N76 (`V25N76E +55349E +00322E +00017E`) and PRO, then at the flashing V99 press ABORT STAGE
  (`S`) and PRO. Staging leaves the descent stage on the surface and arms the ascent engine
  (3,464 lbf, 309.4 s, no throttle). P12 flies the vertical rise, the pitch-over and the
  insertion: both computers reach about 60,000 ft, 32 ft/s up and 5,535 ft/s after a 438 s burn,
  an orbit of about 45 by 9 n.mi. CAPCOM speaks Ron Evans' calls; the debrief charts the ascent
  against Apollo 11's and gives the insertion and the orbit. Saved flights record the phase.
- Simplified computer: P12 (V06N33, V06N76 loadable, the ignition sequence with V06N74 and V99,
  the vertical rise and the ascent guidance to the injection altitude) and nouns 33, 74 and 76;
  the ascent configuration of the autopilot and of the mass monitor.
- Luminary099 is set up for the ascent: the LM at rest on the site, the CSM overhead, APSFLAG and
  TIG loaded; its own P12 flies the ascent.

### Changed

- The fuel margin "Apollo 11" is now named "as flown", the load of the mission chosen.
- With six options, the briefing on the mission select screen lists them in two columns when a
  short terminal leaves too few rows.
- Simplified computer's DAP (APS-103): inside the deadband it lets a slow drift back toward the
  attitude run instead of reversing it, and fires no pulse that would not reduce the rate error,
  so a long attitude hold no longer chatters away the RCS. The descent's pinned states moved by
  less than the tolerances.

## [0.1.0] - 2026-12-16

### Fixed

- AGC emulator (APS-87): an EDRUPT taken for a pending interrupt resumes by running again (BRUPT
  keeps the EDRUPT word, as in the Virtual AGC), which Luminary099's DAP relies on; the throttle
  command stops at FMAXODD, so the computer can throttle back down from full thrust.
- AGC CPU (APS-83), checked against the Virtual AGC engine: FB, EB, BB and Z read sign-extended
  (LXCH FBANK lost banks 20 to 43); DV gives a +0 zero quotient; TS Z with overflow jumps without
  skipping; DAS on L,Q keeps its high sum; only instructions that write their operand back
  re-edit CYR, SR, CYL and EDOP; indexed RELINT, INHINT, EXTEND and RESUME act as such; EDRUPT
  vectors to a requested interrupt; writes to channels 13, 33 and 77 follow the hardware; no
  interrupt is taken just before INHINT, RELINT or EXTEND.

### Added

- Emulator debugging tools (APS-88): `g` opens the AGC debugger in flight.
  - It shows the computer halted or running, A, L, Q, Z, B, the banks and the listing around the
    instruction about to run, with its Luminary099 file and line.
  - Single steps, halt and run, breakpoints on the current instruction, an address or a label.
    A halted computer holds the flight still, and a breakpoint opens the debugger.
  - `apollosim-rope::SourceMap`: the Luminary099 listing line of every rope word.

- Fly the descent with Luminary099 (APS-87): `c` on the mission select screen chooses the
  computer, the simplified one or Luminary099 on the emulator (`Options::computer`, saved with
  the flight).
  - `emulator::Luminary` starts Luminary099, loads its DAP data, LM-5's prelaunch erasable load,
    the state vectors, REFSMMAT, mass, landing time and clock, and holds the Moon still for it.
  - P63, P64, P65, P66 and P68 run from the original code to a landing; with the alarms on, the
    rendezvous radar's cycle stealing and V16N68 raise 1202 and 1201 as on Apollo 11.
  - The emulator sends DOWNRUPT every 20 ms, and keys pressed together 0.15 s apart.
  - `apollosim-rope` is published: `apollosim-agc` depends on it.

- Spacecraft interfaces for the emulator (APS-86): `emulator::Spacecraft`.
  - The IMU CDUs and PIPAs, landing radar reads, crew switches, clicks and hand controller go in
    through counters and channels.
  - The engine, throttle, trim, radar position, jets, needles and landing analog displays come
    out.
  - The rendezvous radar CDU jitter of Apollo 11 can be switched on.

- Emulator validation (APS-85): Luminary099's self-check (option 10) runs clean for two full
  passes, catches a corrupted rope word with alarm 01102, and SHOW-BANKSUM matches all 36 banks.

- The emulated computer and its DSKY (APS-84): `emulator::Computer` implements `Agc`.
  - Channel 10 relay words drive the digits, signs and warning lamps, and channels 11 and 13
    drive the other lamps.
  - Keys raise KEYRUPT1 through channel 15; PRO goes to channel 32.
  - Luminary099 answers V05N09, V35 (lamp test) and V16N36 from the keyboard.

- AGC counters, timers and alarms (APS-83).
  - The scaler times TIME1 to TIME6 and LOSCALAR/HISCALAR (channels 4 and 3).
  - Counter sequences (PINC, MINC, PCDU, MCDU, DINC, SHINC, SHANC) steal a memory cycle each;
    timer overflows carry into TIME2 or request T3RUPT, T4RUPT, T5RUPT and T6RUPT.
  - The TC trap, the rupt lock and the night watchman restart the computer (GOJAM), latch their
    bit in channel 77 and light RESTART.
  - Luminary099 runs its waitlist, T4RUPT and DAP idler with no restart.

- AGC CPU core (APS-82): `apollosim-agc::emulator`, the Block II processor.
  - Ones'-complement words, and A and Q on 16 bits.
  - Banked erasable and fixed memory, with the superbank bit; I/O channels.
  - All basic and extracode instructions, timed in memory cycles.
  - INDEX through the B register, and interrupts with RESUME.
  - Every instruction is unit-tested, including ±0, overflow and the manual's DV examples.
  - From a GOJAM, Luminary099 runs its restart code and settles in its idle loop.

- Core rope (APS-81, ADR 0002): `apollosim-rope` embeds the proofed octal listing of Luminary099
  (Virtual AGC `Luminary099.binsource`, public domain) and reads it into 36 banks of 1,024 words.
  Each bank is checked against its checksum word. The reference image has SHA-256 `a6492da9…5181`.

- Demo recording (APS-93): `scripts/demo.sh` plays `demo/landing.tape` with VHS: a saved flight
  (written by the `demo_flight` example of `apollosim-sim`, 20 s into P64) is resumed, landed by
  the computer at ×10, then debriefed; the README and the website show `assets/demo.gif`. The
  `demo.yml` workflow records it on pull requests that change it and, called by the release
  workflow, attaches a fresh `apollosim-demo.gif` to each release.

- Linux packages and a Homebrew formula (APS-92): each release attaches `.deb` and `.rpm`
  packages for Linux x86_64 and ARM64, built from the archived binaries and smoke-tested
  (`scripts/linux-packages.sh`); stable releases update the formula in the `jjmartres/homebrew-tap`
  repository when the `HOMEBREW_TAP_TOKEN` secret is set (`scripts/homebrew-formula.sh`, from
  `packaging/homebrew/apollosim.rb.in`). CI renders the formula and builds the packages.

- crates.io and cargo-binstall (APS-91): the release workflow publishes `apollosim-agc`,
  `apollosim-sim`, `apollosim-tui` and `apollosim` after the smoke tests, when the
  `CARGO_REGISTRY_TOKEN` secret is set; `cargo binstall apollosim` fetches the release archive
  (binstall metadata, checked by `scripts/check-binstall.sh`); a CI `Package` job packages and
  builds every crate from its packaged sources. `apollosim-rope` is not published yet.

- Save and resume (APS-74). `w` saves the flight in one slot, `flight.txt` next to the settings;
  on the mission select screen the saved flight's GET is listed and `l` resumes it, the player at
  the controls. The save is the flight's recording (`Recording::to_text`, versioned text, read
  back by `from_text` with a one-line reason when it cannot be); `Flight::resume` flies it again
  to its last step, so the simulation and the computer are restored to the bit (a 20-minute
  flight in about 0.5 s in release). The header shows what happened until the next key.

- Flight recorder, replay and debrief (APS-73). A flight records its options, seed, DSKY keys and
  every change of the crew's controls by step (`scenario::Recording`); `Flight::replaying` flies
  it again to the bit, the player's own inputs ignored, REPLAY in the header. A one-second trace
  keeps the altitude, altitude rate and descent propellant (`scenario::Sample`). The debrief
  (`d` in flight, and by itself 10 s after the LM comes to rest) charts them against Apollo 11's
  sourced profile (`debrief::ALTITUDE`, `RATE`, `fuel_profile`: SRC-08 at PDI, the ALSJ
  commentary and the crew's call-outs) and gives the outcome, the distance from the target, the
  propellant left, the touchdown speed and a score out of 100 (a game rule: `debrief::score`);
  `r` replays, `Esc` returns to the flight. The tui's `DebriefView` draws it; a "debrief"
  mock-up joins the screenshots.

- Apollo 11 powered descent scenario (APS-72): launching "05 Powered descent" flies it. The
  simulation's `scenario::Flight::apollo11` starts at GET 102:23:05, ten minutes before PDI, on the
  orbit through the mission report's best-estimate PDI point (49,376 ft, 5,564.9 ft/s, 0.03°, at
  the arc between 1.037°N 39.371°E and the 0.691°N 23.72°E target), with LM-5's masses (table
  B-1 less the loads, the descent propellant less descent orbit insertion), the computer in P63,
  the crew's switches in the descent configuration, the event log and CAPCOM. With PRO answered
  at V99 and V06N64 only, the computer lands within 1 km of the target: ignition near 102:33:05,
  P64 at 102:41:27 (flown: 102:41:32). The cockpit shows every instrument live: the commander's
  window with the sky, the designated site, the shadow and the dust; the DSKY; the FDAI; the
  ALT/ALT RATE tapes and the cross-pointer; the propulsion panel; the mission log with CAPCOM; the
  header gives the program and the GET. Difficulty options on the select screen: `a` the Apollo 11
  alarms (`--apollo11-alarms` turns it on first), `b` the boulder fields (`Terrain::boulders`),
  `f` the fuel margin (−300 or −600 lb). `Esc` leaves the flight for the select screen.
- Crew controls bound to keys (APS-72, the APS-111 proposal): `a` mode control AUTO or ATT HOLD,
  `]`/`[` rate-of-descent clicks, the arrows and `,` `.` hand-controller clicks (the landing point
  in P64), `m` MODE SEL, `x` X-POINTER SCALE, `o` PRPLNT QTY MON, `A` ABORT and `S` ABORT STAGE;
  listed in the help (now in two columns, wrapped, when one does not fit) and `--help`.
- `SimClock::at` starts a clock at a ground elapsed time; `Simulation::with_terrain` and
  `starting_at` build a run on a given terrain and clock; the cross-pointer shortens its read-out
  when narrow.

- Mission select screen (APS-71): `apollosim` now opens a title screen, as in the mock-up, with
  the Earthrise art, the APOLLOSIM title, the nine phases of Apollo 11 and the chosen phase's
  briefing (difficulty, duration, program alarms). `↑`/`↓` (or `k`/`j`) choose and `Enter`
  launches. Only the powered descent can be flown: it opens the cockpit, and the mission clock
  starts there, from 000:00:00. The other phases read "coming soon" and cannot be launched. On
  this screen no key reaches the computer; `t`, `?` and `q` work as everywhere. The phases come
  from one catalogue, the simulation's `mission::PHASES`; the screen is the `MissionSelect`
  widget, whose art is kept in an `ArtCache` (12 ms to paint at 160×46, 0.12 ms a frame after).
  `apollosim dsky` still opens the DSKY sandbox directly.
- CAPCOM call-outs (APS-65): the simulation's `capcom::Capcom` speaks when the vehicle's state
  calls for it, with the words and delays of the Apollo 11 transcript: the Go on a 1201 or 1202
  alarm (27 s for the first, 6 s and "Same type" after), the throttle down acknowledged, "looking
  great" at 7, 8 and coming up 9 minutes of burn, the Go for landing 26 s after P64, "60 seconds"
  and "30 seconds" on the 94 s countdown to Bingo from the DES QTY light (contact cancels them),
  "We copy you down, Eagle" and the "Tranquility" reply after shutdown. Each call-out is said once
  and goes into the mission log (`EventKind::Capcom`, `EventLog::record`), shown as "CAPCOM: …".
  A replay of the Apollo 11 events puts every call-out within 5 s of the transcript.
- Propulsion panel and event log (APS-64): the `PropulsionPanel` widget shows the FUEL and OXID
  quantities of the descent tank set the PRPLNT QTY MON switch selects (DES 1, DES 2, blank at
  OFF; from 95% down), the THRUST indicator's CMD and ENG scales, the RCS A and B quantities and
  the DES QTY warning light (5.6% in any tank, no master alarm). The simulation's `events::EventLog`
  records each program change, DSKY light on or off, descent engine start or stop, DES QTY and
  lunar contact once, with its mission elapsed time (the last 256); `log_lines` turns it into
  `Timeline` entries, the PROG alarm and DES QTY in the alarm tone. `rcs::quantity` gives each RCS
  system's propellant in percent. 9 µs at 32×10 cells.
- Cross-pointer horizontal velocity indicator (APS-63): the `CrossPointer` widget shows forward
  and lateral velocity on two crossed pointers at 20 ft/s (LO MULT) or 200 ft/s (HI MULT, X10
  placard) full scale, pinned beyond, with read-outs and an OFF flag; the MODE SEL switch picks the
  landing radar (Vza, Vya), the computer or the abort guidance (not simulated). The simplified
  computer drives it as Luminary's R10 did (`Commands::cross_pointer`: the horizontal velocity on
  the cross-range and downrange axes turned by the outer gimbal angle, in 0.5571 ft/s counts
  limited to 199.9989 ft/s, every 250 ms). 12 µs at 24×12 cells.
- Altitude and altitude-rate tapes (APS-62): the `TapeMeter` widget draws the ALT and ALT RATE
  indicators as two tapes moving past a fixed index by a quarter of a cell, graduated finer as the
  LM gets lower (feet, then nautical miles above 99,999 ft), altitude held at 400 nmi and rate
  pinned at ±700 ft/s, with read-outs and an OFF flag. The MODE SEL switch picks the source: the
  landing radar, the computer or the abort guidance (not simulated). The simplified computer drives
  the meter as Luminary's R10 did (`Commands::altitude_meter`: altitude rate then altitude every
  250 ms from descent ignition with MODE SEL at PGNCS, `Crew::mode_select_pgncs`). 18 µs at 30×20
  cells.
- FDAI attitude indicator (APS-61): the `Fdai` widget draws the attitude ball from the three IMU
  gimbal angles (the stable member seen along the roll axis, its horizon splitting a light and a
  dark half), the rate needles at 5°/s or 25°/s full scale as the RATE SCALE switch selects, the
  error needles at 5 1/16° full scale, both pinned beyond, and the roll, pitch and yaw read-outs.
  The simplified computer drives the error needles as Luminary's NEEDLER did
  (`Commands::needles`: the autopilot's errors in IMU error counter counts, refreshed every
  200 ms, zero with the autopilot off). 0.3 ms at 40×22 cells.

- Low-altitude effects (APS-55): the views cast the LM's shadow (`TerrainView::shadow`), from its
  outer shape (`apollosim_sim::shape`: two stages, four legs, four footpads, dimensions from the
  Grumman structures study guide), where the Sun puts it: downrange, 10.9° below the horizontal,
  in the commander's window in the final descent. Below 100 ft, `TerrainView::dust` veils the
  ground with a sheet of dust moving radially outward, denser lower down and with more thrust, the
  ground still visible through it (mission report). 1.5 ms for the 100×36 window.

- Sky, Earth and lighting (APS-54): `apollosim_sim::sky` ports the flown computer's ephemeris
  (LSPOS), lunar orientation (MOONMX) and 37-star catalogue to give the Sun, the Earth and the stars
  at the landing site for any mission time: at touchdown the Sun stands 10.9° high in the east and
  the Earth 58.7° high in the west, 67% lit. The views draw the Earth at its apparent size, lit on
  the Sun's side, and the stars when no ground is in view; windows-up during braking the Earth is in
  the commander's window. `moon::sun()` now comes from the ephemeris; 0.9 ms for the 100×36 window.

- LPD reticle and window geometry (APS-53): `CommanderWindow` shows the terrain through the
  commander's forward window as seen from his design eye (outline from the Grumman LM structures
  study guide, figure 25), the cabin around it, the landing point designator scale in degrees
  below the body Z axis (the angle N64 shows, R-695) and the designated site, which sits on the
  scale at the computer's LPD angle; 1.4 ms for the 100×36 window. `Camera` and
  `TerrainView::aim` share one projection; the simplified computer exports `lpd_angle`.

- Procedural lunar terrain in perspective (APS-52): `TerrainView` renders the surface seen from
  the LM into the half-block raster, one ray per pixel against the landing-site sphere (the horizon
  dips with altitude), craters lit by the Sun 11.1° high in the east, small craters and boulders
  left out below the pixel footprint (no aliasing); 2.1 ms at the approach. The terrain gains
  West crater (180 m across, 400 m uprange of the site) and its boulder field; the radar sees the
  crater, which moves the P66 landing point slightly.

- Half-block rendering engine (APS-51): `Pixels`, a reusable raster at 2×2 samples per displayed
  pixel, drawn as half-block cells with a rounded average; a criterion benchmark of the 100×36
  window (1.4 ms with `HalfBlocks`, 1.6 ms with `Pixels`, against an 8 ms budget).

- Touchdown detection and landing assessment (APS-45): four footpads and three 5.6 ft probes
  (TN D-6850); LUNAR CONTACT when a probe reaches the ground; at the first footpad the LM rests and
  the landing is judged against the landing gear's design (10-7-4 velocity envelope, 12° slope,
  attitude, rates, boulders): nominal, hard landing, tip-over or crash; ABORT or empty descent
  tanks end the descent first. The terrain gains boulders, felt by the footpads and probes only.
  From the pre-PDI orbit, a levelled P66 landing is nominal at 2.4 ft/s, 26 m from the site.

- P66 and P68 in the simplified computer (APS-36): ATT HOLD and a rate-of-descent click take
  over from the automatic landing (R13); each click moves the commanded altitude rate by 1 ft/s
  and the throttle follows it every second (RODCOMP); the hand controller commands attitude
  rates in ATT HOLD (20°/s at full deflection); V37E68E confirms the landing with V06N43
  (latitude, longitude, altitude). From the pre-PDI orbit, a P66 landing reaches the surface at
  0.7 m/s.

- P64 and P65 in the simplified computer (APS-35): the approach phase with the landing point
  designator (V06N64 with the redesignation time and LPD angle), landing site redesignation by
  hand-controller clicks after PRO, the window turned toward the site, the landing radar antenna
  to position 2 before high gate, the altitude reasonableness test, and P65 velocity nulling at
  low gate. From the pre-PDI orbit, P65 comes 152 s after P64 at 48 m, 51 m from the site.

- P63, the braking phase, in the simplified computer (APS-34): ignition algorithm (IGNALG),
  BURNBABY countdown with ullage and V99 "please enable engine", quadratic guidance towards the
  Apollo 11 high-gate targets, throttle at the FTP until the commanded thrust is throttleable,
  landing radar altitude updates after V57, nouns 61 and 62, and the switch to P64 at high gate.
  From the pre-PDI orbit, throttle-down comes 380 s after ignition and P64 at 508 s
  (Apollo 11: 386 s and about 507 s).

- Digital autopilot in the simplified computer (APS-110): attitude hold (ATT HOLD, AUTO) and
  automatic maneuvers of the thrust axis at the selected rate, firing the flight software's P, U
  and V jet groups every 100 ms; descent engine trim from the offset acceleration (TIMEGMBL);
  the LM mass kept by SERVICER (MASSMON).

- LGC navigation in the simplified computer (APS-109):
  - the body-to-stable-member matrix from the CDU angles every step;
  - a loadable state vector, brought forward every 2 s from the accelerometer pulses by SERVICER's
    average-G integration with the Moon's central gravity;
  - deterministic `sin` and `cos` in `apollosim-agc::trig`.

- Inertial measurement unit model in `apollosim-sim` (APS-108):
  - gimbal angles from the attitude in the flight software's Y-Z-X order, at CDU resolution, and
    PIPA pulses of 1 cm/s counting the non-gravitational velocity change, the fraction carried;
  - the simulation hands the computer the IMU reading every step; force models tell the gravity
    they apply;
  - deterministic `atan`, `atan2` and `asin` in `apollosim-agc::trig`, shared by both crates;
  - the roadmap splits the prerequisites of P63 into APS-108 (IMU), APS-109 (LGC navigation) and
    APS-110 (LGC digital autopilot).

- Reaction control system and attitude dynamics in `apollosim-sim` (APS-43):
  - the sixteen LM RCS jets in four quads, numbered, named and wired to channels 5 and 6 as in
    the flight software, 100 lbf each (89.6 lbf for the down-firing jets above the descent stage),
    fired by the computer's jet command each step;
  - systems A and B each drain their own propellant from the Apollo 11 load, a dry system cannot
    fire, and each system's quantity is exposed for the RCS A and B gauges;
  - rigid-body attitude dynamics (Euler equations, gyroscopic coupling) with an inertia following
    the vehicle mass through the flight software's own one-jet acceleration fits; the descent
    engine's torque now turns the vehicle too;
  - force models report their torque and can be added together: `Lm` flies the descent engine and
    the jets around the Moon as one model.

- Lunar environment and landing radar in `apollosim-sim` (APS-44):
  - central lunar gravity with the flight software's constant, addable to any force model, in a
    Moon-centred frame anchored on the Apollo 11 landing site as loaded in LM-5's computer;
  - a seeded, platform-identical crater terrain around the landing site, flat at the site;
  - the landing radar: slant range and velocity with noise, antenna positions 1 and 2 with the
    loaded tilt angles and 5 s of travel, data-good flags at the Apollo 11 acquisition ranges,
    zero-Doppler dropouts and the low-scale bit;
  - the computer interface gains the LR position 2 command and the antenna position and low-scale
    bits; the simulation hands the computer the radar reading every step.

- Descent propulsion system model in `apollosim-sim` (APS-42):
  - the descent engine throttles from 10% to 65% of its rated 10,500 lbf or sits at the fixed
    throttle point (92.5%), after a 0.2 s lag and at the throttle rate of the flight software;
  - propellant flows at the flight software's exhaust velocity, split at the Apollo 11 mixture
    ratio, from the LM-5 load; fuel and oxidizer quantities, the four tank gauges (0–95%) and the
    low-level light latched at 5.6% are exposed; the engine starves when fuel runs out;
  - the bell gimbals ±6° at 0.2°/s, and a stand-in trim loop keeps the thrust through the centre
    of gravity until the computer's autopilot exists;
  - force models can now take the computer's commands once per step.

- Deterministic flight-dynamics core in `apollosim-sim` (APS-41):
  - vehicle state: position, velocity, quaternion attitude, body rates and masses (dry, descent,
    ascent, RCS propellant);
  - pluggable force models integrated by a fixed-step fourth-order Runge–Kutta step, with only
    exactly rounded floating-point operations, so a run is bit-identical on every platform (a
    golden test pins a reference run in the three-OS CI);
  - a seedable xoshiro256** random generator;
  - the mission elapsed time is the single clock: one simulation step advances it, the vehicle and
    the guidance computer together.

- Executive, waitlist and restarts in the simplified computer (APS-32):
  - jobs with priorities in 7 core sets and 5 VAC areas, and a waitlist of 9 tasks, as in
    Luminary099;
  - overflow raises 1201, 1202 or 1203, records it in the N09 registers, lights PROG and restarts
    the computer in software, keeping the guidance state;
  - COMP ACTY shows when the computer is busy;
  - `--apollo11-alarms` re-lives Apollo 11: the descent workload with the rendezvous radar stealing
    15% of the computer's time; a monitor verb (V16 N68) overloads it into a 1202, and V05 N09
    shows the code.

- Verb/noun reference panel, `/` (APS-25):
  - lists the computer's verbs, nouns (with each register's layout and unit) and programs, with
    their Luminary099 names;
  - type to filter, arrows and page keys to scroll, `Esc` to close; in the cockpit and the
    sandbox;
  - drawn from the tables the simplified computer itself uses to accept or refuse an entry, which
    the `Agc` trait now publishes (`reference()`).

- DSKY sandbox, `apollosim dsky` (APS-24):
  - a full-screen DSKY on the simplified computer, to practise verbs and nouns;
  - keyboard and mouse as in the cockpit, with the DSKY always focused;
  - full DSKY from 61×36, side-by-side DSKY from 120×26;
  - `--help` documents the command.

- Simplified Lunar Guidance Computer with a verb/noun processor, a subset of PINBALL (APS-33):
  - display, monitor and load verbs (V01–V06, V11–V16, V21–V25), V32–V37 and V57;
  - nouns N09, N36, N60, N63, N64 and N68, in the flight software's units and digit layout;
  - OPR ERR, RSET, CLR and KEY REL as on the real DSKY;
  - the cockpit's DSKY now runs it: `v16n36⏎` shows the computer clock.

- `Agc` trait, the single interface to the guidance computer (APS-31):
  - DSKY keys and display;
  - one fixed step at a time: sensor data in (IMU, landing radar, crew switches), commands out
    (descent engine, thrust, gimbal trim, RCS jets);
  - a `MockAgc` stand-in for tests;
  - the application now holds its computer through the trait, a stand-in idling in P00 for now;
  - the design is recorded in the first architecture decision record (`docs/adr/0001-agc-trait.md`).

- DSKY keypad input:
  - from the keyboard: `v` VERB, `n` NOUN, `0-9`, `Enter` ENTR, `c` CLR, `p` PRO, `k` KEY REL,
    `r` RSET;
  - `+` and `-` press the sign keys when the DSKY has the focus;
  - by clicking a key with the mouse;
  - the key shows pressed for 150 ms;
  - presses produce channel-15 keycodes, for the computer to come (APS-31);
  - the help, the footer and `--help` list the DSKY keys.

- DSKY in the cockpit:
  - status lamps, the seven-segment display with ghost segments, and the keypad, as in the
    mock-ups;
  - a side-by-side arrangement in the compact layout;
  - flashing VERB/NOUN blink at 1.5 Hz;
  - it shows the idle computer (PROG 00) until a computer drives it.

- DSKY display model in `apollosim-agc` (`dsky`), independent of the screen:
  - PROG, VERB, NOUN, and R1–R3 with a sign and five digits, each digit blankable;
  - the 14 status lights of the Apollo 11 LM DSKY, plus COMP ACTY;
  - VERB/NOUN flashing.

- Help overlay:
  - `?` shows every key, grouped by context (Mission, View, General); `?` or `Esc` closes it,
    and the other keys keep working underneath;
  - the footer shows the keys of the current screen and drops whole entries, keeping `? help` and
    `q quit`, when the terminal is narrow;
  - the overlay, the footer and the Keys section of `--help` come from one binding table.

- Responsive cockpit:
  - the screen is the cockpit shell: header, window, DSKY, four instrument panels and a footer of
    keys;
  - full at 160×48 or more, as in the mock-ups;
  - compact at 120×36 or more: one main view at a time, `tab` swaps the window and the DSKY;
  - smaller terminals get a message with the current and required sizes;
  - in the full layout, `tab` moves the focus;
  - the window panel holds the pre-flight information; the other panels name the epic that will
    fill them.

- Display fallbacks:
  - `--no-nerd-font` (or `nerd_font = false` in `settings.toml`) draws plain half-block label
    ends instead of the Nerd Font caps;
  - on terminals without 24-bit colour (detected from the environment, or forced with
    `--colors 256` / `colors = "256"`), every colour is mapped to the nearest entry of the
    256-colour palette;
  - the splash shows the display mode and writes the clock state in a pill.

- Theme selection: `t` cycles the Catppuccin flavor (Latte → Frappé → Macchiato → Mocha). The
  screen names the current flavor.
  - The choice is saved in `settings.toml` in the platform configuration folder and restored at
    start-up.
  - `--theme <flavor>` overrides it for one session.
  - A damaged settings file or a failed save never stops the simulator; a warning is printed
    after the session.
- Widget library in `apollosim_tui::widgets`, taken from the mock-ups:
  - `Panel`, `Pill`, `StatusLight`, a seven-segment `Register`, a half-block canvas
    (`HalfBlocks`), `Gauge`, `Tape` and `Timeline`;
  - a shared `tone::Tone` that gives each meaning (normal, good, info, warning, alarm) its theme
    colour.

  Every widget is drawn with the theme and has snapshot tests in the four flavors. The mock-up
  example is rebuilt on top of them, and its output is unchanged.
- Live mission clock: simulated time advances in fixed 20 ms steps, independently of the redraw
  rate (about 60 frames per second), with input handled without blocking. `space` pauses and
  resumes; `+`/`=` and `-` set the time warp (×1, ×2, ×5, ×10). After a stall (suspended process,
  frozen terminal) the clock catches up at most 0.25 s instead of jumping. `apollosim --help` lists
  the keys.
- Historical source inventory (`docs/sources.md`): 24 primary sources with verified links, rights,
  usage and dependent epics, an epic matrix, known gaps and the `[SRC-nn location]` citation
  convention, referenced from CONTRIBUTING and the pull request template.
- Project website (<https://jjmartres.github.io/apollosim/>): one page in Catppuccin Latte or
  Mocha (system preference, toggle remembered) whose centrepiece is an animated replay of the
  Apollo 11 powered descent — mission clock, DSKY, gauges, 1202/1201 alarms, P63 to P66 and the
  crew and CAPCOM callouts, every time and quote from the Lunar Surface Journal — followed by the
  screens, install guide and today's controls. The `Site` check assembles it and verifies its links
  on every pull request; pushes to `main` and release tags deploy it to GitHub Pages.

### Changed

- Launching the powered descent from the mission select screen builds the Apollo 11 flight
  instead of an idle cockpit at MET 000:00:00 (APS-72).
- A positive pitch trim drive tilts the descent engine thrust toward −Z, the flight software's
  convention (it tilted toward +Z) (APS-110).
- RSET also clears the alarm codes that N09 shows, as the flight software's ERROR routine does
  (APS-32).
- No state is shown by colour alone: unlit DSKY lights are dim and not bold, and a focused
  panel's title starts with `◆`. The screenshots are regenerated.

## [0.1.0-rc.1] - 2026-12-10

### Added

- Project bootstrap: Rust crate, splash screen, CI and release pipelines.
- Catppuccin theming (Latte, Frappé, Macchiato, Mocha) in `apollosim_tui::theme`.
- Roadmap with epics and user stories in `docs/roadmap.md`.
- UI mock-ups (`crates/apollosim-tui/examples/mockup.rs`) and their screenshots in `assets/screenshots/`.
- spec-kit scaffolding and project constitution v1.0.0 in `.specify/memory/constitution.md`.
- Contribution guide (`CONTRIBUTING.md`), Story and Bug issue forms, and a pull request
  template with the constitution checklist.
- Cargo workspace of five layered crates (`apollosim`, `apollosim-tui`, `apollosim-sim`,
  `apollosim-agc`, `apollosim-rope`) with shared metadata and lints, and a layering check
  (`scripts/check-layering.sh`) run in CI.
- Supply-chain policy (`deny.toml`) checked by cargo-deny on every pull request and weekly,
  and reproducible branch protection for `main` (`scripts/protect-main.sh`).
- Trivy scan (vulnerabilities, secrets, misconfigurations) with results in code scanning,
  Dependabot security updates (`scripts/repo-security.sh`), grouped Dependabot updates, and
  every CI action pinned to a commit SHA.
- Coverage gate: CI fails unless workspace line coverage is above 90% (`scripts/coverage.sh`),
  with a per-file summary, an lcov artifact and a self-hosted README badge; the splash event loop
  moved to a tested `app` module.
- `apollosim --version` / `--help` command-line flags.
- Release pipeline checks: tag/version/changelog pre-flight, native build of every target
  (Intel macOS runner) and smoke test of each published archive.
