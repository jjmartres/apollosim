# Research

- **Self-check** (SRC-01 `AGC_BLOCK_TWO_SELF_CHECK.agc`): runs in the idle loop; SMODE (N27)
  chooses the checks: ±4 erasable memory, ±5 fixed memory, ±1–3, 6, 7, 10 both. On an error it
  sets alarm 01102; V05N08 R3 counts errors since the last fresh start. A full pass over erasable
  and fixed memory takes about 64 s on the emulator, measured by when a corrupted word in bank 37
  is caught.
- **SHOW-BANKSUM** (V91, then V33 for each bank): R1 the bank sum (± the bank number), R2 the bank
  number, R3 the bugger word.
- **Validation suite** (Virtual AGC `Validation/`): AGC source only. It needs yaYUL to assemble,
  so it is not used.
- **Reference traces**: comparing with yaAGC means compiling and running it. That was not allowed
  in this session's sandbox, so it is left for the maintainer to approve. APS-83's review of every
  instruction against the yaAGC engine source covers the same ground statically.
