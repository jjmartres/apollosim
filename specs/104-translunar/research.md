# Research: Translunar injection and midcourse corrections

## R1 — The world and its frame

- **Decision**: positions are Earth-centred inertial, on the mean equator and equinox of date.
  - The Earth is a point mass: μ = 3.986004418e14 m³/s², radius 6,378,137 m.
  - The Moon (μ 4.9048695e12) and the Sun (μ 1.32712440018e20) act as third bodies. Each adds
    μ_b[(r_b − r)/|r_b − r|³ − r_b/|r_b|³].
  - GET 0 is the launch, 1969-07-16 13:32:00 UTC (SRC-08), JD 2440419.063889.
  - Earth rotation uses GMST (IAU 1982) for the geographic conversions of table 7-II.
- **Rationale**:
  - a point-mass Earth is accurate enough after TLI;
  - the Moon must perturb the trajectory, or it misses the pericynthion;
  - the Sun's term is cheap.
- **Alternatives**: patched conics (rejected: no smooth arrival); J2 (rejected: negligible over a
  few hours in orbit before TLI).

## R2 — Ephemerides

- **Decision**:
  - the Moon from Meeus *Astronomical Algorithms* ch. 47, with the larger periodic terms;
  - the Sun from ch. 25, low accuracy;
  - ecliptic of date, rotated by the mean obliquity.
  
  The tests check them against Meeus' worked examples 47.a and 25.a, to within 0.1°.
- **Rationale**: this gives about 0.01–0.05° for the Moon and 0.01° for the Sun. That is enough:
  the ground's targeting uses the same model, so the trajectory is consistent with itself.

## R3 — The S-IVB TLI burn (placeholder)

- **Decision**:
  - the phase starts at 2:34:00. Table 7-II's ignition state is back-propagated 616.2 s on a
    two-body Earth;
  - the S-IVB stack is 140,850 kg, with 900 kN of thrust and 217.9 kg/s of flow (vₑ 4,130 m/s);
    this gives 10,441 ft/s in about 347 s;
  - the IU steers in the orbit plane at a pitch above the local horizontal of p₀ + p₁·t, and
    cuts off at 35,567 ft/s inertial;
  - p₀ and p₁ are fitted (a test pins them) so that the cutoff altitude and flight path match
    table 7-II;
  - after cutoff the stack becomes the docked CSM and LM of table B-1. Transposition and docking
    are not flown.
- **Rationale**: the IU's iterative guidance is not documented in our sources. The burn is
  watched, not flown by the crew.
- **Adaptation**: Comanche055 has no P15 (its FCADRMM1 table). The crew watches V16N62 and the
  EMS, as Apollo 11's crew did (SRC-41, "TLI PAD" and cutoff "VI 35579").

## R4 — The docked CSM

- **Decision**:
  - masses (SRC-08 B-1, 8-X): 43,894 kg after docking (96,767.5 lb), of which 17,170 kg is SPS
    propellant (37,850 lb remaining of 40,803 loaded, a placeholder split) and 608 kg is SM RCS
    (1,340 lb);
  - inertia: 57,006, 532,219 and 534,981 slug-ft², times 1.35582 to give kg m²;
  - SPS (SRC-02 `FENG`, `3MDOT`): 91,188 N and 28.94 kg/s, along body +X through the gimbal;
  - the gimbal follows the TVC command at 10°/s (placeholder), within ±6°;
  - the gimbal pivot is 8 m behind the centre of gravity (placeholder), so the TVC produces
    torque;
  - SM RCS: 16 jets of 445 N in four quads (A +Z, B +Y, C −Z, D −Y, at 2 m from the X axis;
    placeholder geometry), each quad with ±X translation and roll pairs plus pitch and yaw.
- **Masses struct reuse**: `dry` is the CSM without the SPS propellant plus the LM, `descent`
  is the SPS propellant, `rcs` is the SM RCS, and `ascent` is 0. During TLI, `dry` is the
  S-IVB stack and `descent` its propellant.

## R5 — Jumps and events

- **Decision**:
  - the events are TLI ignition (2:44:16.2), the evasive TIG (4:40:01.0), the MCC-2 TIG
    (26:44:57.92) and the end (75:49:50.4);
  - `j` propagates the coast to 15 min before the next event (to the end if none is left),
    without the computer: RK4 at a 10 s step, 1 s within 30,000 km of the Moon;
  - the computer's clock is advanced, and the ground uplinks the state vector;
  - a jump is refused while an engine runs, within 15 min of an event, or before TLI cutoff +
    10 min;
  - a jump is recorded as an act at its step, so replays repeat it.
- **Rationale**: it is a 73 h phase; with jumps it can be played in minutes.

## R6 — The ground's PADs

- **Decision**:
  - each PAD keeps SRC-41's TIG and ΔV direction (local vertical: X forward, Y −orbit normal,
    Z down);
  - the evasive PAD is (5.1, 0, 19.0) ft/s and the MCC-2 PAD is (11.8, −0.3, 17.7) ft/s;
  - the magnitude is scaled by a secant solve (an impulsive burn, propagated to pericynthion)
    until the predicted pericynthion is 180.8 and 61.5 n.mi. (table 7-III);
  - CAPCOM reads the PAD up at 003:59:24 and 025:49:20 (or at the jump that skips past those
    times).
- **Rationale**: the trajectory is the simulation's, so Apollo 11's numbers do not hit the
  target. Keeping the direction and solving the magnitude stays close to the historical PADs.

## R7 — The simplified CMC

- **Decision**: a new `Cmc`, modelled on the simplified LGC's structure but kept small:
  - **P00**: idle; V16N62 shows VI (ft/s), H-dot (ft/s) and H (n.mi., 0.1).
  - **P30**: V06N33 flashes (TIG; PRO accepts, or the crew loads it), then V06N81 (ΔV LV, 0.1
    ft/s, loadable), then V06N42 (HA, HP, ΔVT), then V37 to the next program.
  - **P40**:
    - V50N18 flashes, and PRO starts the manoeuvre to the burn attitude (body X along ΔV,
      heads as is);
    - V06N40 counts down (time from TIG, VG, ΔV accumulated);
    - V99N40 flashes at TIG − 5 s; on PRO the SPS ignites at TIG;
    - steering is cross product: the TVC nulls the angle between the thrust and VG, and the RCS
      DAP holds roll;
    - cutoff comes when VG along the thrust < SPS tail-off (0.3 ft/s); then V16N40, and on PRO
      V16N85 (residual VG in body axes);
    - without PRO at V99, no ignition (the burn is missed).
  - **P47**: V16N83 shows the ΔV accumulated in body axes (from the PIPAs).
  - **Navigation**: the state is propagated by average-G during burns and by Kepler between
    uplinks (on an Earth conic). The uplink resets it.
- **Rationale**: the same programs and displays Comanche shows (SRC-02 P30/P40 pages, GSOP),
  simplified.

## R8 — Comanche055 on the emulator

- **Decision**:
  - the wiring gets a `Vehicle` (Lm, Csm);
  - Csm uses the same IMU counters and the channel 30–33 IMU discretes;
  - SPS on/off from channel 11 bit 13;
  - TVC: TVCPITCH (054) and TVCYAW (053) are taken while channel 12 bit 8 (TVC enable) is set,
    85.41″ a bit (SRC-02 "1 ASCREV = 85.41 ARCSEC/BIT"), summed into the commanded angles;
  - SM RCS: channels 5 and 6 to the 16 jets (SRC-02 `RCS-CSM_DIGITAL_AUTOPILOT` jet table);
  - `comanche.rs`:
    - fresh start, then a wait of 10 s (APS-114 R6);
    - writes DAPDATR1/2 (docked CSM+LM, SM RCS quads), CSMMASS, LEMMASS, PACTOFF/YACTOFF
      trims, REFSMMAT plus REFSMFLG, the CSM state vector (RRECT, VRECT, TET; Earth sphere) and
      the clock (TIME2/TIME1);
  - the addresses come from the listing's ERASABLE_ASSIGNMENTS;
  - after a jump the clock is advanced and the state vector rewritten, as an uplink;
  - the scripted crew keys P30 and P40 with the PAD values, as on board.
- **Risk**: Comanche's P40 needs its DAP data and the TVC loop to behave. If the full TVC loop
  cannot be closed in this story, the scripted Comanche flight still runs P30 and P40, and the
  test measures the burns flown. Any remaining gap is recorded in the PR and the roadmap.

## R9 · What the Comanche055 flight taught (implementation notes)

- **CM PIPA**: 5.85 cm/s a pulse [SRC-02 `SERVICER207.agc` KPIP1], not the LM's 1 cm/s. The
  simplified CMC accumulates the burn along the thrust axis: the norms of quantized pulses add up
  high.
- **DAP data**: the V48 loads take effect only after V46 (keyed by the set-up). DAPDATR1 21102:
  CSM and LM docked, 0.5° deadband.
- **CMC mode**: SC CONT at CMC and CMC MODE at AUTO by default in the cruise (channel 31 bit 15
  low); otherwise R60 computes the manoeuvre but no jet fires.
- **R60**: at V50N18, PRO starts the manoeuvre; once turned the request comes again and ENTR ends
  R60. Then V50N25 R1 00204 (the gimbal test option) wants PRO.
- **Uplink race**: P00's state integration may be running when the ground writes the state after a
  jump and store its result over it; the ground sends the state again 10 s later.
- **SPS mechanical bias** [SRC-02 `P40-P47` PBIAS "PITCH MECH BIAS (-2.15 DEG, THRUST ON)",
  YBIAS "YAW MECH BIAS (+0.95 DEG, THRUST ON)"]: S40.2,3 points the nozzle, not the X axis, along
  the thrust. The CSM model puts the bias on the thrust line (the centre of gravity on it, so the
  gimbal alone turns the spacecraft) and the simplified CMC aims the nozzle too.
- **Impulsive burns**: Comanche055 does not steer a short burn (`DOSTRULL`, STRULLSW); the TVC DAP
  holds the attitude. The simplified CMC holds the thrust direction of the ignition likewise:
  steering on the last pulses of VG ran away in yaw.
- **Simplified DAP deadband**: the rates come from quantized CDUs, noisier than the 0.02°/s rate
  deadband; without an attitude deadband (0.2°, rate band 0.1°/s inside it) the jets chattered and
  emptied the SM RCS before MCC-2.
- **SPS propellant**: 40,803 lb loaded [SRC-08 table 8-X]; the cruise starts with 37,850 lb, a
  placeholder split.
- **Result**: with the scripted crew, the simplified CMC flies the evasive burn 0.07° and MCC-2
  0.03° off their PADs (pericynthion about 61 n.mi.); Comanche055 0.6° and 0.3° (about 60 n.mi.).
