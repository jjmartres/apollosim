# Data Model: P66 rate-of-descent and P68 landing confirmation

## Crew (addition)

| Field | Type | Rule |
| --- | --- | --- |
| rhc | Deflection {pitch, yaw, roll: i32} | counts, ±42 full deflection, 0 in detent |

## Burn (additions)

| Field | Type | Rule |
| --- | --- | --- |
| rod_clicks | i32 | RODCOUNT: summed between passes, zeroed by R13 outside P66 |
| vdgvert | f64 | the commanded altitude rate, m/s, set at P66 entry |
| rod_next | Duration | the next ROD pass, every 1 s |
| rod_pulses | [i64; 3] | accelerometer pulses since the last ROD pass |

## Landing (addition)

| Field | Type | Rule |
| --- | --- | --- |
| phase | adds Rod (P66) | entered only by R13 |
