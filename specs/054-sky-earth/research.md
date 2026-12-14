# Research: Sky, Earth and lighting

## Ephemeris

- Decision: port LSPOS [SRC-01 LUNAR_AND_SOLAR_EPHEMERIDES_SUBROUTINES; constants KONMAT, RATESP,
  VAL67 in CONTROLLED_CONSTANTS, "1969 - 1970"]: angles in revolutions, T in days from midnight
  1 July 1969 = TEPHEM [SRC-26, 134472000 cs] + mission time.
  - LOM = LOMO + LOMR·T − (AMOD sin 2π(T/27.5545 + AARG) + BMOD sin 2π(T/32 + BARG))
  - LOS = LOSO + LOSR·T − CMOD sin 2π(T/365.24 + CARG); LON = LONO + LONR·T
  - Moon = UNIT(KONMAT·(cos LOM, sin LOM, sin(LOM − LON))); Sun = UNIT(KONMAT·(cos LOS, sin LOS, 0)).
- Decision: port MOONMX [SRC-01 PLANETARY_INERTIAL_ORIENTATION]: X = X0 + Ẋ·(t + TEPHEM) for B,
  F, NODI; A = (cos N, cos B sin N, sin B sin N), B' = (−sin N, cos B cos N, sin B cos N),
  C = (0, −sin B, cos B); rows M2 = B' sin I + C cos I, D = B' cos I − C sin I,
  M1 = A sin F − D cos F, M0 = −(A cos F + D sin F); Moon-fixed = M · reference.
- Check (prototype): Sun 10.9° at touchdown, 14.3° at 109:24 (SRC-08: 11.1° derived, 14.5–16°).
- Left out: libration vector 504LM (the pad load's scan is illegible there; tenths of a milliradian);
  the Sun's parallax (0.15°, the computer's unit vector is used as is).

## Earth

- Decision: Earth = −Moon · REMDIST (384 402 km) − site; radius RSUBE 6 378 166 m [SRC-01];
  phase = (1 + Sun·Moon)/2 (Earth's lit fraction seen from the Moon).
- Result: 58.7° high, azimuth 272°, 67% lit at touchdown; windows-up braking puts it about 31°
  below the window's Z axis, inside the outline (SRC-06, Aldrin at 102:3x).

## Stars

- Decision: the 37 AGC navigation-star unit vectors [SRC-01 CONTROLLED_CONSTANTS, STAR 1–37], in
  the basic reference system, turned to the site frame; single glow pixels, only when no ground
  pixel is in view (the eye adapts to the sunlit surface).
