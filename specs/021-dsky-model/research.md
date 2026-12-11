# Research: DSKY display model

## Digit representation

- **Decision**: `Digit(Option<u8>)`, with a checked constructor. A blank digit is `None`.
- **Rationale**: the real display drives each digit's segments separately, so it can blank any
  digit (channel 10 relay words). An `Option` makes blank explicit, and the checked constructor
  keeps values in 0–9.
- **Alternatives**: a `char`. It allows invalid states.

## Lights

- **Decision**: `enum Light` with 14 variants in panel order (column by column). The two
  unlabelled positions are `Spare1` and `Spare2`, with an empty label.
- **Rationale**: the Apollo 11 LM DSKY has 14 lamp positions, two of them unused (later LMs used
  them for PRIO DISP and NO DAP). Keeping them makes the panel layout data-driven.
- **Storage**: `[bool; 14]` indexed by the enum.

## Text form

- **Decision**: `Pair::text()` returns two characters and `Register::text()` six, with a space
  for a blank. This is what the existing `Register` widget expects.
