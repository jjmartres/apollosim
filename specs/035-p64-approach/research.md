# Research: P64 approach and LPD redesignation

## TREDES

- **Decision**: TREDES = clamp(−TTF − 34 s, 0, 99), whole seconds.
- **Rationale**: TDISPSET: (TCGFAPPR + TTF/8)·TREDESCL (−0.08 at the TTF scale is −1 per second),
  −103, then saturations to ≤ 99 and ≥ 0: "TREDES BECOMES ZERO TWO PASSES BEFORE TCGFAPPR".

## LPD angle

- **Decision**: LOOKANGL = round(asin(unit(R − LAND)·XNB) in degrees) (+1/2° then truncated).
- **Rationale**: RGVGCALC.

## Redesignation

- **Decision**: u = unit(LAND − R); d = u + AZ·YNB − EL·(u × YNB); if d_vertical > −0.02 then
  d_vertical = −0.02 (vertical = component along unit(LAND)); LAND' = |LAND|·unit(R + d·(LAND −
  R)_v/d_v). Clicks: +roll → AZ += 2°, −roll → −2°; −pitch → EL += 0.5°, +pitch → −0.5°; only in
  AUTO, with REDFLAG set and TREDES > 0; applied at the next pass.
- **Rationale**: REDESIG, COUNT'EM, AZEACH .03491, ELEACH .00873, DEPRCRIT −.02. The stable X
  axis is the site's vertical at landing alignment; here the vertical is taken along unit(LAND)
  (the same direction).

## Window vector

- **Decision**: braking: unit(R); approach: a·CG_Z + b·unit(LAND − R) with
  PROJ = (XNB × unit(LAND − R))·CG_Y, a = max(sin 25° − PROJ, 0), b = max(PROJ − sin 15°, 0);
  P65: none (window free). The autopilot turns its target about the thrust axis so that body Z is
  as close as possible to the window vector, at the maneuver rate.
- **Rationale**: EXBRAK, EXNORM, FINDCDUW.

## P64 entry, HIGATASK, reasonableness

- **Decision**: approach TTF starts at braking TTF + DELTTFAP (−110 s); LR position 2 commanded
  from braking TTF > −68 s; with the antenna between positions, no radar data; after high gate
  updates are rejected when |ΔH| > 60.96 m + H/8.
- **Rationale**: STARTP64, HIGATASK ("APPROXIMATELY 6 SECS PRIOR TO HIGATE"), POSUPDAT DELQFIX.

## P65

- **Decision**: ACG = (V2FG − VG)/TAUVERT, V2FG = (−3 ft/s, 0, 0), TAUVERT 10 s; AFC = ACG − g
  with the same limit; frame frozen; throttle control as before; V06N60.
- **Rationale**: VERTGUID / P65VERT, AFTRGUID STEER? for the vertical phase.
