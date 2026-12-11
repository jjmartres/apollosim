# Research: DSKY keypad input

## Keycodes

- **Decision**: channel-15 codes in octal:
  - 0 = 20; 1–9 = 01–11;
  - VERB = 21, RSET = 22, KEY REL = 31;
  - + = 32, − = 33, ENTR = 34, CLR = 36, NOUN = 37.
  
  PRO sets channel 32 bit 14 instead, so it is `Input::Pro`.
- **Source**: the Block II DSKY keyboard encoding as used by Luminary (SRC-01 PINBALL, KEYRUPT1)
  and the Virtual AGC DSKY documentation (SRC-23).

## `+`/`-` conflict

- **Decision**: they go to the DSKY when the DSKY has the focus, and to the time warp otherwise.
- **Rationale**: the warp keys came first and stay. The focus is already shown (◆) and the footer
  changes with it, so the player can see where `+` goes.
- **Alternatives**: other keys for the warp, which would break muscle memory from APS-11; or
  Shift-modified DSKY sign keys, which are unreliable across terminals.

## No computer yet

- **Decision**: `run` takes a `keypad: FnMut(Input)` receiver. `main` passes a no-op until APS-31
  wires the `Agc`.
- **Rationale**: the delivery path is tested now, and APS-31 only changes the receiver.
