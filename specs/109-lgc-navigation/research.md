# Research: LGC navigation

## R1 · Average-G (CALCRVG)

- **Decision**: r₁ = r₀ + Δt·(v₀ + (Δv + g₀Δt)/2); g₁ = g(r₁); v₁ = v₀ + Δv + Δt·(g₀ + g₁)/2;
  g₁ kept as the next cycle's g₀.
- **Rationale**: CALCRVG pushes (DELV + GDT)/2, adds VN, scales by PGUIDE and adds RN; CALCGRAV
  gives GDT1/2; VN1 = VN + DELV + GDT/2 + GDT1/2 [SRC-01 `SERVICER.agc`].

## R2 · Lunar gravity (CALCGRAV)

- **Decision**: g(r) = −μ r/|r|³, μ = 4.902778e12 m³/s²; zero at the origin.
- **Rationale**: CALCGRAV branches past the oblateness term when RTX2 says lunar; −MUDT1 =
  −9.8055560e10 = μ × 200 cs in m³/cs² [SRC-01 `CONTROLLED_CONSTANTS.agc`]. The same μ as the
  simulation (APS-44).

## R3 · Cycle timing

- **Decision**: a cycle each time the clock reaches epoch + 2 s, Δt = 2 s; the epoch advances by
  2 s. Pulses summed per step; with no state vector they are discarded.
- **Rationale**: READACCS reschedules itself every 2 s ("2SECS") [SRC-01 `SERVICER.agc`]. With
  20 ms steps the cycle falls exactly on a step.
- **Alternatives**: Δt from measured time (PGUIDE); equal to 2 s here, since steps are exact.

## R4 · Body-to-stable-member matrix

- **Decision**: T = X(outer)·Z(middle)·Y(inner) (passive), NB→SM = Tᵀ; the columns of the
  result are the body axes in stable-member axes.
- **Rationale**: the inverse of AX*SR*T's SM→NB order (Y Z X), as `*NBSM*` [SRC-01
  `POWERED_FLIGHT_SUBROUTINES.agc`]; the same convention as APS-108's `gimbal_angles`.

## R5 · Deterministic sine and cosine

- **Decision**: Cephes `sin`/`cos`: reduction by π/4 in three parts (DP1, DP2, DP3), octant
  selection, degree-6 polynomials.
- **Rationale**: exactly rounded operations only; accurate to about one ulp for the angles used.
- **Alternatives**: platform libm (rejected, not bit-identical).
