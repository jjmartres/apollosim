# Research: Lunar orbit insertion

Sources:
- SRC-08 1971 edition: table 7-II (the Moon reference states), table 7-V (lunar orbit
  manoeuvres) and table B-1 (masses).
- New SRC-47, Apollo Flight Journal, Apollo 11 day 4: pages `11day4-approach`, `12day4-loi1`,
  `13day4-tv-orbit` and `14day4-loi2`.
- SRC-02, Comanche055.

## R1. Apollo 11's lunar orbit insertion

Table 7-II (Moon reference, nautical miles, ft/s, degrees):

| Event | GET | Lat | Long | Alt | Vel | FPA | Hdg |
|---|---|---|---|---|---|---|---|
| LOI-1 ignition | 75:49:50.4 | 1.57S | 169.58W | 86.7 | 8250.0 | −9.99 | −62.80 |
| LOI-1 cutoff | 75:55:48.0 | 0.16N | 167.13E | 60.1 | 5479.0 | −0.20 | −66.89 |
| LOI-2 ignition | 80:11:36.8 | 0.02S | 170.09E | 61.8 | 5477.3 | −0.49 | −66.55 |
| LOI-2 cutoff | 80:11:53.5 | 0.02S | 169.16E | 61.6 | 5338.3 | 0.32 | −66.77 |

Table 7-V:

| Burn | Time | ΔV | Orbit |
|---|---|---|---|
| LOI-1 | 357.5 s | 2,917.5 ft/s | 169.7 × 60.0 n.mi. |
| LOI-2 | 16.8 s | 158.8 ft/s | 66.1 × 54.5 n.mi. |

The PADs, read by McCandless [SRC-47]:

**LOI-1 PAD** (read at 072:51:24):
- SPS/G&N 62710, trims +0.98 and −0.19;
- TIG 075:49:49.65;
- N81 −2889.7, −0394.4, −0068.6;
- attitude 358, 226, 347;
- HA 169.2, HP +61.0;
- ΔVT 2917.3, burn time 6:02, ΔVC 2910.8;
- no ullage.

**LOI-2 PAD** (read at 078:58:58):
- SPS/G&N 38320, trims +1.66 and −0.81;
- TIG 080:11:36.03;
- N81 −0140.8, −0000.0, −0074.3;
- attitude 000, 196, 359;
- HA 65.7, HP +53.7;
- ΔVT 159.2, burn time 0:17;
- ullage two jets for 19 s;
- bank A only;
- heads down, retrograde, pitched up 28°.

**Contact and orbit times**:
- LOS 075:41:23; AOS 076:15:29 (076:05:30 had LOI not been performed).
- Period after LOI-1: 2 h 08 min 37 s.
- The next AOS: 078:23:31.

- **Decision**: these values, cited as SRC-08 and SRC-47.
- **Rationale**: primary sources; the PAD values match table 7-V within a few ft/s.
- **Alternatives**: the 1969 edition of SRC-08, which has the same tables in a less legible
  scan.

## R2. Where table 7-II's state goes (the Moon-fixed frame)

- **Decision**: a Moon-fixed frame taken at LOI-1's ignition:
  - X toward the Earth (minus the simulation's Moon position);
  - Z along the normal of the Moon's geocentric orbit (position × velocity), standing in for the
    Moon's pole (1.5° from it);
  - Y completes the triad;
  - longitude east of X; latitude from the X–Y plane.

  The selenocentric velocity comes from the speed, the flight path angle and the heading (north
  = Z), and the Moon's own velocity is added. The Moon's rotation is neglected: table 7-II's
  velocities are space-fixed.
- **Rationale**:
  - The mean Earth points along X, as in IAU selenographic coordinates; librations stay within
    about 7°.
  - The PADs and orbits are relative, so the frame only sets where on the Moon LOS happens. LOS
    and AOS are scheduled at Apollo 11's times, not computed from geometry.
- **Alternatives**: the IAU rotation model, rejected as too much for a placement that nothing
  reads back. A placeholder named in the code.

## R3. The start state

- **Decision**: start at 075:35:00, a 14 min 50.4 s coast before table 7-II's ignition state.
  - The coast backward is integrated with a negative RK4 step under the full gravity (Earth, Moon
    and Sun, time-dependent).
  - The attitude points the SPS along the PAD's ΔV (heads down, as the PAD's 358/226/347 implies
    on the landing site REFSMMAT).
  - The platform and REFSMMAT are the LOI REFSMMAT: X along the position at ignition, Y opposite
    the orbit's angular momentum, Z completing. This is the cruise's `platform()` built about the
    Moon, which keeps the burn's middle gimbal small.
- **Rationale**:
  - The flown trajectory returns to table 7-II's state at 75:49:50.4.
  - The gap of 0.75 s with the PAD's TIG stays: it is Apollo 11's own gap.
- **Alternatives**: start at the ignition, rejected because it leaves no time for P30 and P40;
  start at the PAD's read-up (72:51), rejected as three idle hours.

## R4. Masses

- **Decision**:
  - total = PAD weight 62,710 lb + LM 33,294.5 lb (table B-1, as phase 02);
  - SPS propellant = the loaded 40,803 lb less what MCC-2's weight shows gone: 63,473.0 −
    62,710 lb, a placeholder;
  - inertia scaled with the mass, as in the cruise.

  After the jump to LOI-2 the masses are those the flight left: the mass is not reset to the
  PAD's 38,320 + LM.
- **Rationale**: the PAD weight is the ground's figure for the burn. 6 min at 63.8 lb/s burns
  about 22,800 lb, which matches 62,710 − 38,320 within the LM/RCS bookkeeping.

## R5. Ground targeting for the lunar burns

- **Decision**: each lunar PAD keeps Apollo 11's TIG and ΔV direction in local vertical axes
  about the Moon. The ground solves two parameters by Newton iteration with finite differences:
  - the ΔV magnitude;
  - a pitch of the direction within the orbit plane, at most ±5°.

  The finite burn reproduces how both computers fly an external ΔV: thrust fixed in inertial
  space along the ΔV at TIG, mass flowing, cut off when the sensed ΔV equals the magnitude. The
  burn is integrated at 1 s steps under the full gravity. The resulting orbit's apolune and
  perilune are the osculating apsides about the Moon at cutoff, above the Moon's mean radius
  (1,737.4 km). The solve reaches table 7-V's orbit within 0.5 n.mi.
- **Rationale**:
  - A 6-minute burn sweeps about 20° of arc, so an impulsive solve misses the orbit by tens of
    miles.
  - The real ground also targeted both apsides.
  - Comanche055's external ΔV mode decrements VG by the sensed ΔV only [SRC-02 `P40-P47`
    UPDATEVG], which keeps the thrust inertially fixed. The simplified CMC does the same.
- **Alternatives**: magnitude only, rejected because the perilune would follow the approach
  uncontrolled; Lambert targeting, rejected as not how P30 works.

## R6. The simplified CMC about the Moon

- **Decision**: a `Primary` (Earth or Moon) set by the uplink.
  - With the Moon, the state vector is selenocentric (stable-member axes) and the gravity is
    −μ_moon r/r³ with no J2.
  - `coasted`, P30's local vertical axes and N42's apsides use the primary's μ.
  - N42 and N62's altitudes are measured from the primary's radius (Moon 1,737.4 km).
  - The Moon's motion around the Earth is neglected, as the computer's conic coasting did between
    uplinks. The Earth's tidal pull is about 10⁻⁵ m/s².
- **Rationale**: Comanche's navigation is primary-relative with MOONFLAG [SRC-02].

## R7. Comanche055 about the Moon

- **Decision**: a lunar uplink.
  - The CSM and LM permanent state vectors are written relative to the Moon:
    - positions B27 m, velocities B5 m/cs (RRECT "B29/B27") [SRC-02 `ERASABLE_ASSIGNMENTS.agc`];
    - CMOONFLG (flag 8 bit 12) and MOONFLAG (flag 0 bit 12) set.
  - Average-G's RN and VN stay at B29 and B7, Moon-relative, with GDT/2 from μ_moon. CALCGRAV
    takes the Moon by RTX2 = 2.
  - Integration initialisation sets RTX1 and RTX2 from the flags, so P30 and P40 coast about the
    Moon by themselves.
- **Rationale**: as the flight program holds a lunar-sphere state [SRC-02
  `INTEGRATION_INITIALIZATION.agc`, `SERVICER207.agc` CALCGRAV].
- **Risk**: if Comanche's N42 or the burn misbehave with the uplinked lunar state, the full-flight
  test shows it. The fallback is to fix the flags and the scaling, never to drop Comanche from
  the phase.

## R8. The ground and CAPCOM in phase 03

- **Decision**:
  - At the start (075:35:00), the LOI-1 PAD is "already read up": it is listed on the PAD panel
    and logged as read at 072:51:24, and CAPCOM's go for LOI is logged.
  - LOS at 075:41:23 and AOS at 076:15:29: two new log events. No CAPCOM call between them.
  - At AOS CAPCOM asks for the burn status report.
  - At 078:58:58 the LOI-2 PAD is read up and the state vector uplinked.
  - The ground's own LOS and AOS for the second and third revolutions are left out: Houston
    listens through the jump.
- **Jumps**:
  - before LOI-1 burns, none past it (only to TIG − 15 min, already past at the start);
  - after LOI-1's cutoff, to the LOI-2 PAD's read-up (78:58:58);
  - then to TIG − 15 min (79:56:36);
  - after LOI-2, to the acquisition of signal (080:33:21); the phase ends at 080:35:00.
- **Rationale**: fidelity and pacing, with about 3 minutes of play per burn.

## R9. Outcome and score

- **Decision**: a new `Outcome::LunarOrbit { apolune, perilune }` (m) when LOI-2 has flown.
  - `Outcome::NoLoi` when the phase ends without LOI-1.
  - `Impact` when the perilune is below the surface (the flight hits the Moon).
  - Score:
    - 40 for being in lunar orbit;
    - plus 30 each for the apolune and the perilune within 5 n.mi. of 66.1 × 54.5, less 3 per
      n.mi. beyond;
    - a game rule, documented in the help.
  - The debrief lists both burns (ΔV, firing time, beside table 7-V) and the orbits after each
    burn, beside table 7-V's.
- **Rationale**: same pattern as phase 02's on-course score.

## R10. Hints, map, mission select, save

- **Hints**: the existing PAD/P30/P40 flow (Context::Translunar, `tli_over: true`) plus a LOS
  line ("Behind the Moon: no contact with Houston") under a new Context::LunarOrbit that reuses
  the translunar rules.
- **Map**: in phase 03 the map is centred on the Moon at scale (the Moon to scale, the orbit
  trail), seen from the orbit's pole.
- **Mission select**: phase 03 is "CM · P30 P40", difficulty 3, 300 minutes of ground elapsed time (075:35 to 080:35).
- **Save**: phase name "loi".
