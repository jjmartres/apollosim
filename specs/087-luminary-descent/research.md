# Research

- **Erasable load** (SRC-26, LM-5 prelaunch load, transcribed): 121 entries. The launch REFSMMAT
  is replaced by the landing alignment; PIPA biases and scale factors and gyro drifts are left at
  zero.
- **Addresses** (SRC-01 `ERASABLE_ASSIGNMENTS.agc`, resolved and checked against the pad load):
  MODREG 1011, FAILREG 375, RRECTLEM 1626, RRECTCSM 1554, REFSMMAT 1733, MASS 1244, LEMMASS
  1331, TLAND 2400, WM 2324, LAND 3634.
- **Scaling**: position 2^27 m and velocity 2^5 m/cs near the Moon; times in centiseconds at
  2^28; masses kg at 2^16; REFSMMAT at 2^1.
- **CSM state**: P63's integration aborts with alarm 00430 (INT-ABRT) without one; a circular
  60 NM orbit overhead does.
- **Throttle** (`THROTTLE_CONTROL_ROUTINES.agc`): at full throttle the program sends 4096 pulses
  each pass and throttles down from FMAXODD (3841 pulses, FSAT): the command saturates there.
- **EDRUPT**: MAKERUPT (`EXTEND; EDRUPT MAKERUPT`) returns the DAP to interrupt mode. Taken for a
  pending T4RUPT, the Virtual AGC keeps the EDRUPT word in BRUPT, so RESUME runs TC MAKERUPT and
  the EDRUPT again. Keeping 07000 instead made Luminary execute TC A and trip the TC trap.
- **DOWNRUPT**: the telemetry asks for words every 20 ms (`FRESH_START_AND_RESTART.agc`
  STARTSUB). Without it P63 ran at about 70% busy and V16N68 with cycle stealing raised no
  alarm; with it, about 80%, and 1202 follows V16N68 as on Apollo 11.
- **Crew procedure** (SRC-08, SRC-01): N61 PRO, V50N25 (R1 00014: ENTR skips R51), V50N18 (PRO
  manoeuvres, ENTR accepts), V99 PRO; R13 selects P66 on a ROD click in ATT HOLD; P68 by
  V37E68E.
