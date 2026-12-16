# Research

- **Timers and scaler** (SRC-31): TIME1/TIME3 on scaler phase 20 (of 40), TIME5 on 0, TIME4 on
  10, TIME6 on odd counts while channel 13 bit 15 is set; LOSCALAR/HISCALAR are the scaler's two
  14-bit halves.
- **Alarms** (SRC-31, from the schematics): the TC trap watches 5 ms windows (only TC/TCF, or
  none; CS, DXCH, TS, XCH and a taken BZF disturb the TC line); the rupt lock 140 ms out of each
  160 ms (always in an interrupt, or never); the night watchman 0.64 s out of each 1.28 s (NEWJOB,
  erasable 67, never accessed). GOJAM: Z = 4000, Q = old Z, requests cleared, channels 5, 6, 10–14,
  34, 35 cleared, channel 33's latches reset.
- **Debugging Luminary with timers**: the DAP idler's first job (1/ACCSET) went astray. A trace
  showed LXCH FBANK losing bank 20: FB, EB, BB and Z were read without sign extension. A review of
  every instruction against SRC-31 then found the other differences listed in the changelog.
- **Not here**: overflowing DV's exact bits, parity, standby, DSKY and spacecraft wiring.
