# ADR 0001 · The `Agc` trait: one interface to the guidance computer

- **Status**: Accepted (2026-12-13)
- **Story**: APS-31 (epic APS-30)
- **Spec**: [`specs/031-agc-trait/`](../../specs/031-agc-trait/spec.md)

## Context

apollosim will fit two guidance computers:

- a simplified Lunar Guidance Computer written in Rust (APS-30, v0.2);
- later, a cycle-level emulator running the Luminary099 rope (APS-80, v1.0).

The constitution (principle II) makes the `Agc` trait the only interface between the computer and
the rest of the system. Both computers must be interchangeable without changes elsewhere.

The real LGC talked to the LM through I/O channels and counter cells, documented in Luminary099
`INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc` (pages 54–60, SRC-01):

- the DSKY keyboard raised KEYRUPT1 with a 5-bit keycode on channel 15;
- PRO was channel 32 bit 14;
- the display was latching relays driven through channel 10 and a few channel 11 bits;
- the IMU gimbal angles and accelerometer pulses came in through counters;
- the landing radar was read through a radar matrix (channel 13), with data-good flags on
  channel 33;
- the crew's switches were bits of channels 16, 30 and 31;
- the engine, trim and RCS jet commands were bits of channels 5, 6, 11 and 12, plus the thrust
  counter.

## Decision

### The trait

```text
trait Agc {
    fn key(&mut self, input: dsky::Input);           // channel 15 keycode, or PRO
    fn display(&self) -> &dsky::Display;             // the APS-21 display model
    fn step(&mut self, dt: Duration, sensors: &io::Sensors) -> io::Commands;
}
```

- **Object-safe**: the application holds `&mut dyn Agc`, and a CLI option will be able to choose
  the computer at run time.
- **Keys**: delivered at once, even while paused, as KEYRUPT1 was. They are not queued until the
  next step.
- **Display**: readable at any time, like relay state.
- **Steps**: always the fixed simulation step (20 ms). A stall is caught up with several calls,
  never one long step.

### Units versus counts

- **Physical units** where the LGC read scaled counters whose scaling is an internal detail:
  - gimbal angles in radians;
  - radar altitude in m and velocity in m/s.
- **Hardware counts** where the hardware delivered pulses or bits:
  - PIPA pulses per axis, accumulated over the step. One LM pulse is 1 cm/s (`SERVICER.agc`:
    "ABDELV = CM/SEC*2(-14)");
  - rate-of-descent and hand-controller clicks;
  - keycodes.
- **Logic**: signals use positive logic. The program sensed channels 30–33 inverted; the emulator
  inverts them back.

### Signal map

| Interface field | LGC channel and bit |
| --- | --- |
| `Sensors.imu.cdu` | IMU CDU counters |
| `Sensors.imu.pipa` | PIPA counters (1 cm/s per pulse) |
| `Sensors.radar.altitude`, `.velocity` | radar matrix, channel 13 bits 1–4 |
| `Sensors.radar.range_good` | channel 33 bit 5, LR RANGE DATA GOOD |
| `Sensors.radar.velocity_good` | channel 33 bit 8, LR VEL DATA GOOD |
| `Sensors.radar.position` | channel 33 bits 6 (LR POS1), 7 (LR POS2); added by APS-44 |
| `Sensors.radar.low_scale` | channel 33 bit 9, LR RANGE LOW SCALE; added by APS-44 |
| `Sensors.crew.abort` | channel 30 bit 1, ABORT WITH DESCENT STAGE |
| `Sensors.crew.engine_armed` | channel 30 bit 3 |
| `Sensors.crew.abort_stage` | channel 30 bit 4, ABORT WITH ASCENT ENGINE STAGE |
| `Sensors.crew.auto_throttle` | channel 30 bit 5 |
| `Sensors.crew.lgc_in_control` | channel 30 bit 10 |
| `Sensors.crew.mode_control` | channel 31 bits 13 (ATT HOLD), 14 (AUTO) |
| `Sensors.crew.rod_clicks` | channel 16 bits 6 (DESCENT+), 7 (DESCENT−) |
| `Sensors.crew.rhc_clicks` | channel 31 bits 1–6 (pitch/LPD elevation, yaw, roll/LPD azimuth) |
| `key(Input::Keycode)` | channel 15 bits 1–5 |
| `key(Input::Pro)` | channel 32 bit 14 |
| `Commands.engine` | channel 11 bits 13 (ENGINE ON), 14 (ENGINE OFF) |
| `Commands.thrust` | thrust drive, channel 14 bit 4 (integrated) |
| `Commands.trim` | channel 12 bits 9–12 (−pitch, +pitch, −roll, +roll) |
| `Commands.jets` | channels 5 (PYJETS) and 6 (ROLLJETS) |
| `Commands.radar_position2` | channel 12 bit 13, LR POSITION 2 COMMAND; added by APS-44 |
| `display()` | channel 10 relay rows, channel 11 bits 2, 5, 6, 7 |

### Simplifications

Each is stated in the doc comments too.

- **Thrust**: given as a fraction of rated thrust, 0 to 1. The LGC sent thrust increments; this is
  their integral.
- **Jets**: numbered 1–16, bit n−1 = jet n. The emulator maps them onto the quad-specific
  channel 5/6 bits.
- **Contradictions**: `Engine` and `Trim` are enums, so "on and off" or "+ and −" cannot be
  expressed; neither can "position 1 and position 2" (`RadarPosition`).

### Not in the interface yet

These are deliberately left out, to be added by the story that needs them:

- the rendezvous radar (APS-32's cycle-stealing scenario will add its counter load);
- the AGS;
- uplink and downlink;
- the crosspointer and tape-meter outputs (channel 14 bits 2–3);
- IMU coarse alignment and gyro torquing (channels 12 and 14);
- the hand controller's proportional angles (channel 13 bits 8–9);
- the thrust/translation controller.

### The stand-in

`apollosim_agc::mock::MockAgc` shows the display and returns the commands set by a test. It
records every key and every step (`log`). `MockAgc::p00()` shows PROG 00 without logging. The
application fits it until the simplified computer exists.

## Consequences

- **Tests**: the TUI and the simulation are tested against `MockAgc`, independently of any real
  computer.
- **Simplified computer**: APS-32 to APS-36 implement `Agc` and are fitted in `main` in place of
  the stand-in. Nothing else changes.
- **Emulator**: APS-80 maps this interface onto channels and counters, converting units into
  counter scaling and adding the inversions of channels 30–33.
- **Growing the interface**: adding a signal adds a field with a default. Existing
  implementations keep compiling: struct literals use `..Default::default()`, and fields are read,
  never matched exhaustively.
- **Cost**: one virtual call per 20 ms step, negligible.
