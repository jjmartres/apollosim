# Data Model: P64 approach and LPD redesignation

## Landing (additions)

| Field | Type | Rule |
| --- | --- | --- |
| site | [f64; 3] | LAND, starts at the nominal site, moved by REDESIG, |LAND| kept |
| phase | Braking / Approach / Vertical | Vertical (P65) after approach TTF > −12 s |
| window | Option<[f64; 3]> | EXBRAK / EXNORM vector; none in P65 |

## Burn (additions)

| Field | Type | Rule |
| --- | --- | --- |
| redesignation | bool | REDFLAG: set by PRO at V06N64, cleared when TREDES is 0 |
| increments | (f64, f64) | AZ, EL pending, rad |
| position2 | bool | LR position 2 commanded |

## Dap (additions)

| Field | Type | Rule |
| --- | --- | --- |
| window | Option<[f64; 3]> | body Z turned toward it about the thrust axis, AUTO only |
