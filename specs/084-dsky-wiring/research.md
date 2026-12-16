# Research

- **Relay words** (channel 10): bits 15–12 the row; rows 11, 10 and 9 are PROG, VERB and NOUN;
  rows 8–1 hold R1–R3 two digits at a time, bit 11 being the + sign (rows 7, 5, 2) or − sign
  (rows 6, 4, 1); row 12 the lamps PRIO DISP, NO DAP, VEL, NO ATT, ALT, GIMBAL LOCK, TRACKER,
  PROG (bits 1–6, 8, 9). Digit codes (decimal): 21, 3, 25, 27, 15, 30, 28, 19, 29, 31 for 0–9.
- **Lights**: channel 11 bits 2 COMP ACTY, 3 UPLINK ACTY, 4 TEMP (or channel 30 bit 15), 5 KEY
  REL, 6 VERB/NOUN flash, 7 OPR ERR; channel 13 bit 10 tests the lamps (RESTART, STBY); RESTART
  follows the GOJAM latch, put out by RSET or channel 11 bit 10.
- **Cold start**: with erasable memory cleared, Luminary099 raises alarm 1107 (phase table
  failure), as on the Virtual AGC.
