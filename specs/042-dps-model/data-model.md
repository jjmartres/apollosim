# Data Model: Descent propulsion system model

## Constants (crate-public)

| Name | Value | Source |
| --- | --- | --- |
| RATED_THRUST | 10,500 lbf = 46,706.33 N | SRC-13 p. 7 |
| MIN_THROTTLE | 0.10 | SRC-13 p. 9 |
| MAX_THROTTLEABLE | 0.65 | SRC-13 p. 9 |
| FTP | 0.925 | SRC-13 p. 7 |
| EXHAUST_VELOCITY | 2,955.88868 m/s | SRC-01 |
| MIXTURE_RATIO | 10,690 / 6,724 | SRC-08 p. 9-32 |
| RESPONSE_LAG | 0.2 s | SRC-01 |
| THROTTLE_RATE | 3,200 / 0.0797959872 N/s | SRC-01 |
| LOADED_FUEL / LOADED_OXIDIZER | 6,975 lb / 11,209 lb | SRC-08 p. 9-32 |
| LOW_LEVEL | 5.6 % | SRC-13 p. 6 |
| GAUGE_MAX | 95 % | SRC-13 p. 6 |
| GIMBAL_LIMIT | tan 6° | SRC-13 p. 7; SRC-25 |
| GIMBAL_RATE | 0.2°/s | SRC-25 |

## Dps

| Field | Meaning / rule |
| --- | --- |
| on | latched by ENGINE ON / OFF |
| requests | queue of (due time, target thrust N), delay RESPONSE_LAG |
| target | thrust the throttle moves toward (N): 0 if off, else the mapped request |
| thrust | actual thrust level (N), moves toward target at THROTTLE_RATE |
| gimbal | `Gimbal { roll, pitch }` as tangents, |·| ≤ GIMBAL_LIMIT |
| auto_trim | stand-in trim loop, default on |
| low_level | latched light |
| layout | `MassLayout` body positions (m) of dry, descent, ascent, RCS |
| clock | own elapsed time (µs) for the delay queue |

- Request mapping: r < 0.10 → 0.10; r ≤ 0.65 → r; r > 0.65 → FTP; times RATED_THRUST.
- Starved (fuel ≤ 0 or oxidizer ≤ 0): derivative gives no thrust and no flow.

## Quantities (derived from `State.masses.descent`)

consumed = loaded − descent; fuel = LOADED_FUEL − consumed/(1+MR); oxidizer = LOADED_OXIDIZER −
consumed·MR/(1+MR), both ≥ 0. Tanks: `[fuel/2, fuel/2, ox/2, ox/2]` as percentages of half loads;
gauges capped at 95.
