# Research: Lunar environment and landing radar

## R1. Gravitational parameter and landing site

- **Decision**: μ = 4.9027780 × 10¹² m³/s² (MUM, 4.9027780 E8 m³/cs² [SRC-01 CONTROLLED_CONSTANTS]);
  landing-site radius = |RLS| = 1,735,016.74 m with RLS = (1588471.994, 697547.4954, 21616.9998) m
  [SRC-26 table LM5/4.5.1-1, addresses 2022–2027].
- **Rationale**: the values the flight computer itself used, so the simulated world and the
  computer agree.
- **Alternatives**: IAU mean radius 1,737.4 km (would put the site 2.4 km below the reference).

## R2. Frame and Moon rotation

- **Decision**: Moon-centred, non-rotating; X through the landing site, Z downrange, Y cross-range.
- **Rationale**: the LGC's landing-site frame convention; rotation would need trigonometry of a
  growing angle (forbidden by the determinism rule) for a few-km effect over the descent.
- **Alternatives**: rotating Moon with polynomial sine/cosine of small angles (deferred).

## R3. Terrain

- **Decision**: height above the landing-site sphere as a function of tangent-plane coordinates
  (down = R·p.z/p.x, cross = R·p.y/p.x; zero for p.x ≤ 0). Two crater layers, each crater
  generated per cell from a generator seeded by mixing (seed, layer, cell indices):
  - small: 1 km cells, 0–3 craters, radius 10–250 m;
  - large: 10 km cells, a crater in one cell out of four, radius 500–3,000 m.
  Radius drawn as r = rmin / (1 − u(1 − rmin/rmax)) (density ∝ 1/r², no `powf`). Profile, with
  d = distance/r: bowl D(d² − 1) + H for d < 1, rim H(1 − 2(d − 1))² for 1 ≤ d < 1.5, D = 0.4r,
  H = 0.08r (depth/diameter 0.16 below the surroundings, fresh-crater-like). The rim reach
  (1.5 rmax) stays within a cell, so a 3 × 3 neighbourhood suffices. Craters whose reach touches
  the 200 m clear disc are skipped, so the disc is exactly flat and the field continuous.
- **Rationale**: pure, seedable, exact operations only, cheap, shareable with the renderer.
- **Alternatives**: LROC DTM [SRC-24] (later fidelity upgrade: data size and licence handling);
  noise functions with trigonometric hashing (non-portable).

## R4. Radar geometry

- **Decision**: antenna-to-body transform A = Rx(α)·Ry(β) with the AGC's passive matrices
  (SM-to-NB order Y, Z, X with Z = 0 [SRC-01 SERVICER SETPOS, POWERED_FLIGHT_SUBROUTINES]).
  Precomputed (navigation base = body axes):
  - position 1: beam (−0.71532, −0.07160, −0.69512), 44.3° off −X; axes X (0.91390, 0.04160,
    0.40381), Y (0, 0.99474, −0.10247), Z (−0.40594, 0.09365, 0.90909);
  - position 2: beam (−0.93711, −0.03540, −0.34725), 20.4° off −X; axes X (0.99999963, 0.0000867,
    0.00085080), Y (0, 0.99484, −0.10141), Z (−0.00085521, 0.10141, 0.99484).
  Constants stored to full precision, checked against `sin`/`cos` in tests (tests may use them).
- **Rationale**: the computer derives its beam vectors the same way, so a later radar update in
  P63 is consistent.

## R5. Slant range search

- **Decision**: march along the beam: f(t) = altitude above terrain of p + t·b; step max(f/2, 0.5 m)
  up to the 44,000 ft limit (13,411.2 m) and 1,000 iterations; on a sign change, bisect 40 times.
- **Rationale**: terrain slopes stay below 1, so half the vertical clearance never jumps through a
  surface steeper than the beam; bounded cost.

## R6. Limits and noise

- **Decision**: range good if hit within 13,411.2 m (44,000 ft); velocity good if hit within
  8,534.4 m (28,000 ft) and speed ≥ 0.3048 m/s; low scale if range good and slant range < 762 m
  (2,500 ft); nothing good while the antenna moves. Noise σ: range 1% + 1.5 m; each axis velocity
  1% + 0.15 m/s. Normal draws by Irwin–Hall (sum of 12 uniforms − 6).
- **Rationale**: acquisition at those slant ranges on Apollo 11 [SRC-08 §9.11]; accuracy figures a
  documented gap. Irwin–Hall needs only additions.
- **Alternatives**: Box–Muller (needs `ln`, `cos`: non-portable).

## R7. Random stream

- **Decision**: the radar draws from its own generator, seeded from the simulation seed through a
  fixed stream constant.
- **Rationale**: adding a sensor must not change other draws: the APS-41 golden run keeps its
  pinned bits; future sensors get their own streams.

## R8. Antenna transit

- **Decision**: 5 s from the position 2 command; once there, stays (no command back to 1).
- **Rationale**: P64 at 102:41:32, position 2 at 102:41:37 [SRC-08 table 5-I].
