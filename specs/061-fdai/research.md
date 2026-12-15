# Research: FDAI attitude indicator

## Error needles

- **Decision**: `Commands::needles: [i16; 3]`, error counter counts on P, Q, R (AK, AK1, AK2),
  `round(−error / (42 3/16° / 384))` limited to ±384; set on every other autopilot cycle from the
  DAP's estimated following errors; zero when the DAP is off.
- **Rationale**: SRC-01 `DAPIDLER_PROGRAM.agc`: ALTDSPLY alternates each 100 ms between computing
  the errors and calling NEEDLER; NEEDLFLG = 0 shows the DAP following errors (−PERROR, −QERROR,
  −RERROR: "AK = THETAC − THETA"); 384 bits = 42 3/16°, DACLIMIT 384, full needle deflection
  5 1/16° (46 bits pin the needles).
- **Alternatives**: total attitude errors (NEEDLFLG = 1), not used in the descent autopilot here;
  an angle in radians instead of counts (loses the quantisation the hardware had).

## Rates and scales

- **Decision**: rate needles from the vehicle's body rates; full scale 5°/s or 25°/s.
- **Rationale**: SRC-10 p. 3-20 ("attitude rates displayed are always obtained from CES rate gyro
  assembly"), p. 3-23 (RATE SCALE switch: 25°/s, 5°/s full scale), §2.2.4.6.4 (±25°/s range).
- **Alternatives**: modelling gyro noise or limits: not needed for display.

## Ball

- **Decision**: stable member seen from the vehicle along body +Z, X up, Y right; ball direction
  s = Tᵀ·b with T = X(outer)·Z(middle)·Y(inner) (the sim's convention); two tones split by
  s·X = 0; grid every 30° in the angle about Y and in the elevation from the XZ plane;
  antialiased by pixel distance.
- **Rationale**: SRC-10 p. 3-20: total attitude from the gimbal angles; aircraft-style inside
  view, roll about the viewing axis. Real ball markings not sourced: placeholder.
- **Read-outs**: R = middle, P = inner, Y = outer, 0–359°.

## Layout

- Roll at top, pitch at right, yaw at bottom (both needle kinds), after photographs; gap noted.
