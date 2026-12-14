# Data Model: Inertial measurement unit model

## Imu

| Field | Type | Rule |
| --- | --- | --- |
| fraction | [f64; 3] | pulse fraction carried per axis, in [0, 1) |

## IMU reading (`apollosim_agc::io::Imu`, unchanged)

| Field | Type | Rule |
| --- | --- | --- |
| cdu.outer, cdu.inner, cdu.middle | f64 | radians, multiples of `CDU_COUNT`, in (−π, π] |
| pipa | [i32; 3] | whole 1 cm/s pulses over the step, stable-member axes |
