# Research: Mission select screen

## R1. Where the catalogue lives

- **Decision**: `apollosim_sim::mission`, a `const` array of `Phase`.
- **Rationale**: the phases are scenario data that the APS-72 scenario and later phases will key
  on; the sim crate is headless and already the home of mission data.
- **Alternatives**: in the TUI widget (would tie data to drawing); in the binary (not reusable).

## R2. The art

- **Decision**: port the mock-up's Earthrise (Lambert-lit Moon with fbm maria and hashed craters,
  Earth disc with clouds, hashed stars) into the widget, with deterministic hash noise, drawn with
  `HalfBlocks`.
- **Rationale**: "matches the mock-up"; the example stays untouched (its screenshots must remain
  identical), so the code is copied into the library rather than shared.
- **Alternatives**: the real sky module (APS-54) — accurate but not the Earthrise picture.

## R3. Screen flow

- **Decision**: `Screen::Missions` becomes the command line's default; the app holds the chosen
  index; Enter on a flyable phase switches the screen to `Cockpit`. No simulation step while on
  `Missions`.
- **Rationale**: the existing tests that drive the cockpit pass `Screen::Cockpit` directly and
  keep working; `dsky` is unaffected.
- **Alternatives**: an `Option<Menu>` overlay on the cockpit (mixes two screens' keys).

## R4. Keys

- **Decision**: the select keys are handled before the binding table on that screen; only
  theme, help and quit go through the table; a "Mission select" section is added to the help and
  `--help`, and the footer has its own hint list.
- **Rationale**: Enter and digits are DSKY keys in the table; on this screen they must not reach
  the computer.

## R5. Small terminals

- **Decision**: art only from 160 columns (82 + menu); list rows every other line when the height
  allows the mock-up's 20-row list, else one per line; pixel title (4 rows) only from 48 rows,
  else a bold one-line title; below 120×36 the cockpit's "too small" message.

## R6. Duration and difficulty

- **Decision**: powered descent 12 min (102:33:05 PDI to 102:45:40 contact, SRC-06), difficulty 3
  (mock-up), alarms 1201 · 1202. Other phases: `None` for all three.
