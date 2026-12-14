# Data Model: LGC digital autopilot

## Dap

| Field | Type | Rule |
| --- | --- | --- |
| deadband | f64 | rad: 0.3°, 1° or 5° |
| rate | f64 | rad/s: 0.5, 2, 5 or 10°/s |
| target | Matrix | body-to-SM wanted now; follows the vehicle at OFF |
| goal | Option<[f64; 3]> | unit thrust direction, SM; AUTO only |
| estimates | [Axis; 3] | angle, rate, offset acceleration per P, Q, R |
| burns | [i32; 3] | signed 20 ms steps left for P, U, V |
| trims | [i32; 2] | signed 20 ms steps left for pitch, roll drives |

## Navigation (additions)

| Field | Type | Rule |
| --- | --- | --- |
| mass | f64 | kg; 0 = unknown (no autopilot) |
| delta_v | f64 | |Δv| of the last cycle, m/s |
