# Research: LGC digital autopilot

## R1 · Axes and jet groups

- **Decision**: P couples +P {7, 15}, −P {3, 11} (two-jet, from the four-jet channel-6 policies
  00125 = 4 7 12 15 and 00252 = 3 8 11 16); +U {5, 14}, −U {6, 13}, +V {1, 10}, −V {2, 9}
  [SRC-01 `P-AXIS_RCS_AUTOPILOT`, `Q_R-AXIS_RCS_AUTOPILOT` ALLJETS].
- **Rationale**: from the jet geometry, the U pair gives angular accelerations (2·α_Q, 2·α_R) and
  the V pair (−2·α_Q, 2·α_R): no cross-coupling between them (ROT-TOUV). A rate change (Δq, Δr)
  needs t_U = (Δq/2α_Q + Δr/2α_R)/2 and t_V = (Δr/2α_R − Δq/2α_Q)/2.
- **Alternatives**: four-jet P (more authority, unneeded for the tests).

## R2 · Accelerations from mass

- **Decision**: one-jet α = π/4·(A·2¹⁶/(m + C·2¹⁶) + B) per axis (INERCONA/B/C descent);
  L,PVT-CG = 8 ft·(…) with A .0410511917, B .155044, C −.025233; ACCDOT = T·L·δ̇·α/TORKJET1,
  T = m·|Δv|/2 s, δ̇ = 0.2°/s, TORKJET1 = 550 ft·lbf [SRC-01 `AOSTASK_AND_AOSJOB`; SRC-25].

## R3 · Estimator

- **Decision**: per axis (P, Q, R), angle/rate/offset-acceleration filter at 100 ms: prediction
  with the jets' commanded Δω and the target's motion, correction by the CDU-derived error with
  fixed gains.
- **Rationale**: the CDUs quantize at 0.011°: differencing alone gives 0.1°/s noise; Luminary also
  predicts with jet knowledge. Gains chosen for stability, documented as a simplification.

## R4 · Control law

- **Decision**: wanted rate = target rate − sign(e)·min(√(α·(|e| − DB/2)), ω_max) outside DB/2
  (inside the deadband the wanted rate is the target rate and the vehicle coasts if the rate
  error is below 0.1°/s); fire for Δω/α, rounded to 20 ms, at most 100 ms.
- **Alternatives**: Luminary's full TJETLAW switching curves (more zones; not needed).

## R5 · Maneuvers

- **Decision**: the target turns about target_x × goal by min(angle, rate·0.1 s) each cycle
  (Rodrigues with deterministic sin/cos); rates 0.5/2/5/10°/s, default 2°/s.

## R6 · Trim (TIMEGMBL) and sign

- **Decision**: every 2 s with thrust, per axis: t = min(|â/ACCDOT|, 2 s); drive + when â > 0
  (positive rotation lowers the acceleration); â lowered by the expected change.
- **Rationale**: AOSTASK "POSITIVE ROTATION, NEGATIVE Q(R)ACCDOT"; positive bell rotation about Y
  tilts the thrust to −Z: the simulation is corrected (its pitch tilted to +Z).

## R7 · Mass (MASSMON)

- **Decision**: m ← m − m·|Δv|/VE each navigation cycle, VE = 2,955.88868 m/s (DPSVEX); set by
  the crew's N47 (an API here).
