# Research: P66 rate-of-descent and P68 landing confirmation

## R13 selection (GUILDENSTERN)

- **Decision**: R13 runs at each landing pass in P63, P64 or P65. It checks ATT HOLD (channel
  31 bit 13 absent) and RODCOUNT ≠ 0.
  - When both hold, STARTP66 sets VDGVERT to HDOTDISP. RODCOMP then adds the pending clicks.
    Steering and redesignation stop.
  - Otherwise RODCOUNT is zeroed (GUILDRET).
  - In P66, R13 only continues P66.
- **Alternatives**: ATT HOLD alone selecting P66 was rejected. The code also requires a click
  (P66NOW?, RODCOUNT).

## ROD law (RODCOMP)

- **Decision**:
  - **Schedule**: the law runs at the guidance pass and again 1 s later (P66VERTA, TWIDDLE 1SEC).
  - **Clicks**: VDGVERT += RODCOUNT·1 ft/s.
  - **Velocity**: V = V_nav + pulses·1 cm/s + g·(t − epoch).
  - **Altitude rate**: HDOT = V·unit(R).
  - **Needed thrust acceleration**: A = ((VDGVERT − HDOT)/TAUROD + |g|) / (XNB·unit(R)).
  - **Lag compensation**: /AFC/ = A + LAG/TAU·(A − a_meas), where a_meas is |Δv|/Δt since the
    last ROD pass.
  - **Limits**: /AFC/ is clamped to [MINFORCE, MAXFORCE]/m.
  - **Throttle**: the command is m·/AFC/.
- **Rationale**: these are the RODCOMP steps. The FWEIGHT throttle bookkeeping is left out.

## RHC rate command

- **Decision**: the commanded rate is WC = 20°/s·(46 + 4|D|)·D/(214·42) per body axis (P, Q, R),
  in ATT HOLD only. The target attitude turns by WC·dt each autopilot cycle.
- **Rationale**: RHCACTIV ("WC = A*(B+|D|)*D"), LINRAT 46, and STIKLOAD (20°/s at 42 counts,
  normal scaling).

## P68 (LANDJUNK)

- **Decision**: V37E68E is accepted in P63–P66.
  - The burn ends and the engine is commanded off.
  - The deadband is 5° (SETMAXDB) and the attitude is held (ZATTEROR).
  - V06N43 flashes (GOFLASH). PRO steadies it, and V34 goes to P00.
- **N43**:
  - R1 latitude and R2 longitude, in degrees XXX.XX: the site's RLS latitude and longitude
    (0.714°, 23.711°), plus the across offset (north) and minus the downrange offset (west),
    both divided by the radius.
  - R3 altitude in nautical miles: |R| − |LAND|.
