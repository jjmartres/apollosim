# Contract: P63

- DSKY: `V37E63E` selects P63 (OPR ERR without state vector or mass); V99N62 PRO = go;
  V34 = terminate to P00; PROG 64 at high gate. N61, N62, N63, N68 readable with V06/V16.
- `Lgc::step` commands: `engine` On at ignition, Off on termination; `thrust` 0.1 then 1.0
  (FTP) from TIG+26 s, FCOMP/rated when throttleable; `jets` DAP jets OR ullage jets 2, 6, 10, 14;
  the DAP is pointed along the burn direction / AFC.
- `Lgc::landing()` read-only view (phase, ttf, afc, tig) for tests.
