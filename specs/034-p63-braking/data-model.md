# Data Model: P63 braking phase guidance

## Landing (guidance state)

| Field | Type | Rule |
| --- | --- | --- |
| phase | Braking / Approach | switches at TTF > −TENDBRAK (62 s) |
| ttf | f64 | s, negative |
| frame | Matrix | CG rows X, Y, Z; frozen near the end of a phase |
| afc | [f64; 3] | commanded thrust acceleration, stable member |
| ftp | bool | throttle at FTP (hysteresis) |
| thrust | f64 | command, fraction of rated |

## Ignition (BURNBABY)

| Field | Type | Rule |
| --- | --- | --- |
| tig | Duration | computed by IGNALG |
| go | bool | crew pressed PRO at V99 |
| lit | Option<Duration> | ignition time |
| stage | enum | Countdown, V99, Burning |

## Guidance display additions

time_from_ignition (N61/N62 R2), crossrange (N61 R3), delta_v_total (N62 R3).
