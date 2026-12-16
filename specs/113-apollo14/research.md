# Research: Apollo 14 abort-switch workaround

## R1 · What Luminary099 does with a failed ABORT switch

- **Decision**: use Luminary099 as is. P63IGN sets LETABORT at ignition (SRC-01
  `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`, "SET FLAG FOR P70-P71"). Each pass of routine
  10,11 (`P70-P71.agc`) then checks: LETABORT set? MODREG = 71 (P71NOW?)? ABORT STAGE (channel 30
  bit 4)? MODREG = 70 (P70NOW?)? ABORT (channel 30 bit 1)? and goes to P70A/P71A.
- **Verified** on the emulator: with the discrete on and only PRO answered, P70 starts at
  ignition (102:33:01 in the Apollo 11 descent).

## R2 · The adapted keys

- **Flown (Luminary178, SRC-36/37)**: V21N01E 1010E 107E before ignition; manual throttle-up at
  TIG+26 s; V25N07E 101E 200E 1E (ZOOMFLAG); V25N07E 105E 400E 0E; V21N01E 1010E 77E.
- **Luminary099 differences**: MODREG is at 1011 (the listing: `TS MODREG` = 55011). There is no
  ZOOMFLAG: TIG-0 schedules P63ZOOM (FLATOUT and AVEGEXIT = LUNLAND, the throttle-up and the
  landing guidance) only after `CHECKMM 63`. With MODREG = 71 at TIG-0, neither happens and no
  key can schedule them.
- **Decision**: key the first entry at the flashing V99 after TIG has passed, then PRO. TIG-0 has
  then armed P63ZOOM; the ignition, a few seconds late, sets LETABORT with MODREG already 71.
  After ignition: V25N07E 105E 400E 0E, then V21N01E 1011E 77E. Re-enable: V25N07E 105E 400E 1E.
- **Verified** on the emulator: the Apollo 11 descent with the discrete on and these keys lands
  nominally (P63 → P64 → P65 → P66); the flown order (first entry before TIG) leaves the LM at
  minimum thrust, unguided, and it crashes.
- **Alternatives**: keying all entries after ignition (R10 aborts within a pass: impossible);
  patching the rope (forbidden: the flight software stays unmodified).

## R3 · The simplified computer

- **Decision**: model the words the workaround touches: MODREG (the program, 1011) and FLAGWRD9
  (105, bit 400 LETABORT); other addresses are kept in an ordered map. N01 is a machine-address
  noun (PINBALL: the address is requested in R3 first), N07 three octal components (ECADR, bits,
  1 or 0). TIG-0 arms the ZOOM only in P63; ignition sets LETABORT; each step after ignition,
  the R10 monitor applies Luminary099's order of checks. A load of MODREG changes the program but
  not PROG (as in Luminary099); the burn goes on in 70 and 71.
- **Rationale**: the same keys must work on both computers (acceptance criterion).

## R4 · Flight end on an abort program

- **Decision**: once PROG shows 70 or 71 (NEWMODEX displays it; a crew load of MODREG does not),
  the flight ends with `Outcome::Abort`. The abort guidance is not flown (no ascent stage yet).

## R5 · Apollo 14 data

- PDI 108:02:26.5 (MR Table 6-III, MR time base as ALSJ); 7.8 n.mi., 5,565.6 ft/s, +0.08°,
  7.38° S 1.57° W. Touchdown 108:15:09.3 (landing time 762.8 s after PDI).
- Masses (MR Table A-II, §8.11): 34,067.8 lb at PDI; descent loaded 18,417.2 lb, none burned
  before PDI (DOI by the CSM); ascent 5,225.2 lb; RCS 634 lb.
- Target: LROC LM (−3.64589°, 342.52806° E) moved 55 ft south, 165 ft west (MR §6.2.2).
- Site update +2,800 ft at 108:04:49.8 (MR Table 8-V).
- Debrief points: ALSJ crew calls (spec input), fuel 794.0/18,417.2 at 108:15:11.

## R6 · CAPCOM

- Haise's calls (SRC-36): "You're Go for Fra Mauro" 107:58:51, Go at 1/3/4/5/8, "6 plus 40 is
  throttle down", "go for landing" 108:11:37, "Low level" 108:14:25, "60 seconds" 108:14:52.
- Adapted read-ups (not historical words): at TIG − 4 min the first entry and PRO after TIG; on
  ignition the two remaining entries. Marked as adaptations in the code and docs.
