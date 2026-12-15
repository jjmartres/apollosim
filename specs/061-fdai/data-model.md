# Data model: FDAI attitude indicator

## Commands.needles (agc)

- `[i16; 3]`: P, Q, R error counter counts, −384..=384; 1 count = 42.1875°/384.

## FdaiReading (tui)

- `cdu: Cdu`: gimbal angles, rad.
- `rates: [f64; 3]`: body rates about X, Y, Z, rad/s.
- `needles: [i16; 3]`: as above.
- `scale: RateScale`: `Fine` (5°/s) or `Coarse` (25°/s).

## Deflections

- Error: counts / 46.08 (5 1/16°), clamped to ±1.
- Rate: rate / full scale, clamped to ±1.
- Mapping: roll = Z/R, pitch = Y/Q, yaw = X/P.
