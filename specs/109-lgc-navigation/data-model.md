# Data Model: LGC navigation

## StateVector

| Field | Type | Rule |
| --- | --- | --- |
| position | [f64; 3] | m, stable-member axes |
| velocity | [f64; 3] | m/s, stable-member axes |
| epoch | Duration | computer clock at which the vector holds |

## Navigation

| Field | Type | Rule |
| --- | --- | --- |
| state | Option<StateVector> | none until loaded |
| gravity | [f64; 3] | g at the state's position, recomputed on load and each cycle |
| pulses | [i64; 3] | summed since the last cycle; zero with no state |
| attitude | [[f64; 3]; 3] | body-to-stable-member, refreshed every step |
