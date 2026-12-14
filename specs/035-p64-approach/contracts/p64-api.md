# Contract: P64

- DSKY: V06N64 flashing at P64 start; PRO enables redesignation; N64 R1 TREDES/LPD angle,
  R2 altitude rate, R3 altitude; PROG 65 and V06N60 at low gate.
- Sensors: `crew.rhc_clicks` pitch and roll per step move the site (AUTO, after PRO, TREDES > 0).
- Commands: `radar_position2` from braking TTF −68 s on.
- `Dap::point_window(direction, window)`; `Landing.site`.
