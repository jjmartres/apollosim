# Data Model: Agc trait and I/O contract

Every type is plain data: `Clone`, `Copy` where possible, `Debug`, `PartialEq` and `Default`.
Source of the channel bits: Luminary099 `INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc`, pp. 54–60
(SRC-01).

## Sensors (one step's inputs)

| Field | Type | Meaning | Source |
| --- | --- | --- | --- |
| `imu.cdu.outer`, `.inner`, `.middle` | f64, rad | IMU gimbal angles | CDU counters (channel 14 bits 11–15 drive them) |
| `imu.pipa` | [i32; 3] | Accelerometer pulses on X, Y, Z since the previous step; 1 pulse = 1 cm/s | SERVICER.agc "ABDELV = CM/SEC*2(-14)" |
| `radar.altitude` | f64, m | Landing radar slant altitude | radar read via channel 13 bits 1–4 |
| `radar.velocity` | [f64; 3], m/s | Velocity on the antenna axes | ″ |
| `radar.range_good` | bool | LR RANGE DATA GOOD | channel 33 bit 5 |
| `radar.velocity_good` | bool | LR VEL DATA GOOD | channel 33 bit 8 |
| `crew.abort` | bool | ABORT WITH DESCENT STAGE | channel 30 bit 1 |
| `crew.abort_stage` | bool | ABORT WITH ASCENT ENGINE STAGE | channel 30 bit 4 |
| `crew.engine_armed` | bool | ENGINE ARMED | channel 30 bit 3 |
| `crew.auto_throttle` | bool | AUTO THROTTLE | channel 30 bit 5 |
| `crew.lgc_in_control` | bool | LM computer (not AGS) has control | channel 30 bit 10 |
| `crew.mode_control` | `ModeControl { Off, AttitudeHold, Auto }` | Mode control switch | channel 31 bits 13, 14 |
| `crew.rod_clicks` | i32 | ROD switch clicks, + = DESCENT+ (slower descent) | channel 16 bits 6, 7 |
| `crew.rhc_clicks` | `Clicks { pitch, yaw, roll: i32 }` | Minimum-impulse clicks; pitch is also LPD elevation and roll LPD azimuth | channel 31 bits 1–6 |

The channel 30–33 bits are inverted as sensed by the program. The interface uses positive logic
(`true` = signal present); the emulator inverts them.

**Default (neutral)**: all zero, false and `Off`.

## Commands (one step's outputs)

| Field | Type | Meaning | Source |
| --- | --- | --- | --- |
| `engine` | `Engine { NoCommand, On, Off }` | Descent engine on/off | channel 11 bits 13, 14 |
| `thrust` | f64, 0–1 | Commanded thrust, fraction of rated | thrust drive, channel 14 bit 4 (integrated) |
| `trim.pitch`, `trim.roll` | `Trim { Minus, Hold, Plus }` | Gimbal trim drive | channel 12 bits 9–10, 11–12 |
| `jets` | `Jets(u16)` | RCS jets 1–16 firing; bit n−1 = jet n | channels 5, 6 |

**Default**: `NoCommand`, 0.0, `Hold`, no jets.

**`Jets` methods**:

- `Jets::NONE`;
- `with(n)` (n in 1..=16; anything else is ignored);
- `fires(n) -> bool`;
- `count()`.

## MockAgc

| Field | Type | Meaning |
| --- | --- | --- |
| `display` | `Display` | What it shows |
| `commands` | `Commands` | What each step returns |
| `log` | bool | Whether keys and steps are recorded (`default()`: true) |
| `keys` | `Vec<Input>` | Keys received, in order |
| `steps` | `Vec<Step { dt, sensors }>` | Steps received, in order |

**Constructor**: `MockAgc::p00()` shows PROG 00, the idle program, with `log` false.
