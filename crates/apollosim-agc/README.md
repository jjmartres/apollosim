# apollosim-agc

The **Apollo Guidance Computer**: the `Agc` trait — the only interface between the simulator and
the computer (APS-31) — and its implementations, a simplified Lunar Guidance Computer (APS-30)
and a cycle-level emulator running Luminary099 (APS-80).

| | |
| --- | --- |
| Layer | core |
| May depend on | `apollosim-rope` |
| Must never depend on | `apollosim`, `apollosim-tui`, `apollosim-sim`, `ratatui`, `ratatui-*`, `crossterm` |

The rule is enforced in CI by `scripts/check-layering.sh`.

DSKY display model (`dsky`):
- `Display` holds what the Apollo 11 LM DSKY shows:
  - PROG, VERB and NOUN (`Pair`);
  - R1–R3 (`Register`: a sign and five digits, each `Digit` blankable);
  - the 14 status lights (`Light`, in panel order), COMP ACTY, and VERB/NOUN flashing.
- Both computer implementations will write it; the screen reads it.
- `Key` lists the 19 keypad keys. `Key::input()` gives what a press sends: the 5-bit channel-15
  keycode, or `Input::Pro` for PRO, which is a discrete on channel 32.

The `Agc` trait (`lib.rs`):
- The interface every computer implements:
  - `key(Input)`: DSKY keys;
  - `display()`;
  - `step(dt, &Sensors) -> Commands`: one fixed simulation step.
- It is object-safe, so the application holds `&mut dyn Agc`.
- The design and the channel-by-channel signal map are in
  [`docs/adr/0001-agc-trait.md`](../../docs/adr/0001-agc-trait.md).

I/O types (`io`):
- `Sensors`:
  - IMU gimbal angles and accelerometer (PIPA) pulses;
  - the landing radar with its data-good flags;
  - the crew's switches and click counters.
- `Commands`: descent engine on/off, thrust, gimbal trim, RCS jets.
- Each field cites its Luminary099 channel and bit.

Stand-in computer (`mock`):
- `MockAgc` shows the display and returns the commands a test sets, and records every key and
  step.
- `MockAgc::p00()` idles in P00. The application fits it until the simplified computer exists.
