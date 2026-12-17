# Research: Comanche055 and the command module

## R1 — The rope and its map

- **Decision**: embed `Comanche055.binsource` unchanged:
  - Virtual AGC commit `f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4`, the same commit as
    Luminary099's;
  - public domain;
  - SHA-256 `5a910b1d69cf9ef3b0f1ecc241271e0dd15f27e305d533028061ed2b71ffafcf`.

  Extract `Comanche055.map` from the yaYUL listing published by Virtual AGC (78 files, in
  `MAIN.agc`'s include order), in Luminary099's map format.
- **Rationale**:
  - The existing reader takes the listing unchanged, and all 36 banks pass their checksums.
  - The map's 31,771 lines (32,520 words) match the rope word for word.
  - ADR 0002 already checked this listing and planned this step.
- **Alternatives**:
  - Assembling with yaYUL: rejected for the same reasons as in ADR 0002.
  - Leaving the map out: rejected. The debugger and the set-up code rely on labels, and the CM
    stories will too.

## R2 — Does Comanche055 run on the emulator?

- **Finding**: yes, with no change to the CPU:
  - a cold start gives alarm 1107 (erasable memory destruction), as Luminary099 does;
  - RSET clears it;
  - `V37E00E` selects P00;
  - `V16N36` shows the clock counting;
  - V35 lights every DSKY lamp.
- **Consequence**: `Computer` stays one type. A `comanche` set-up module goes beside
  `luminary`.

## R3 — CSM wiring

- **Decision**: a CSM spacecraft wiring beside the LM's, sharing the IMU (CDUX–Z, the PIPAs and
  the gyro torquing that P52 needs).
  - **Optics**: CDUT is the trunnion and CDUS the shaft ("OPTY", "OPTX"). Their commands are
    CDUTCMD and CDUSCMD [SRC-02 `ERASABLE_ASSIGNMENTS.agc`].
  - **SPS**: on with channel 11 bit 13 (`SPSON`: `CAF BIT13`, `WOR DSALMOUT`), at 20,500 lbf
    (`FENG`), with a 63.8 lb/s flow (`3MDOT`) [SRC-02 `P40-P47.agc`].
  - **TVC**: in TVC mode the same command counters carry the engine's pitch (TVCPITCH = CDUSCMD)
    and yaw (TVCYAW = CDUTCMD), released by channel 14 bits 11 and 12 [SRC-02 `TVCDAPS.agc`].
  - **RCS**: the SM RCS jets on channels 5 and 6, and the CM RCS after CM/SM separation; the jet
    tables come from `RCS-CSM_DIGITAL_AUTOPILOT.agc` and the entry DAP.
  - **Hand controllers**: the THC and RHC on channel 31, as on the LM.
- **Rationale**: the counters and channels are the same hardware. Only their meaning changes
  between the vehicles.

## R4 — The simplified CMC

- **Decision**: a second simplified computer beside the simplified LGC. It shares the DSKY model,
  PINBALL, the executive and waitlist, and the conic routines. It carries only the programs each
  story needs, with the CM's verbs and nouns:
  - P00;
  - P15 (TLI monitor);
  - an uplink in place of P27;
  - P30, P40, P41, P47;
  - P52;
  - P61–P67.
- **Rationale**: as on the LM side, the simplified computer is the default and Comanche055 is
  chosen with `c`. A full-flight test with Comanche055 validates each phase.

## R5 — Central bodies and coasts

- **Decision**:
  - the simulation gains a central body (Earth or Moon), with its μ, its radius and, for the
    Earth, its rotation and its atmosphere;
  - for the translunar and transearth coasts the Moon moves on an ephemeris fitted to SRC-08's
    trajectory, and both bodies' gravity acts;
  - long coasts jump to the next event (a midcourse, an alignment, entry interface) with a
    long-step propagator. The computer's clock is advanced and its state vector uplinked, as the
    ground did (P27).
- **Rationale**: three days at a 20 ms step is 13 million steps, too long to fly or test. The
  crew flew the coasts with ground uplinks.
- **Alternatives**: a patched conic (rejected: midcourse corrections need both bodies' gravity);
  running the emulator through the coast (rejected: hours of computing).

## R6 — Vehicles

- **Decision**:
  - **CSM**: the SPS (R3), the SM RCS (16 jets of 100 lbf), and masses from SRC-08.
  - **CM at entry**: the CM RCS; a trimmed lift-to-drag ratio pad-loaded as in Comanche055 (LAD,
    LOD in `REENTRY_CONTROL.agc`); drag from the CM's shape; drogue and main parachutes; masses
    and splashdown from SRC-08.
- **Gaps**: the CSM handbook figures (jet geometry, inertia, aerodynamic coefficients) need a
  source per story. Until found they are placeholders, named as such.

## R7 — Front-end

- **Decision**: shared widgets: the DSKY, the FDAI, the window, the event log, CAPCOM and the
  debrief.
  - **DSKY**: shows the CM's light set.
  - **New CM instruments**: the entry monitor system (ΔV counter, g-meter, range to go), and
    sextant and telescope views for APS-112.
  - **Star catalogue**: the 37 navigation stars from Comanche's star table (`STAR_TABLES.agc`),
    over a bright-star background.
  - **Mission select**:
    - phase 02 (TLI and the cruise to lunar orbit insertion, APS-104);
    - P52 in the cruise (APS-112);
    - phase 09 (entry, APS-105);
    - phases 01, 03, 04 and 06 stay "coming soon".
- **Rationale**: the LM cockpit's layout already holds a DSKY, a window, attitude and two
  instruments.

## R8 — Order

- **Decision**: APS-104 → APS-112 → APS-105.
- **Rationale**: APS-104 builds what the others need: the CSM, the Earth–Moon system, Comanche's
  set-up and the CM cockpit. APS-112 adds the optics in the cruise. APS-105 adds the atmosphere
  and the CM alone.
