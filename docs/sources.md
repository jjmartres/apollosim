# Historical sources

apollosim models the Apollo 11 lunar landing from primary sources (constitution principle I,
*Historical fidelity*). This page lists those sources, what each one is used for, which epics depend
on it, and what is still missing. Every value, procedure, alarm or display that claims to be
historical cites one of these entries (see [Citing sources](#citing-sources)).

- **Links checked**: 2026-12-10. Hosts move: the Apollo Lunar Surface Journal and Apollo Flight
  Journal left `nasa.gov/history/alsj` / `afj` for [apollojournals.org](https://apollojournals.org);
  the old URLs now land on a generic NASA page. NASA reports also give their NTRS record, an
  institutional copy that has stayed stable.
- **Apollo 11 hardware and software**: Lunar Module LM-5 *Eagle*, Luminary 1A (Luminary099) in the
  LM guidance computer, Command Module CM-107 *Columbia* with Colossus 2A (Comanche055). Each entry
  states whether it matches Apollo 11 exactly, is the *nearest* available version, or is *later*.
- **Rights**: stated as each host states them, never upgraded:
  - **Public domain / public use permitted**: U.S. government work, as declared by the host
    (NTRS "public use permitted", repository statement).
  - **Site terms**: the content is copyrighted by its editors; link to it and quote briefly with
    attribution.
  - **Unknown**: scans of contractor documents (Grumman, MIT Instrumentation Laboratory) without a
    rights statement on the hosting page.
- **Policy**: the project links to sources and quotes short excerpts with attribution; it does not
  redistribute scans. Secondary sources (books, articles) are context only and are not cited for
  values.

## Sources

### Flight software

#### SRC-01 · Luminary099 source code (LM, Apollo 11)

- **What**: assembly source of Luminary 1A, revision 099, the LM guidance computer program flown on
  Apollo 11 ("Assemble revision 001 of AGC program LMY99 by NASA 2021112-061, 16:27 JUL. 14, 1969").
- **Author**: MIT Instrumentation Laboratory for NASA; transcribed by the Virtual AGC project.
- **Version**: exact match for Apollo 11.
- **Link**: <https://github.com/chrislgarry/Apollo-11/tree/master/Luminary099>
- **Rights**: public domain, per the repository README ("Copyright: Public domain").
- **Usage**: landing programs P63/P64/P66 (`THE_LUNAR_LANDING.agc`,
  `LUNAR_LANDING_GUIDANCE_EQUATIONS.agc`), throttle (`THROTTLE_CONTROL_ROUTINES.agc`), radar read-in
  (`RADAR_LEADIN_ROUTINES.agc`), cross-pointer and tape displays (`LANDING_ANALOG_DISPLAYS.agc`),
  ignition (`BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`), alarms, executive behaviour; the Sun and
  Moon ephemeris (`LUNAR_AND_SOLAR_EPHEMERIDES_SUBROUTINES.agc`, LSPOS), the Moon-fixed frame
  (`PLANETARY_INERTIAL_ORIENTATION.agc`, MOONMX), and from `CONTROLLED_CONSTANTS.agc` their 1969–1970
  constants, the 37 navigation stars, REMDIST and RSUBE; the FDAI error needles
  (`DAPIDLER_PROGRAM.agc`, ALTDSPLY and NEEDLER); the landing analog displays
  (`LANDING_ANALOG_DISPLAYS.agc` R10, ARCONV, ARTOA, P63IGN) and the X-pointer drive (LATFWDV,
  VMONITOR, MAXVBITS; `SERVICER.agc` UHYP/UHZP; `T4RUPT_PROGRAM.agc` GPMATRIX).
- **Epics**: APS-20, APS-30, APS-50, APS-60, APS-70, APS-80.

#### SRC-02 · Comanche055 source code (CM, Apollo 11)

- **What**: assembly source of Colossus 2A, revision 055, the CM guidance computer program flown on
  Apollo 11 ("2021113-051, 10:28 APR. 1, 1969").
- **Author**: MIT Instrumentation Laboratory for NASA; transcribed by the Virtual AGC project.
- **Version**: exact match for Apollo 11.
- **Link**: <https://github.com/chrislgarry/Apollo-11/tree/master/Comanche055>
- **Rights**: public domain, per the repository README.
- **Usage**: CM programs (P52 alignment, rendezvous, entry) for later mission phases; the CSM
  wiring decided in ADR 0003 (`ERASABLE_ASSIGNMENTS.agc`, `P40-P47.agc`, `TVCDAPS.agc`,
  `REENTRY_CONTROL.agc`, `STAR_TABLES.agc`).
- **Epics**: APS-100.

#### SRC-03 · jjmartres/Apollo-11 (project copy of SRC-01 and SRC-02)

- **What**: fork of chrislgarry/Apollo-11 kept by the project so that the exact revision used to
  build the core rope (APS-80) is pinned.
- **Link**: <https://github.com/jjmartres/Apollo-11>
- **Rights**: as SRC-01 / SRC-02.
- **Usage**: the source the AGC emulator assembles; cite SRC-01/SRC-02 for behaviour, SRC-03 for
  the build input.
- **Epics**: APS-80.

#### SRC-04 · Virtual AGC project

- **What**: the reference effort that recovered, transcribed and emulates the Apollo software:
  annotated listings, scans of the original printouts, the yaAGC emulator and yaDSKY, and a large
  library of Apollo documents.
- **Author**: Ron Burkey and contributors.
- **Links**: home <https://www.ibiblio.org/apollo/>; Luminary page
  <https://www.ibiblio.org/apollo/Luminary.html>; annotated Luminary099 listing
  <https://www.ibiblio.org/apollo/listings/Luminary099/>; page scans
  <https://www.ibiblio.org/apollo/ScansForConversion/Luminary099/>; DSKY
  <https://www.ibiblio.org/apollo/yaDSKY.html>.
- **Rights**: per the site, Apollo-era software is "in the public domain, to the best of my
  non-lawyer understanding"; Virtual AGC's own programs are GPL; newly written documentation is
  public domain. Hosted document scans carry no individual statement (unknown).
- **Usage**: checking transcriptions against the scans, assembler and emulator behaviour, DSKY
  behaviour, document library.
- **Epics**: APS-20, APS-80 (the source map of the debugger, APS-88, is taken from the annotated
  listing).

#### SRC-05 · Luminary099 verb, noun and program lists

- **What**: the DSKY verb list (regular and extended), noun list with scaling and load restrictions,
  and program list, as written in the flight program itself.
- **Version**: exact match for Apollo 11.
- **Links**:
  <https://github.com/chrislgarry/Apollo-11/blob/master/Luminary099/ASSEMBLY_AND_OPERATION_INFORMATION.agc>
  (verb list from "VERB LIST FOR LUMINARY", noun list),
  <https://github.com/chrislgarry/Apollo-11/blob/master/Luminary099/PINBALL_NOUN_TABLES.agc>
  (noun tables, scale factors),
  <https://github.com/chrislgarry/Apollo-11/blob/master/Luminary099/EXTENDED_VERBS.agc>;
  annotated copy
  <https://www.ibiblio.org/apollo/listings/Luminary099/ASSEMBLY_AND_OPERATION_INFORMATION.agc.html>.
- **Rights**: as SRC-01.
- **Usage**: every verb/noun the simulated DSKY accepts, the display format and units of each noun
  (e.g. V16N68 during the descent), which nouns are load-protected.
- **Epics**: APS-20, APS-30, APS-80.

#### SRC-30 · Luminary099 octal rope listing (Virtual AGC)

- **What**: `Luminary099.binsource`, the octal listing of the Luminary 1A (build 099) core rope,
  transcribed from page images 1590–1733 of the original listing and proofed; 36 banks of 1,024
  words, each with its checksum word. The Virtual AGC build checks the yaYUL assembly of SRC-01
  against it.
- **Author**: Ron Burkey (transcription, 2009) and Steve Case (proofing), Virtual AGC project.
- **Version**: exact (the flown rope).
- **Link**:
  <https://github.com/virtualagc/virtualagc/blob/f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4/Luminary099/Luminary099.binsource>
  (pinned commit); page scans <https://www.ibiblio.org/apollo/ScansForConversion/Luminary099/>.
- **Rights**: public domain, as the file's header states.
- **Usage**: the core rope of the AGC emulator, embedded in `apollosim-rope` (ADR 0002); cite
  page images as `[SRC-30 p. 1590]`.
- **Epics**: APS-80.

#### SRC-40 · Comanche055 octal rope listing (Virtual AGC)

- **What**: `Comanche055.binsource`, the octal listing of the Colossus 2A (Comanche 055) core rope
  flown in Columbia, transcribed from the page images of the original listing (from page 1598)
  and proofed; 36 banks of 1,024 words, each with its checksum word. The Virtual AGC build checks
  the yaYUL assembly of SRC-02 against it.
- **Author**: Ron Burkey (transcription and proofing, 2009), Virtual AGC project.
- **Version**: exact (the flown rope).
- **Link**:
  <https://github.com/virtualagc/virtualagc/blob/f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4/Comanche055/Comanche055.binsource>
  (pinned commit); assembly listing <https://www.ibiblio.org/apollo/listings/Comanche055/>
  (link checked 2026-12-17).
- **Rights**: public domain, as the file's header states.
- **Usage**: the command module's core rope, embedded in `apollosim-rope` with its source map
  (APS-114, ADR 0003).
- **Epics**: APS-100.

#### SRC-41 · Apollo 11 Flight Journal, translunar injection and the first coast days

- **What**: the annotated air-to-ground transcript of Apollo 11 from Earth orbit to the second
  day: Day 1 part 2, "Earth Orbit and Translunar Injection" (the TLI PAD, "You are Go for TLI",
  the EMS ΔV counter, the cutoff read-back); part 3, "Transposition, Docking and Extraction" (the
  evasive burn's PAD at 003:59:24, its residuals and EMS); Day 2 part 1 (the MCC-2 PAD at
  025:49:20, "burn completed" at 026:45:38, MCC-1 cancelled). CAPCOM Bruce McCandless.
- **Author**: David Woods, Robin Wheeler and others (Apollo Flight Journal), from the NASA
  transcripts.
- **Version**: exact (the flight's transcript).
- **Link**: <https://apollojournals.org/afj/ap11fj/02earth-orbit-tli.html>,
  <https://apollojournals.org/afj/ap11fj/03tde.html>,
  <https://apollojournals.org/afj/ap11fj/04nav-housekeep.html> (the P52s at about 5:35 and
  9:22, the P23 sightings),
  <https://apollojournals.org/afj/ap11fj/05day2-mcc.html> (link checked 2026-12-17).
- **Rights**: NASA transcripts in the public domain; the commentary is the journal's, quoted
  briefly.
- **Usage**: the PADs, calls and crew actions of the translunar cruise (APS-104); cite as
  `[SRC-41 GET 003:59:24]`.
- **Epics**: APS-100.

#### SRC-42 · Yale Bright Star Catalogue, 5th revised edition

- **What**: the 9,110 stars brighter than about magnitude 6.5, with their J2000 positions and
  visual magnitudes (Hoffleit and Warren 1991, CDS catalogue V/50).
- **Author**: Dorrit Hoffleit and Wayne H. Warren Jr. (Yale University Observatory, NASA
  Astronomical Data Center).
- **Version**: exact (the 1991 revision).
- **Link**: <http://tdc-www.harvard.edu/catalogs/bsc5.html> (`ybsc5.gz`; link checked
  2026-12-17).
- **Rights**: public domain (a NASA ADC catalogue).
- **Usage**: the background of the CM optics views (APS-112): the 287 stars to V = 3.5,
  precessed to July 1969 by `scripts/bright-stars.py` into `stars_table.rs`.
- **Epics**: APS-100.

#### SRC-43 · Apollo Flight Journal — Apollo 11, Day 9: approach and entry

- **What**: the annotated transcript of Apollo 11's last day: the Entry PAD read up by CAPCOM
  Evans at 191:43:57 and updated at 194:16:57, the CM/SM separation, the entry interface, the
  blackout, the drogues, the mains and the splashdown, with the public affairs predictions.
- **Author**: David Woods, Frank O'Brien and others (Apollo Flight Journal, NASA History).
- **Version**: exact (the transcript).
- **Link**: <https://apollojournals.org/afj/ap11fj/26day9-approach-earth.html> and
  <https://apollojournals.org/afj/ap11fj/27day9-entry.html> (links checked 2026-12-17).
- **Rights**: NASA transcript (public domain); the commentary is quoted for facts only.
- **Usage**: the PAD (splash target, EMS range to go and speed, blackout times), the event
  times and CAPCOM's calls of the entry (APS-105); cite as `[SRC-43 GET 195:03:06]`.
- **Epics**: APS-100.

#### SRC-44 · Apollo Experience Report — Earth Landing System (TN D-7437)

- **What**: the CM's landing system: the forward heat shield jettison and drogue deployment at
  24,000 ft, the mains at 11,000 ft, reefing, and the splashdown speeds (32 ft/s on three mains,
  36 ft/s on two).
- **Author**: Robert B. West (NASA Manned Spacecraft Center), November 1973.
- **Version**: exact.
- **Link**: <https://ntrs.nasa.gov/api/citations/19740003586/downloads/19740003586.pdf> (link
  checked 2026-12-17).
- **Rights**: NASA technical note (public domain).
- **Usage**: the parachute sequence of the entry (APS-105).
- **Epics**: APS-100.

#### SRC-45 · Apollo Experience Report — Mission Planning for Apollo Entry (TN D-6725)

- **What**: the entry corridor, the guidance's phases and table I, the trim aerodynamic
  coefficients of Apollo 11's command module by Mach number.
- **Author**: Claude A. Graves and Jon C. Harpold (NASA Manned Spacecraft Center), March 1972.
- **Version**: exact.
- **Link**: <https://ntrs.nasa.gov/api/citations/19720013191/downloads/19720013191.pdf> (link
  checked 2026-12-17).
- **Rights**: NASA technical note (public domain).
- **Usage**: the CM's lift and drag (APS-105), the guidance phases beside SRC-02.
- **Epics**: APS-100.

#### SRC-46 · Entry Aerodynamics at Lunar Return Conditions Obtained from the Flight of Apollo 4 (TN D-5399)

- **What**: flight-derived entry aerodynamics of the Apollo CM; the reference area 129.35 ft².
- **Author**: Ernest R. Hillje (NASA Manned Spacecraft Center), October 1969.
- **Version**: exact.
- **Link**: <https://ntrs.nasa.gov/api/citations/19690029435/downloads/19690029435.pdf> (link
  checked 2026-12-17).
- **Rights**: NASA technical note (public domain).
- **Usage**: the CM's aerodynamic reference area (APS-105).
- **Epics**: APS-100.

#### SRC-47 · Apollo 11 Flight Journal, lunar orbit insertion (day 4)

- **What**: the annotated air-to-ground transcript of Apollo 11's fourth day: the approach to the
  Moon (the LOI-1 PAD read up at 072:51:24, McCandless's "around the corner" at 075:40:33, the
  loss of signal at 075:41:23), LOI-1 (TIG 075:49:49.65, the acquisition at 076:15:29, "Do you
  read?", the burn status), and LOI-2 (the PAD read up at 078:58:58, the call two minutes before
  the loss of signal, TIG 080:11:36.03, the acquisition at 080:33:21). CAPCOM Bruce McCandless.
- **Author**: David Woods, Robin Wheeler and others (Apollo Flight Journal), from the NASA
  transcripts.
- **Version**: exact (the flight's transcript).
- **Link**: <https://apollojournals.org/afj/ap11fj/11day4-approach.html>,
  <https://apollojournals.org/afj/ap11fj/12day4-loi1.html>,
  <https://apollojournals.org/afj/ap11fj/14day4-loi2.html> (link checked 2026-12-23).
- **Rights**: NASA transcripts in the public domain; the commentary is the journal's, quoted
  briefly.
- **Usage**: the PADs, times and calls of lunar orbit insertion (APS-122); cite as
  `[SRC-47 GET 078:58:58]`.
- **Epics**: APS-120.

#### SRC-48 · Apollo 11 Flight Journal, undocking and DOI (day 5)

- **What**: the annotated air-to-ground transcript of Apollo 11's fifth day before the landing:
  the LM's preparation and undocking ("The Eagle has wings" at 100:18:04), the DOI PAD read up at
  100:20:32 (TIG 101:36:14, N81 −75.8 +0.0 +9.8, HA 57.2, HP 8.5, ΔVR 76.4) and the PDI PAD,
  "Go for separation", Columbia's separation burn (100:39:52.9), the state vector uplinks,
  "Go for DOI" at 101:17:53, the loss of signal at 101:28 and the acquisition at 102:16. CAPCOM
  Charlie Duke.
- **Author**: David Woods, Robin Wheeler and others (Apollo Flight Journal), from the NASA
  transcripts.
- **Version**: exact (the flight's transcript).
- **Link**: <https://apollojournals.org/afj/ap11fj/16day5-landing-prep.html>,
  <https://apollojournals.org/afj/ap11fj/17day5-undock-doi.html> (link checked 2026-12-23).
- **Rights**: NASA transcripts in the public domain; the commentary is the journal's, quoted
  briefly.
- **Usage**: the PADs, times and calls of undocking and DOI (APS-123); cite as
  `[SRC-48 GET 100:20:32]`.
- **Epics**: APS-120.

#### SRC-49 · Apollo Lunar Surface Journal, Apollo 11 from touchdown to lift-off

- **What**: the annotated transcript of Eagle's stay at Tranquility Base: the end of the landing
  and the stay/no-stay calls (Stay for T1 at 102:47:06, T2 at 102:51:45), the post-landing
  activities and P57s (Rigel and Navi, Stay for T3 at 104:21:16), the EVA preparations, the first
  step (109:24:17), the closeout and the hatch closed (111:39:13), the rest, and the return to
  orbit: the drift check on Capella, the ascent PAD read up at 122:51:36 (TIG 124:22:00, N76 55349
  00322 +0017), the CSI PAD and the lift-off alignment. CAPCOMs Charlie Duke, Bruce McCandless,
  Owen Garriott and Ron Evans.
- **Author**: Eric M. Jones and Ken Glover (Apollo Lunar Surface Journal), from the NASA
  transcripts.
- **Version**: exact (the flight's transcript, corrected times; the journal warns they are good to
  2–3 s).
- **Link**: <https://apollojournals.org/alsj/a11/a11.landing.html>,
  <https://apollojournals.org/alsj/a11/a11.postland.html>,
  <https://apollojournals.org/alsj/a11/a11.evaprep.html>,
  <https://apollojournals.org/alsj/a11/a11.step.html>,
  <https://apollojournals.org/alsj/a11/a11.posteva.html>,
  <https://apollojournals.org/alsj/a11/a11.launch.html> (links checked 2026-12-23).
- **Rights**: NASA transcripts in the public domain; the commentary is the journal's, quoted
  briefly.
- **Usage**: the times, calls, stars and detents of the lunar surface stay (APS-124); cite as
  `[SRC-49 GET 104:21:16]`.
- **Epics**: APS-120.

#### SRC-50 · Apollo Flight Journal, Apollo 11 day 1: launch and Earth orbit

- **What**: the annotated air-to-ground transcript from lift-off to translunar injection: the
  boost's calls (the clock at 0:00:04, the roll programme, One Bravo, Mode One-Charlie, Go for
  staging, the tower at 0:03:17, the guidance converged, S-IVB to COI capability, Mode IV, the
  shutdown at 0:11:42 and Collins' "101.4 by 103.6"), the velocity at insertion (25,568 ft/s), the
  stations' acquisitions and losses of signal, the ΔAZ correction (+0.22 at 0:18:42), the P52 read
  down at 0:53:35 (stars 30 and 37, N93 +0.016 +0.033 +0.152 at 0:48:15), the state vector uplink
  at 1:43:57 and Go for TLI at 2:26:38. CAPCOM Bruce McCandless.
- **Author**: David Woods, Robin Wheeler and others (Apollo Flight Journal), from the NASA
  transcripts.
- **Version**: exact (the flight's transcript).
- **Link**: <https://apollojournals.org/afj/ap11fj/01launch.html>,
  <https://apollojournals.org/afj/ap11fj/02earth-orbit-tli.html> (links checked 2026-12-23).
- **Rights**: NASA transcripts in the public domain; the commentary is the journal's, quoted
  briefly.
- **Usage**: the times and calls of the launch and the Earth orbit, the P52's stars and torquing
  angles (APS-121); cite as `[SRC-50 GET 000:18:42]`.
- **Epics**: APS-120.

#### SRC-51 · Saturn V Launch Vehicle Flight Evaluation Report, AS-506 (Apollo 11)

- **What**: Marshall Space Flight Center's evaluation of the Saturn V's flight: the sequence of
  events (table 2-2: lift-off at 0.6 s, the roll programme 13.2–31.1 s, the S-IC inboard and
  outboard cutoffs at 135.2 and 161.6 s, the S-II's ignition, skirt separation and centre cutoff,
  the mixture ratio shift, the S-IVB's ignition and cutoff at 699.3 s), the trajectory
  (tables 4-1 to 4-5: Mach 1, max Q, the separation and insertion conditions, 103.2 n.mi.,
  25,567.9 ft/s, 0.012°, an inclination of 32.521°), the propulsion and the masses.
- **Author**: Saturn Flight Evaluation Working Group, NASA Marshall Space Flight Center,
  MPR-SAT-FE-69-9.
- **Version**: 20 September 1969.
- **Link**: <https://ibiblio.org/apollo/Documents/lvfea-AS506-Apollo11.pdf> (link checked
  2026-12-23).
- **Rights**: a NASA report, public domain.
- **Usage**: the Saturn V model's events, thrust and masses and the insertion target (APS-121);
  cite as `[SRC-51 table 4-5]`.
- **Epics**: APS-120.

#### SRC-31 · yaAGC emulator engine (Virtual AGC)

- **What**: `agc_engine.c`, the instruction-level engine of the yaAGC emulator, which runs the
  flight software: its handling of the cases the assembly language manual leaves open (a zero
  quotient, TS Z with overflow, DAS on L,Q, indexed RELINT/INHINT/EXTEND, channel 13, 33 and 77
  writes), the unprogrammed counter sequences, the scaler phases of the timers, and the hardware
  alarms (TC trap, rupt lock, night watchman) as modelled from the schematics, with GOJAM.
- **Author**: Ron Burkey, Mike Stewart and contributors, Virtual AGC project.
- **Link**:
  <https://github.com/virtualagc/virtualagc/blob/c9c4c3dbd6108305ef6dd1a2f4d4a1783eb96593/yaAGC/agc_engine.c>
  (pinned commit).
- **Rights**: GPL. Read as a behavioural reference only; no code is copied.
- **Usage**: what the emulator's CPU does where SRC-04's manual is silent; cite as `[SRC-31]`.
- **Epics**: APS-80.

### Mission record

#### SRC-06 · Apollo Lunar Surface Journal — Apollo 11, "The First Lunar Landing"

- **What**: corrected air-to-ground transcript of the powered descent and landing, with mission
  times, commentary and crew debriefing excerpts (e.g. alarm 1202 at GET 102:38:22, LPD use,
  propellant slosh, low-level light).
- **Author**: Eric M. Jones (editor) and contributors; NASA transcripts.
- **Links**: <https://apollojournals.org/alsj/a11/a11.landing.html>; Apollo 11 journal index
  <https://apollojournals.org/alsj/a11/a11.html>; journal home
  <https://apollojournals.org/alsj/main.html>.
- **Rights**: site terms — "Copyright © 1995-2025 by Eric M. Jones. All rights reserved." for the
  journal; the underlying NASA transcripts are U.S. government work.
- **Usage**: the descent timeline (events and times), call-outs, crew technique, what the crew saw
  (the LM's shadow from about 260 ft, the ground seen through the blowing dust); the CAPCOM
  call-outs' words and delays (alarms 102:38:26 and 102:42:19, Go 102:38:53 and 102:42:25; Go for
  landing 102:42:08; burn-time calls; the DES QTY light at 102:44:31 and the 94 s countdown to
  Bingo, "60 seconds" 102:45:02, "30 seconds" 102:45:31; "We copy you down" 102:45:57).
- **Epics**: APS-30, APS-50, APS-60, APS-70.

#### SRC-07 · Apollo Flight Journal — Apollo 11

- **What**: corrected transcript and commentary of the whole flight, including the undocking, DOI
  and the lead-up to powered descent.
- **Author**: W. David Woods and contributors.
- **Link**: <https://apollojournals.org/afj/ap11fj/index.html>
- **Rights**: site terms — "protected by copyright… No portion of the Journal may be reproduced…
  without express permission from the authors". Link only; quote sparingly.
- **Usage**: events before PDI (initial conditions of the scenario), later mission phases.
- **Epics**: APS-70, APS-100.

#### SRC-08 · Apollo 11 Mission Report (MSC-00171)

- **What**: NASA Manned Spacecraft Center post-flight report (November 1969): trajectory, LM
  systems performance, descent propulsion, landing radar, guidance, anomalies, alarms (table 5-I).
- **Author**: NASA MSC.
- **Links**: NTRS <https://ntrs.nasa.gov/citations/19700008096>; ALSJ copy
  <https://apollojournals.org/alsj/a11/a11mr_NoMissingPages_19700008096.pdf>; 1971 reformatted
  edition <https://apollojournals.org/alsj/a11/a11MIssionReport_1971015566.pdf>.
- **Rights**: public use permitted (U.S. government work), per NTRS.
- **Usage**: actual flight values to calibrate against (times, propellant, landing point, alarm
  times), validation of the descent scenario; the blowing dust from 100 ft (§4.10), a sheet moving
  radially outward (§11.2.1); the ascent (APS-102): lift-off 124:22:00.8, the 435 s burn, the
  ascent engine's thrust and specific impulse (table 9.9-I), the ascent propellant (§9.13.2), the
  masses at lift-off and insertion (table A mass properties), the vertical rise and pitch-over
  (§5.6) and the insertion targets and values (table 5-V); the rendezvous (APS-103): the orbits after insertion and at 126 h (§5.6,
  §6), the coelliptic sequence and its solutions (§5.7, tables 5-VI and 5-VII).
- **Epics**: APS-30, APS-40, APS-50, APS-60, APS-70, APS-100.

#### SRC-09 · Apollo 11 Final Flight Plan

- **What**: the crew's flight plan, 1 July 1969.
- **Author**: NASA MSC, Flight Planning Branch.
- **Links**: <https://apollojournals.org/alsj/a11/a11flsp.pdf>; context and the scan of missing
  pages 3-3 to 3-8 at <https://apollojournals.org/alsj/a11/plans11.html>.
- **Rights**: NASA document (U.S. government work); hosted by the ALSJ, no item statement.
- **Usage**: planned timeline and checklists around DOI, PDI and landing.
- **Epics**: APS-70, APS-100.

#### SRC-32 · Apollo 12 Mission Report (MSC-01855)

- **What**: NASA Manned Spacecraft Center post-flight report (March 1970). It includes:
  - the trajectory parameters at PDI and landing (table 5-III);
  - the descent's event times (table 4-I);
  - the mass properties (table A-I) and the propellant loads (section 8.13);
  - the landing-site update and the pinpoint landing (sections 4.2–4.3).
- **Author**: NASA MSC.
- **Links**: PDS copy
  <https://pds-geosciences.wustl.edu/lunar/urn-nasa-pds-apollodoc/document_a12/mission/a12_mission_report.pdf>;
  NTRS record 19760072997.
- **Rights**: public use permitted (U.S. government work).
- **Usage**: the Apollo 12 descent (APS-106). It covers:
  - PDI at 110:20:38, 8.0 n.mi., 5,566 ft/s and −0.02°, at 6.76° S 7.82° W (table 5-III; the
    latitude's second digit is hard to read in the scan);
  - the 4,200 ft downrange correction, inserted about 1.5 min after PDI (§4.2.1; table 4-I:
    Noun 69 entered at 110:22:27);
  - the DOI cutoff mass, 33,719.3 lb, and DOI from 33,971.8 lb (table A-I);
  - the propellant loads: descent 18,429 lb, 1,175 lb left at cutoff; ascent 5,236 lb; RCS
    634 lb (§8.13);
  - the event times: P64 at 110:29:11, P66 at 110:30:50 at 368 ft and −8.8 ft/s, the low-level
    light at 110:31:59.6, contact at 110:32:36; and the landing 535 ft from Surveyor III.
- **Epics**: APS-100.

#### SRC-33 · Apollo Lunar Surface Journal — Apollo 12, "The Pinpoint Landing"

- **What**: corrected air-to-ground transcript of Apollo 12's descent, with commentary.
- **Author**: Eric M. Jones (editor) and contributors; NASA transcripts.
- **Link**: <https://apollojournals.org/alsj/a12/a12.landing.html>.
- **Rights**: as SRC-06.
- **Usage**:
  - CAPCOM's words and times (Carr): "Noun 69 plus 04200" at 110:21:57, the burn-time calls
    at 110:22:34, 110:23:53, 110:24:39, 110:26:41 and 110:28:38, "Copy P64" at 110:29:17,
    "Go for landing" at 110:29:45, "Low level" at 110:32:09, "30 seconds" at 110:32:28,
    "Copy Contact" at 110:32:36 and "stay for T1" at 110:34:44;
  - the crew's altitude call-outs, for the debrief profile.
- **Epics**: APS-100.

#### SRC-34 · LROC coordinates of lunar anthropogenic features

- **What**: positions of the Apollo hardware on the Moon measured on Lunar Reconnaissance Orbiter
  Camera images (28 July 2016, Mean Earth/polar axis frame).
- **Author**: LROC team, Arizona State University.
- **Link**: <https://www.lroc.asu.edu/data/support/downloads/2016_LROC_Coordinates_of_Human_Features.pdf>.
- **Rights**: public NASA mission data.
- **Usage**: the Apollo 12 target, Surveyor 3, at 3.0162° S, 336.5820° E; Apollo 12's LM at
  3.0128° S, 336.5781° E; Apollo 14's LM at 3.64589° S, 342.52806° E (APS-113).
- **Epics**: APS-100.

#### SRC-35 · Apollo 14 Mission Report (MSC-04112)

- **What**: NASA Manned Spacecraft Center post-flight report (April 1971). It includes:
  - the trajectory parameters at PDI and touchdown (table 6-III);
  - the descent's event times (table 8-V) and the landing point (section 6.2.2);
  - the mass properties (table A-II) and the propellant loads (section 8.11);
  - the abort-switch problem and its four-part workaround (sections 8.6 and 14.2.2).
- **Author**: NASA MSC.
- **Link**: ALSJ copy (archived)
  <https://web.archive.org/web/20030419141903id_/http://www.hq.nasa.gov:80/alsj/a14/A14_MissionReport.pdf>.
- **Rights**: public use permitted (U.S. government work).
- **Usage**: the Apollo 14 descent (APS-113):
  - PDI at 108:02:26.5 GET, 7.8 n.mi., 5,565.6 ft/s, +0.08°, 7.38° S 1.57° W; touchdown at
    108:15:09.3, 55 ft north and 165 ft east of the target;
  - LM at PDI ignition 34,067.8 lb, descent propellant 18,417.2 lb loaded (DOI made by the CSM)
    and 794.0 lb left at cutoff, ascent propellant 5,225.2 lb, RCS 634 lb;
  - the +2,800 ft landing site update at 108:04:49.8;
  - the workaround: the mode register loaded with the abort stage program number, then the
    throttle-up flag, LETABORT reset and the program number put back.
- **Epics**: APS-100.

#### SRC-36 · Apollo Lunar Surface Journal — Apollo 14, "Landing at Fra Mauro"

- **What**: corrected air-to-ground transcript of Apollo 14's descent, with commentary on the abort
  switch.
- **Author**: Eric M. Jones (editor) and contributors; NASA transcripts.
- **Link**: <https://apollojournals.org/alsj/a14/a14.landing.html>.
- **Rights**: as SRC-06.
- **Usage**:
  - the workaround keys as read up by CAPCOM Fred Haise (107:33:49–107:37:45) and keyed by
    Mitchell from 107:58:11: V21N01E 1010E 107E, V25N07E 101E 200E 1E, V25N07E 105E 400E 0E,
    V21N01E 1010E 77E; re-enable V25N07E 105E 400E 1E;
  - CAPCOM's calls: "Go for Fra Mauro" 107:58:51, Go at 1, 3, 4, 5 and 8, "6 plus 40 is throttle
    down", "go for landing" 108:11:37, "Low level" 108:14:25, "60 seconds" 108:14:52;
  - the crew's altitude, altitude rate and fuel call-outs, for the debrief profile.
- **Epics**: APS-100.

#### SRC-37 · Luminary178 (Virtual AGC reconstruction)

- **What**: assembly source of Luminary 1D, revision 178, the LM program flown on Apollo 14, as
  reconstructed by the Virtual AGC project.
- **Link**: <https://github.com/virtualagc/virtualagc/tree/master/Luminary178>.
- **Rights**: public domain.
- **Usage**: the flown workaround's addresses (MODREG at 1010, FLAGWRD5 ZOOMFLAG bit 200,
  FLAGWRD9 LETABORT bit 400), to explain how the keys differ for Luminary099 (APS-113). A
  reconstruction: used only to read the flown keys, never as Luminary099's behaviour.
- **Epics**: APS-100.

#### SRC-38 · Apollo Lunar Surface Journal — Apollo 11, "Return to Orbit"

- **What**: the annotated transcript of Apollo 11's lunar lift-off and ascent to orbit, with the
  ascent PAD, the crew's lift-off sequence and their call-outs.
- **Author**: Eric M. Jones and Ken Glover (eds.).
- **Link**: <https://apollojournals.org/alsj/a11/a11.launch.html>.
- **Rights**: free to read; quotes of NASA transcripts (U.S. government work).
- **Usage**: the ascent PAD (TIG 124:22:00, Noun 76 55349, 00322, plus 0017; 122:51:36), the
  lift-off sequence ("Abort Stage, Engine Arm, Ascent, Proceed", 124:21:54), Aldrin's altitude
  and velocity call-outs for the ascent debrief, Ron Evans' CAPCOM calls (APS-102).
- **Epics**: APS-100.

#### SRC-39 · Apollo Flight Journal — Apollo 11, Day 6: "Rendezvous and Docking"

- **What**: the annotated transcript of Apollo 11's rendezvous, from the insertion to the docking,
  with the crews' call-outs, their burn reports and the CAPCOM's calls.
- **Author**: David Woods, Ken MacTaggart and Frank O'Brien (eds.).
- **Link**: <https://apollojournals.org/afj/ap11fj/19day6-rendezvs-dock.html>.
- **Rights**: free to read; quotes of NASA transcripts (U.S. government work).
- **Usage**: the CSI PAD (TIG 125:19:34.70, TPI 126:57:00, read up at 122:54:52 on the ALSJ, SRC-38),
  the radar lock-on (124:54:02), the burn reports (CSI 51.5 ft/s; CDH Noun 81 −8.1, −1.8, −18.2;
  the midcourses), the braking call-outs of range and range rate (127:36:14 to 127:46:13), the
  station-keeping (127:52:05), Evans' and Collins' calls (APS-103).
- **Epics**: APS-100.

### Lunar Module hardware

#### SRC-10 · Apollo Operations Handbook, Lunar Module, Volume I: Subsystems Data (September 1969)

- **What**: Grumman LMA790-3-LM, subsystem descriptions and data: descent propulsion (DPS), reaction
  control (RCS), landing radar, guidance and control, displays and controls.
- **Version**: nearest — described by the Internet Archive as "LM 6 and subsequent"; Apollo 11 flew
  LM-5.
- **Link**: <https://archive.org/details/apollo-operations-handbook-lunar-module-vol-1-sep-69>
- **Rights**: unknown (Grumman document produced for NASA; no statement on the item).
- **Usage**: DPS throttle range and response, RCS thruster layout and thrust, landing radar
  operating envelope, panel layout and instrument scales: the FDAI's sources (p. 3-20), the RATE
  SCALE switch (p. 3-23, 25°/s or 5°/s) and the rate gyros' range (§2.2.4.6.4); the MODE SEL
  switch as the source of the ALT and ALT RATE indicators and the X-pointer, the X-POINTER SCALE
  switch (HI MULT 200 ft/s with the X10 placard, LO MULT 20 ft/s) and the radar's Vya/Vza (§2.1); the PQGS
  FUEL and OXIDIZER QUANTITY indicators (from 95%), the PRPLNT QTY MON switch and the DES QTY
  warning light (5.6%, no master alarm) (§2.3.3.2.1), the CMD and ENG THRUST scales, the RCS A and
  B QUANTITY indicator (§2.4.3.3).
- **Epics**: APS-10, APS-20, APS-40, APS-50, APS-60.

#### SRC-11 · Apollo Operations Handbook, Lunar Module, LM 10 and Subsequent, Volume I (April 1971)

- **What**: later full revision of SRC-10 (39 MB), plus ALSJ extracts of section 2.1 (guidance,
  navigation and control) and 4.4 (G&C reference data, including LGC/DSKY restrictions).
- **Version**: later (J-mission LM); use only where SRC-10 or SRC-12 is silent, and say so.
- **Links**: <https://apollojournals.org/alsj/LM10HandbookVol1.pdf>;
  <https://apollojournals.org/alsj/LMA790-3-LM-2.1.pdf>;
  <https://apollojournals.org/alsj/LMA790-3-LM-4.4.pdf>; listed on
  <https://apollojournals.org/alsj/alsj-LMdocs.html>.
- **Rights**: unknown (Grumman document; hosted by the ALSJ).
- **Usage**: clearer scans and tables for the same subsystems; DSKY operating restrictions.
- **Epics**: APS-20, APS-40, APS-60.

#### SRC-12 · Lunar Module Systems Handbook: LM-5 to LM-9 (17 January 1969)

- **What**: NASA document FC027, subsystem schematics for LM-5 to LM-9.
- **Version**: exact match (covers LM-5).
- **Link**: <https://apollojournals.org/alsj/LMSysHandbk.pdf>
- **Rights**: unknown (hosted scan, no statement).
- **Usage**: LM-5-specific configuration when it differs from SRC-10/SRC-11.
- **Epics**: APS-40, APS-60.

#### SRC-13 · Apollo Experience Report — Descent Propulsion System (TN D-7143)

- **Author**: NASA MSC.
- **Link**: NTRS <https://ntrs.nasa.gov/citations/19730011150>
- **Rights**: public use permitted (U.S. government work), per NTRS.
- **Usage**: DPS design and flight performance: throttling range, the high-thrust "fixed throttle"
  region, pressurisation, flight anomalies.
- **Epics**: APS-40, APS-70.

#### SRC-14 · Apollo Experience Report — Lunar Module Reaction Control System (TN D-6740)

- **Author**: NASA MSC.
- **Link**: NTRS <https://ntrs.nasa.gov/citations/19720014237>
- **Rights**: public use permitted (U.S. government work), per NTRS.
- **Usage**: RCS configuration, thrust, propellant use during descent.
- **Epics**: APS-40.

#### SRC-15 · Apollo Experience Report — LM Landing Radar and Rendezvous Radar (TN D-6849)

- **Author**: NASA MSC.
- **Link**: NTRS <https://ntrs.nasa.gov/citations/19720016521>
- **Rights**: public use permitted (U.S. government work), per NTRS.
- **Usage**: landing radar acquisition altitude, velocity and range beams, data quality, flight
  results.
- **Epics**: APS-30, APS-40, APS-60.

#### SRC-16 · Apollo Experience Report — Lunar Module Display and Control Subsystem (TN D-6722)

- **Author**: Andrew J. Farkas, NASA MSC, March 1972.
- **Link**: <https://apollojournals.org/alsj/tnD6722LMDisplayControl.pdf>
- **Rights**: NASA Technical Note (U.S. government work); NTRS record not checked.
- **Usage**: instruments and indicators of the LM cockpit, their design and behaviour; the tape
  meter's range (p. 14: 10-foot tapes, 400 nmi, ±700 ft/s).
- **Epics**: APS-10, APS-60.

#### SRC-17 · CSM/LM Spacecraft Operational Data Book, Volume 3: Mass Properties (Rev 2, 20 August 1969)

- **What**: NASA SNA-8-D-027(III), mass, centre of gravity and inertia data.
- **Version**: revision issued after Apollo 11; LM-5 applicability to be checked when used.
- **Link**: <https://apollojournals.org/alsj/SNA-8-D-027III-Rev2-CsmLmSpacecraftOperationalDataBook-Volume3-MassProperties.pdf>
- **Rights**: unknown (hosted scan, no statement).
- **Usage**: LM mass and inertia at powered descent initiation and along the descent.
- **Epics**: APS-40.

#### SRC-25 · Lunar Module News Reference — Guidance, Navigation and Control quick reference data

- **What**: Grumman press reference for the LM, section "GN&C Quick Reference Data" (equipment
  data of the primary and secondary guidance sections, including the descent engine gimbal drive
  actuators).
- **Version**: Apollo-era (1969 press kit); not tied to one LM; use where SRC-10 to SRC-13 are
  silent, and say so.
- **Link**: MIT Digital Apollo copy <https://web.mit.edu/digitalapollo/Documents/Chapter5/gncquickref.pdf>
- **Rights**: unknown (Grumman document; hosted for teaching by MIT, no statement).
- **Usage**: gimbal drive actuator rate (0.2°/s ±10%) and range (±6° ±5%), p. GN-3.
- **Epics**: APS-40.

#### SRC-26 · LM-5 Mission G prelaunch erasable load (Luminary 99)

- **What**: table LM5/4.5.1-1 "G PRELAUNCH ERASABLE LOAD (LUMINARY 99)" (NASA data source) from
  SNA-8-D-027(II) Rev 1: every pad-loaded erasable of LM-5's computer, with address, value, scale
  factor and octal.
- **Version**: Apollo 11 (Mission G, LM-5, Luminary 99): exactly the flown values.
- **Link**: Virtual AGC copy <https://ibiblio.org/apollo/Documents/Luminary99PadLoads.pdf>
- **Rights**: U.S. government work; scan hosted by the Virtual AGC project.
- **Usage**: landing site RLS (addresses 2022–2027), landing radar antenna rotations LRALPHA,
  LRBETA1, LRALPHA2, LRBETA2 (2522–2525), radar weighting constants LRVMAX, LRVF, LRWVZ–LRWVFF
  (2526–2536), LRHMAX, LRWH, ZOOMTIME (3420–3422), the ephemeris epoch TEPHEM (1706–1710, launch
  on 16 July 1969 at 13:32 GMT), and later any pad-loaded guidance target.
- **Epics**: APS-30, APS-40, APS-50, APS-70.

#### SRC-27 · Apollo 11 Mission Report, Supplement 5: Lunar Module Reaction Control System Performance

- **What**: NASA MSC, analysis of the LM-5 RCS in flight: configuration, thrust, plume impingement,
  propellant loads and consumption (tables VIII to X).
- **Version**: Apollo 11 (LM-5): exactly the flown vehicle.
- **Link**: NTRS <https://ntrs.nasa.gov/citations/19720018196>
- **Rights**: public use permitted (U.S. government work), per NTRS.
- **Usage**: jet thrust (100 lbf nominal, 103 lbf flown), 10.4 lbf plume impingement loss on the
  down-firing jets before staging, loads of 108 lb fuel and 209 lb oxidizer per system, mixture
  ratio 1.94 (table IX).
- **Epics**: APS-40.

#### SRC-29 · LM Structures Study Guide (Grumman, "for training purposes only")

- **What**: Grumman training guide to the LM structure: cabin layout, control and display panels,
  windows, with figure 25 "Visibility diagram from commander's eye" (T30915-39, January 1967): the
  forward window's outline in visual heading and elevation from the commander's design eye.
- **Author**: Grumman Aircraft Engineering Corporation, training department, c. 1967.
- **Link**: <https://www.ibiblio.org/apollo/Documents/lm_structures_study_guide.pdf> (Virtual AGC
  document library).
- **Rights**: unknown (contractor training material for NASA, hosted by the Virtual AGC project).
- **Usage**: the commander's window outline (figure 25: +10° to −65° elevation, 13° right to 82°
  left), two triangular windows of about 2 sq ft each; the LM's overall dimensions for its shadow
  (figure 1: 22 ft 11 in tall, 14 ft 1 in wide with the tankage).
- **Epics**: APS-50.

### Guidance, trajectory and landing point designator

#### SRC-28 · Apollo Experience Report — Lunar Module Landing Gear Subsystem (TN D-6850)

- **What**: development and Apollo 11 flight results of the LM landing gear: footpad layout,
  surface-sensing probes, design touchdown envelope, lunar-surface specification, toppling
  stability.
- **Author**: William F. Rogers, NASA MSC, June 1972.
- **Link**: <https://apollojournals.org/alsj/tnD6850LMLandingGearSubsytem.pdf>
- **Rights**: NASA Technical Note (U.S. government work); NTRS record not checked.
- **Usage**: footpad tread radius (167.57 in), 5.6 ft probes on all legs but the forward one, the
  final 10-7-4 touchdown-velocity envelope, 12° effective slope and 24 in surface relief, 3σ
  touchdown attitudes and rates (figure 12), 19 in skirt clearance, 1.35 ultimate safety factor,
  37 in footpads (for the shadow).
- **Epics**: APS-40, APS-50, APS-70.

#### SRC-18 · Apollo Lunar-Descent Guidance (R-695)

- **What**: Allan R. Klumpp, MIT Charles Stark Draper Laboratory report R-695, June 1971: braking,
  approach and landing phase guidance, targets, and the landing point designator (LPD) — reticles on
  the inner and outer window panes and redesignation in P64.
- **Link**: <https://apollojournals.org/alsj/ApolloDescentGuidnce.pdf>
- **Rights**: unknown (contractor report for NASA; hosted by the ALSJ). The 1974 journal version
  (NTRS 19740044219) is a copyrighted article and is not used.
- **Usage**: guidance equations and phase logic of the simplified computer, LPD geometry and
  redesignation.
- **Epics**: APS-30, APS-50, APS-70.

#### SRC-19 · Klumpp & Pippenger memo on LPD techniques (27 August 1969)

- **What**: MIT IL memo on landing point designator techniques after Apollo 11, noting the limited
  redesignation capability of the Apollo 11 trajectory and how the crew combined LPD and P66.
- **Link**: <https://www.ibiblio.org/apollo/Documents/Memo-Klumpp690827_text.pdf>
- **Rights**: unknown (contractor memo; hosted by Virtual AGC).
- **Usage**: how the LPD was actually used on Apollo 11; limits of redesignation.
- **Epics**: APS-50, APS-70.

#### SRC-20 · A Manually Retargeted Automatic Descent and Landing System for LEM (R-539)

- **What**: Allan R. Klumpp, MIT IL report R-539, 1966, the concept behind the LPD.
- **Link**: <https://ibiblio.org/apollo/hrst/archive/R-539.pdf>
- **Rights**: unknown (contractor report; hosted by Virtual AGC).
- **Usage**: rationale and geometry of the LPD (background to SRC-18).
- **Epics**: APS-50.

#### SRC-21 · Apollo Lunar Descent and Ascent Trajectories (NASA TM X-58040)

- **What**: Floyd V. Bennett, January 1970: planning and post-flight analysis of the Apollo 11
  descent.
- **Link**: NTRS <https://ntrs.nasa.gov/citations/19700024568>
- **Rights**: public use permitted (U.S. government work), per NTRS.
- **Usage**: nominal descent profile (altitude, velocity, attitude versus time), phase boundaries,
  comparison with the flight.
- **Epics**: APS-30, APS-40, APS-70.

#### SRC-22 · Apollo Experience Report — Mission Planning for LM Descent and Ascent (TN D-6846)

- **What**: Floyd V. Bennett, June 1972, expanded version of SRC-21 covering Apollo 11 and 12.
- **Links**: <https://apollojournals.org/alsj/nasa-tnd-6846pt.1.pdf> (pages 1–18); listed with the
  other parts on <https://apollojournals.org/alsj/alsj-descent.html>.
- **Rights**: NASA Technical Note (U.S. government work); NTRS record not checked.
- **Usage**: same as SRC-21 with more detail and Apollo 12 comparison.
- **Epics**: APS-30, APS-70.

#### SRC-23 · Guidance System Operations Plan, Luminary 1E (R-567), Sections 4 and 5

- **What**: MIT/Draper GSOP for the LM program: Section 4 *Operational Modes* (programs, crew
  procedures, DSKY interaction), Section 5 *Guidance Equations*.
- **Version**: nearest — Luminary 1E/1C (later missions); no Luminary 1A GSOP found online (see
  [Gaps](#gaps)).
- **Links**: <https://www.ibiblio.org/apollo/Documents/j2-80-R-567-SEC4-REV10_text.pdf>;
  <https://www.ibiblio.org/apollo/Documents/R-567-Rev10-Section5.pdf>
- **Rights**: unknown (contractor document; hosted by Virtual AGC).
- **Usage**: intended program behaviour and crew procedures; SRC-01 prevails where they differ.
- **Epics**: APS-20, APS-30, APS-70.

### Terrain

#### SRC-24 · LROC NAC digital terrain model of the Apollo 11 landing site

- **What**: Lunar Reconnaissance Orbiter Camera narrow-angle stereo terrain model and imagery of the
  Apollo 11 site.
- **Author**: NASA / Goddard Space Flight Center / Arizona State University.
- **Links**: <https://wms.lroc.asu.edu/lroc/view_rdr/NAC_DTM_APOLLO11>; <https://www.lroc.asu.edu/>
- **Rights**: site terms (credit NASA/GSFC/Arizona State University); not reviewed in detail —
  check before redistributing any derived data.
- **Usage**: terrain heights and craters (West crater, the boulder field) for the out-the-window
  view.
- **Epics**: APS-50, APS-70.

## Epic matrix

| Epic | Sources | Notes |
| --- | --- | --- |
| APS-10 TUI shell & design system | SRC-10, SRC-16 | Visual references only (panel layout, instrument styling); the shell itself is not historical. |
| APS-20 DSKY | SRC-05, SRC-01, SRC-04, SRC-10, SRC-11, SRC-23 | Verbs/nouns/programs from SRC-05 first. |
| APS-30 Simplified Lunar Guidance Computer | SRC-01, SRC-05, SRC-18, SRC-21, SRC-22, SRC-23, SRC-26, SRC-06, SRC-08, SRC-15 | Simplifications must cite what SRC-01 really does. |
| APS-40 LM flight dynamics | SRC-10, SRC-11, SRC-12, SRC-13, SRC-14, SRC-15, SRC-17, SRC-25, SRC-26, SRC-27, SRC-28, SRC-08, SRC-21 | Mass properties of LM-5 to be confirmed (gap). |
| APS-50 Out-the-window view | SRC-18, SRC-19, SRC-20, SRC-24, SRC-29, SRC-06, SRC-08, SRC-10, SRC-01, SRC-26, SRC-28 | LPD reticle geometry from SRC-18. |
| APS-60 Flight instruments | SRC-16, SRC-10, SRC-11, SRC-12, SRC-01 (`LANDING_ANALOG_DISPLAYS.agc`), SRC-15, SRC-06, SRC-08 | |
| APS-70 Powered descent scenario | SRC-06, SRC-07, SRC-08, SRC-09, SRC-21, SRC-22, SRC-18, SRC-19, SRC-24, SRC-13, SRC-01, SRC-23 | Initial conditions at PDI from SRC-08 tables 5-III, 7-II, 5-IV, 7-V; masses from tables B-1, 9-XIII to 9-XV (APS-72). |
| APS-80 AGC emulation (Luminary099) | SRC-30, SRC-31, SRC-01, SRC-03, SRC-04, SRC-05, SRC-26, SRC-08 | The rope is the octal listing SRC-30 (ADR 0002); labels and behaviour from SRC-01. |
| APS-90 Packaging & distribution | — | No historical content. |
| APS-100 Further mission phases | SRC-32, SRC-33, SRC-34, SRC-35, SRC-36, SRC-37, SRC-38, SRC-39, SRC-40, SRC-41, SRC-42, SRC-43, SRC-44, SRC-45, SRC-46, SRC-08, SRC-01, SRC-02, SRC-07, SRC-09 | Apollo 12 descent (APS-106): PDI state from SRC-32 table 5-III; masses from table A-I and §8.13; target from SRC-34; CAPCOM from SRC-33. Apollo 11 ascent (APS-102): engine, masses and insertion from SRC-08; PAD, lift-off sequence, call-outs and CAPCOM from SRC-38; P12 from SRC-01 (`P12.agc`, `ASCENT_GUIDANCE.agc`). Apollo 11 rendezvous (APS-103): orbits and burns from SRC-08; PAD, call-outs and calls from SRC-39; P20, P32–P35, P41 and the rendezvous radar interface from SRC-01 (`P20-P25.agc`, `P32-P35_P72-P75.agc`, `P34-35_P74-75.agc`, `P40-P47.agc`, `LEM_GEOMETRY.agc`). Apollo 14 descent (APS-113): PDI state, masses and workaround from SRC-35; keys and CAPCOM from SRC-36 and SRC-37; Luminary099's abort check from SRC-01 (`P70-P71.agc`, routine 10,11; P63IGN and TIG-0 in `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`). Command module (APS-114): the rope SRC-40 and its source map; the CSM wiring from SRC-02 (ADR 0003). Translunar cruise (APS-104): trajectory, burns and masses from SRC-08 tables 7-II, 7-III and B-1; PADs, calls and crew actions from SRC-41; P30, P40 (the SPS mechanical bias PBIAS and YBIAS, impulsive burns unsteered), the CSM channels and the ephemeris padload from SRC-02. CM navigation (APS-112): the P52s, stars and torquing angles from SRC-41; P51-P53, R52–R55, the optics geometry (SXTNB, NB1NB2), OPTDRIVE, MARKRUPT and the gyro torquing from SRC-02; the background stars from SRC-42. Entry (APS-105): the entry interface, the landing, the masses and inertias from SRC-08 (table 7-VII, §7.5, §8.6.7); the Entry PAD, times and calls from SRC-43; the landing system from SRC-44; the trim aerodynamics from SRC-45 and the reference area from SRC-46; P61–P67, the entry guidance, the entry DAP and the pad loads from SRC-02 (`P61-P67.agc`, `REENTRY_CONTROL.agc`, `CM_ENTRY_DIGITAL_AUTOPILOT.agc`, `ENTRY_LEXICON.agc`). Later phases need their own sources (see Gaps). |
| APS-120 Remaining Apollo 11 phases | SRC-47, SRC-48, SRC-49, SRC-50, SRC-51, SRC-08, SRC-01, SRC-02 | Lunar orbit insertion (APS-122): the LOI ignition state, the burns and the orbits from SRC-08 (1971 edition, tables 7-II and 7-V) and the masses from table B-1; the PADs, times and calls from SRC-47; P30, P40 (the external ΔV's VGTIG turn, S40.1 in `P40-P47.agc`), the lunar state vector (CMOONFLG, MOONFLAG and its scaling) from SRC-02. Undocking and DOI (APS-123): the undocking time, DOI's burn (table 7-V) and the descent orbit from SRC-08; the PADs, times and calls from SRC-48; Luminary099's P30 and P40 from SRC-02, their displays checked on the emulator. Lunar surface (APS-124): the times, calls, stars and detents from SRC-49; the P57 results (star angle differences, torquing angles, the gyro drift; table 9.6-I) from SRC-08; P57, R59 and the AOT marks from SRC-01 (`P51-P53.agc`, `AOTMARK.agc`), their displays checked on the emulator. Launch and Earth orbit (APS-121): the Saturn V's events, thrust, masses and insertion from SRC-51; the boost's and the orbit's calls, the ΔAZ, the P52's stars and torquing angles from SRC-50; P11, R30 (V82) and the prelaunch programs P01 and P02 from SRC-02 (`P11.agc`, `R30.agc`, `IMU_CALIBRATION_AND_ALIGNMENT.agc`), checked on the emulator. |

## Gaps

| Need | Impact | Epics | Workaround |
| --- | --- | --- | --- |
| GSOP for Luminary 1A (R-567 Sections 4/5 at the Apollo 11 revision) | Intended crew procedures and equations exactly as flown | APS-20, APS-30, APS-70 | SRC-23 (Luminary 1E/1C) cross-checked against the Luminary099 code (SRC-01) |
| LM Operations Handbook at the LM-5 revision (Vol I and Vol II procedures) | Exact LM-5 limits and crew procedures | APS-40, APS-60, APS-70 | SRC-10 (LM 6+), SRC-12 (LM-5 to LM-9 schematics), SRC-11 (later) |
| LM-5 mass at powered descent initiation | Correct dynamics and fuel margins | APS-40, APS-70 | Partly closed (APS-72): SRC-08 table B-1 gives the LM unmanned and full at transposition and docking (33,294.5 lb) and tables 9-XIII to 9-XV the loads; the descent propellant burned by DOI comes from the rocket equation with table 7-V's 76.4 ft/s; the crew's mass and the RCS propellant used before PDI are not reported (not added, tanks full) |
| Attitude at PDI; state vector in selenographic axes | An exact start of the descent | APS-70 | Partly closed (APS-72): SRC-08 tables 5-III (best estimate: 1.037°N, 39.371°E, 49,376 ft) and 7-II (102:33:05, 5,564.9 ft/s, 0.03°) give the PDI point, placed in the orbit plane at its arc to the table 5-IV target in the non-rotating site frame; the attitude is the computer's own (P63 orients the LM before ignition) |
| Descent telemetry time histories (altitude, velocity, throttle, attitude) | Calibration and golden tests of the descent | APS-30, APS-40, APS-70 | Partly closed (APS-73): the debrief's Apollo 11 profile takes the altitudes, descent rates and propellant call-outs of SRC-06 (from 102:38:32 to contact) and the PDI point of SRC-08; still open: SRC-08 and SRC-21 plots, `a11/A11TrajectoryAnalysis.pdf` on the ALSJ, not yet reviewed |
| Descent engine nozzle exit below the gimbal pivot | Footpad and probe heights, hence the LUNAR CONTACT altitude | APS-40 | 1.5 m placeholder plus the 19 in skirt clearance of SRC-28 |
| Blowing-dust density, reach and streak motion; LM stage proportions | Exact obscuration and shadow outline near the ground | APS-50 | Onset (100 ft) and behaviour from SRC-08/SRC-06; opacity, reach, streaks and the stage split are placeholders |
| Tape meter markings and scale changes (drawing of the instrument) | Graduations like the real tapes | APS-60 | A ladder of steps (10 ft to 10,000 ft, then 1 to 50 nmi; 1 to 100 ft/s) as placeholders |
| AGS altitude and altitude rate | MODE SEL at AGS | APS-60 | Not simulated: the tapes and the X-pointer show OFF |
| Caution and warning lights other than DES QTY, master alarm | A full caution and warning panel | APS-60 | Only DES QTY and the DSKY lights; the others wait for the systems they watch |
| Flight controllers' decisions and the crew's transmissions | Call-outs that answer what the crew says | APS-60 | Fixed delays from the transcript; only 1201/1202 get a Go; the "Tranquility" reply follows the shutdown call-out |
| X-pointer face markings (drawing of the instrument) | A face like the real one | APS-60 | Plain square face, ticks every tenth of full scale, forward pointer across, lateral standing |
| FDAI ball markings and needle layout (drawing of the instrument) | A ball that looks like the real one | APS-60 | Two tones and a 30° grid as placeholders; needles roll top, pitch right, yaw bottom after photographs |
| Moon's physical libration (pad-loaded 504LM) | Sky directions to a few hundredths of a degree | APS-50 | Left out; the Sun, Earth and stars come from SRC-01 LSPOS and MOONMX |
| LPD reticle etching (graduation spacing, labels, the second reticle) | Exact LPD overlay | APS-50 | SRC-18 (two reticles 2.5 cm apart, 65° lower edge); window outline from SRC-29; 5° graduations a placeholder |
| LM-5 ascent stage mass properties (dry mass, RCS at lift-off, inertia) and the descent stage left on the surface | Exact ascent dynamics | APS-100 | Partly closed (APS-102): SRC-08 gives the lift-off (10,776.6 lb) and landed (16,153.2 lb) masses and the ascent propellant (5,238 lb); the RCS at lift-off (315 lb, the amount left at jettison) and the descent structure (the landed mass less the lift-off mass and the 770 lb of descent propellant) are placeholders; the inertia comes from Luminary099's ascent fits (SRC-01) |
| Colossus 2A GSOP (R-577 Sections 4/5) | The CM programs' intended procedures and equations | APS-100 | The Comanche055 code (SRC-02) |
| CSM-107 prelaunch erasable load | Comanche055's pad loads (EMDOT, LAD, LOD, the TVC and DAP data) | APS-100 | The values the code needs, from SRC-08 and the code's defaults, each named a placeholder (ADR 0003) |
| CSM Operations Handbook and Data Book (SPS, SM and CM RCS geometry, inertia, entry aerodynamics, parachutes) | CSM and CM dynamics | APS-100 | SPS thrust and flow from SRC-02 (`FENG`, `3MDOT`); the rest placeholders until a source is found per story |
| Apollo 11 translunar and transearth trajectory (TLI state, midcourse, LOI, entry interface, splashdown) | The cruise and entry phases | APS-100 | Partly closed (APS-104): TLI, the evasive burn, MCC-2 and LOI from SRC-08 tables 7-II and 7-III; the S-IVB's thrust and pitch programme are placeholders fitted to them. Closed for the entry (APS-105): table 7-VII, SRC-43, SRC-44, SRC-45; the transearth injection and coast remain |

## Citing sources

Cite a source with its identifier and a location precise enough to find the value again:
`[SRC-nn location]`, several separated by `;`.

| Location | Syntax | Example |
| --- | --- | --- |
| Page | `p. <page>` | `[SRC-13 p. 12]` |
| Section | `§<section>` | `[SRC-23 §4.2.3]` |
| Source file and lines | `<file>:<line>[-<line>]` | `[SRC-01 THE_LUNAR_LANDING.agc:120-134]` |
| Mission elapsed time | `GET <hhh:mm:ss>` | `[SRC-06 GET 102:38:22]` |
| Table or figure | `table <n>` / `fig. <n>` | `[SRC-08 table 5-I]` |

- **Specs**: cite in the requirement itself or in a *Sources* section of the spec.
- **Code**: `// Source: [SRC-13 p. 12] — <what the value is>.`
- **Deviations** (constitution I): `// Deviation from [SRC-01 …]: real behaviour …; the simulator
  does … because ….`
- **Version caveat**: when the cited document is a *nearest* or *later* revision, say so:
  `[SRC-11 p. 2.1-5, LM-10+ revision]`.
- **Adding a source**: append the next free `SRC-nn`; never renumber or reuse an identifier (a
  withdrawn source keeps its number and is marked *withdrawn*). Record the link-check date, rights
  as stated by the host, usage and dependent epics, and update the matrix.
