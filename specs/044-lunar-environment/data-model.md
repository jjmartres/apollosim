# Data Model: Lunar environment and landing radar

## Moon (`moon`)

| Item | Value / rule |
| --- | --- |
| `MU` | 4.9027780e12 m³/s² |
| `LANDING_SITE_RADIUS` | 1,735,016.74 m (norm of RLS) |
| `gravity(p)` | −μ p/|p|³; zero at the origin |
| `Gravity<M>` | force model: inner derivative + gravity; `advance` forwarded |

## Terrain (`terrain`)

| Field | Rule |
| --- | --- |
| `seed: u64` | fixed at construction |
| `height(down, cross)` | m above the landing-site sphere; exactly 0 within `CLEAR_RADIUS` (200 m) |
| `coordinates(p)` | `Some((down, cross))` for p.x > 0, else `None` |
| `altitude(p)` | |p| − (R + height below p); height 0 where coordinates are `None` |

Crater layers: small (cell 1,000 m, 0–3, r 10–250 m), large (cell 10,000 m, 25%, r 500–3,000 m).

## Landing radar (`radar`)

| Field | Rule |
| --- | --- |
| `antenna: Antenna` | `One` (start) → `Moving { left }` on the position 2 command → `Two` after 5 s |
| `rng: Rng` | own stream |

Reading → `apollosim_agc::io::LandingRadar`:

| Field | Rule |
| --- | --- |
| `altitude` | measured slant range (m), meaningful only if `range_good` |
| `velocity` | measured velocity on antenna X, Y, Z (m/s), meaningful only if `velocity_good` |
| `range_good` | antenna settled, beam hits within 13,411.2 m |
| `velocity_good` | antenna settled, hit within 8,534.4 m, speed ≥ 0.3048 m/s |
| `low_scale` | `range_good` and true slant range < 762 m |
| `position` | `One`, `Two`, or `Neither` while moving |

## Computer interface additions (`apollosim-agc::io`)

| Item | Channel | Default |
| --- | --- | --- |
| `Commands.radar_position2: bool` | 12 bit 13 | false |
| `LandingRadar.position: RadarPosition` | 33 bits 6, 7 | `Neither` |
| `LandingRadar.low_scale: bool` | 33 bit 9 | false |
