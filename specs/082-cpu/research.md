# Research

- **Reference**: the Virtual AGC assembly language manual (SRC-04).
  - Registers: A and Q are 16 bits; L is 15 since the 2016 correction.
  - Overflow correction and sign extension.
  - Each instruction's notes and timing, and DV's table of examples.
- **B register**: modelling the next instruction already fetched makes these match the hardware:
  - TC Q returns (the target is read before Q changes);
  - INDEX;
  - BRUPT.
- **Not here**: counters (PINC, DINC…), cycle stealing, GOJAM sources (parity, TC trap, night
  watchman, rupt lock), and I/O side effects. They come in APS-83 and APS-84.
