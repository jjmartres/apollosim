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

The `Agc` trait comes with APS-31.
