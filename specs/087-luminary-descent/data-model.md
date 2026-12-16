# Data model

- **Descent** (agc): position (m), velocity (m/s), GET of the state (s), mass (kg), landing
  time (s).
- **Luminary** (agc): the `Computer`, and whether the landing site has been set since P63
  started.
- **ComputerChoice** (sim): `Simplified` (default) or `Luminary099`; in `Options`, and in a saved
  flight as `computer=simplified|luminary099` (absent: simplified).
