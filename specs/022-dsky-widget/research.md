# Research: DSKY widget

## Flash rate

- **Decision**: a period of 2/3 s, half on and half off (1.5 Hz), from real time.
- **Rationale**:
  - The roadmap asks for about 1.5 Hz, which matches descriptions of the DSKY's flashing VERB/NOUN
    (SRC-04, SRC-23).
  - Real time keeps the rate under time warp and while paused. The blink is screen only, so
    determinism (III) is untouched.

## Clipping

- **Decision**: draw into a scratch buffer of the arrangement's size, seeded from the target
  buffer, then copy back the cells inside the area.
- **Rationale**: the arrangement is made of many sub-widgets placed at fixed offsets. Clipping
  each one is error-prone, and one copy is cheap (59×33 cells).

## Compact arrangement

- **Decision**: lamps (27 wide, a row every 3 cells), the EL display (29 wide, 23 high, with PROG,
  VERB and NOUN in one row) and the keypad (54 wide), side by side in 118×23.
- **Alternatives**: scaling the digits down. Seven-segment glyphs need 4 rows to be legible.
