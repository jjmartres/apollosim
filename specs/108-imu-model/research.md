# Research: Inertial measurement unit model

## R1 · Gimbal angle extraction

- **Decision**: with T the SM→NB matrix whose rows are the body axes in stable-member (simulation)
  coordinates, T = Ax(outer)·Az(middle)·Ay(inner) (passive rotations), so
  middle = atan2(T₀₁, √(T₀₀² + T₀₂²)), inner = atan2(−T₀₂, T₀₀), outer = atan2(−T₂₁, T₁₁).
  Body axes come from rotating X, Y, Z by the attitude quaternion.
- **Rationale**: AX*SR*T applies the rotations "in the order Y Z X" for SM to NB [SRC-01
  POWERED_FLIGHT_SUBROUTINES]; expanding the product gives the elements above. Tests check the
  round trip against matrices built with the platform's trigonometry.
- **Alternatives**: quaternion-to-Euler formulas (same result, harder to tie to the source).

## R2 · Deterministic arctangent

- **Decision**: Cephes `atan` (range reduction at tan 3π/8 and 0.66, rational P/Q of degree 4/5,
  MOREBITS correction), `atan2` by quadrant, `asin(x) = atan2(x, √(1−x²))`.
- **Rationale**: only +, −, ×, ÷ and √; double precision accuracy; bit-identical everywhere.
- **Alternatives**: `f64::atan2` (libm differs across platforms: rejected); CORDIC (slower).

## R3 · CDU quantization

- **Decision**: one count = 2π/2¹⁵ rad; angle = round(θ / count) × count, wrapped into (−π, π].
- **Rationale**: 15-bit two's-complement CDU counters [SRC-01; SRC-11 §2.1].

## R4 · PIPA pulses

- **Decision**: Δv_sensed = (v₁ − v₀) − h·(g₀ + g₁)/2 with g from `Model::gravity`; the
  accumulator adds Δv/0.01 per axis, emits floor(acc) pulses and keeps acc − floor(acc).
- **Rationale**: the trapezoid error over 20 ms is about 10⁻¹⁰ m/s, far below a pulse; `floor`
  keeps the carried fraction in [0, 1) and negative accelerations give negative pulses.
- **Alternatives**: integrate the specific force as an extra state (exact, but changes the state
  and the golden run).

## R5 · Stable member

- **Decision**: aligned with the simulation frame (landing REFSMMAT), so PIPA axes are the
  simulation axes and no REFSMMAT matrix is needed yet.
