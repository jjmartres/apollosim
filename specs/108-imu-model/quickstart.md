# Quickstart: Inertial measurement unit model

```sh
cargo test -p apollosim-agc trig   # arctangent against the platform within 1e-15
cargo test -p apollosim-sim imu    # gimbal round trip, pulses, carried fractions
cargo test -p apollosim-sim simulation  # IMU data reach the computer, pinned bits
cargo test && scripts/screenshots.sh    # nothing else changes
```
