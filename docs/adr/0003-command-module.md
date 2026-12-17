# ADR 0003 · The command module side: Comanche055 on the same emulator

- **Status**: Accepted (2026-12-17)
- **Story**: APS-114 (epic APS-100)
- **Spec**: [`specs/114-comanche055/`](../../specs/114-comanche055/spec.md)

## Context

The LM side of epic APS-100 is done: the descents, the ascent and the rendezvous all run on
Luminary099. The CM side is still to build:

- the translunar injection and the midcourse corrections (APS-104);
- the sextant and star sightings (APS-112);
- the entry and splashdown (APS-105).

All three need a second rope (Comanche055), a CSM, and a command module cockpit. The spike looked
at three questions:

- how to get the rope;
- whether the emulator can run it;
- what of the LM's design carries over.

## Decision

### Rope (R1)

- `apollosim-rope` embeds `Comanche055.binsource` unchanged [SRC-40]:
  - pinned at Virtual AGC commit `f5e749fa9e5b7b9ca65a859f8b4f1e7794107ad4`, the same commit as
    Luminary099's;
  - public domain;
  - file SHA-256 `5a910b1d69cf9ef3b0f1ecc241271e0dd15f27e305d533028061ed2b71ffafcf`.
- `Rope::comanche055()` reads it with the existing reader, and all 36 banks pass their checksums.
  The image's SHA-256 is **`80fc470efeae0370690fa1313ddc39c2d881325d9188b19238fe016ed4aa8379`**.
  It was computed by the crate and, independently, by a separate reader during the spike.
- `SourceMap::comanche055()` comes from the yaYUL listing published by Virtual AGC [SRC-04]: 84
  files in `MAIN.agc`'s include order, 35,642 lines. Its 36,504 words match the rope one for
  one. The only rope words left out are the banks' check sums and unused words, as with
  Luminary099.

### Emulator (R2, R3)

- **One computer.** Comanche055 runs on `Computer` with no change to the CPU:
  - a cold start gives alarm 1107, and RSET clears it;
  - once the fresh start has settled (a V37 keyed in its first seconds is dropped), `V37E00E`
    selects P00 and MODREG (1011) holds 0;
  - `V16N36` counts the clock;
  - Comanche's own self-check (option 10) runs clean.
- **A `comanche` set-up module**, beside `luminary`, loads each phase: pad loads, state vectors,
  REFSMMAT and clock, as `Luminary::apollo11_*` do.
- **A CSM wiring**, beside the LM's. The counters and channels are the same hardware; only their
  meaning changes. It covers:
  - **IMU**: shared with the LM: CDUX–Z and the PIPAs, plus the gyro torquing that P52 needs
    (still unwired on the LM).
  - **Optics**: CDUT is the trunnion and CDUS the shaft (`OPTY`, `OPTX`), driven through CDUTCMD
    and CDUSCMD [SRC-02 `ERASABLE_ASSIGNMENTS.agc`]. The MARK buttons go in as on the LM's
    channel 16.
  - **SPS**: on with channel 11 bit 13 (`SPSON`: `CAF BIT13`, `WOR DSALMOUT`), 20,500 lbf (`FENG`),
    63.8 lb/s (`3MDOT`) [SRC-02 `P40-P47.agc`].
  - **TVC**: in TVC mode the command counters carry the engine's pitch (TVCPITCH = CDUSCMD) and
    yaw (TVCYAW = CDUTCMD), released by channel 14 bits 11 and 12 [SRC-02 `TVCDAPS.agc`].
  - **RCS**: the SM RCS (16 jets) before CM/SM separation and the CM RCS after, both on channels
    5 and 6, with the jet tables of `RCS-CSM_DIGITAL_AUTOPILOT.agc` and the entry DAP.
  - **Hand controllers**: the THC and RHC on channel 31.
  - **DSKY**: the CM's light set. Comanche's V35 lights ten lamps (UPLINK ACTY, NO ATT, STBY,
    KEY REL, OPR ERR, TEMP, GIMBAL LOCK, PROG, RESTART, TRACKER), not the LM's ALT, VEL, PRIO
    DISP and NO DAP, so the CM DSKY shows only those.

### Simplified CMC (R4)

- A second simplified computer, beside the simplified LGC. It shares the DSKY model, PINBALL, the
  executive and waitlist, the conic routines and the DAP's structure.
- It carries only the programs each story needs, with the CM's verbs and nouns:
  - P00;
  - P15 (TLI monitor);
  - a ground uplink in place of P27;
  - P30, P40, P41, P47;
  - P52;
  - P61–P67.
- As on the LM side, the simplified computer is the default, `c` chooses Comanche055, and a
  full-flight test with Comanche055 validates each phase.

### Simulation (R5, R6)

- **Central body**: the simulation gains one, the Earth or the Moon (μ, radius). The Earth adds
  its rotation and atmosphere for the entry.
- **Moon ephemeris**: on the translunar and transearth coasts the Moon moves on an ephemeris
  fitted to SRC-08's trajectory, and both bodies' gravity acts.
- **Long coasts** jump to the next event (a midcourse, an alignment, entry interface) with a
  long-step propagator. The computer's clock is advanced and its state vector uplinked, as the
  ground did with P27. Three days at the 20 ms step would be 13 million steps, too long to fly or
  test.
- **Vehicles**:
  - **CSM**: the SPS (above), the SM RCS (16 jets of 100 lbf), and masses from SRC-08.
  - **CM at entry**: the CM RCS; a trimmed lift-to-drag ratio pad-loaded as Comanche055 expects
    (LAD, LOD in `REENTRY_CONTROL.agc`); drag; the drogue and main parachutes; masses and
    splashdown from SRC-08.
- **Placeholders**: figures without a source yet (jet geometry, inertia, aerodynamic
  coefficients, the CSM-107 erasable load) are named as such, as on the LM side. The sources
  registry lists them as gaps.

### Front-end (R7)

- **Shared widgets**: the DSKY (with the CM light set), the FDAI, the window, the event log,
  CAPCOM and the debrief.
- **New CM instruments**:
  - the entry monitor system (ΔV counter, g-meter, range to go) for SPS burns and entry;
  - sextant and telescope views for APS-112, with the 37 navigation stars of Comanche's star
    table (`STAR_TABLES.agc`) over a bright-star background.
- **Mission select**:
  - phase 02 (TLI and the cruise to lunar orbit insertion, APS-104);
  - P52 in the cruise (APS-112);
  - phase 09 (entry, APS-105);
  - phases 01, 03, 04 and 06 stay "coming soon".

### Order (R8)

APS-104 → APS-112 → APS-105:

- APS-104 builds the CSM, the Earth–Moon system, Comanche's set-up and the CM cockpit.
- APS-112 adds the optics in the cruise.
- APS-105 adds the atmosphere and the CM alone.

## Consequences

- **No new tool or dependency**: the CM's program is in the workspace, checked word for word,
  with its listing for the debugger.
- **Shared emulator**: emulator fixes help both programs. A CPU change must keep both
  self-checks and every full flight green.
- **Crate size**: `apollosim-rope` grows by about 2.7 MB of text, still far below the crates.io
  limit once compressed.
- **Bigger scope per story**: each CM story carries more than an LM one (a new central body, a new
  vehicle, a new cockpit). The order above keeps each story flyable on its own.
- **Fidelity at the start**: until the CSM handbooks are sourced, some dynamics are placeholders,
  stated in each story's research.

[SRC-02]: ../sources.md#src-02--comanche055-source-code-cm-apollo-11
[SRC-04]: ../sources.md#src-04--virtual-agc-project
[SRC-40]: ../sources.md#src-40--comanche055-octal-rope-listing-virtual-agc
