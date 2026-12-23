# apollosim-tui

The **terminal front-end**: layout, widgets, the Catppuccin theme (`theme`) and input mapping,
built on [ratatui](https://ratatui.rs). It renders state; it contains no simulation or guidance
logic.

| | |
| --- | --- |
| Layer | front-end |
| May depend on | `apollosim-sim`, `apollosim-agc` |
| Must never depend on | `apollosim` (the application) |

Widgets (`widgets`), each a ratatui `Widget` drawn with a `Theme` and covered by snapshot tests
in the four flavors:

| Widget | What it draws |
| --- | --- |
| `Panel` | Rounded frame with an accent dot (`◆` when focused) and a title |
| `Pill` | Rounded label |
| `StatusLight` | DSKY indicator: unlit (dim), lit (bold), lit as a warning |
| `Register` | Seven-segment digits with faint unlit segments |
| `HalfBlocks` | Canvas of two pixels per cell (square at the default cell ratio, see `Theme::pixel_aspect`) from a pixel function, four samples a pixel (`canvas` also has `bitmap`, `overlay`, `under`) |
| `Pixels` | Raster a view draws into at 2×4 samples a cell, drawn as half-block pixels by a rounded 2×2 average; reused frame after frame without allocating |
| `TerrainView` | The lunar surface seen from the LM into a `Pixels` raster: horizon dip from altitude, craters lit by the Sun, prefiltered by pixel footprint; with a sky, the Earth lit on the Sun's side and the stars when no ground is in view; near the ground, the LM's shadow and, below 100 ft, the blowing dust |
| `CommanderWindow` | The commander's forward window: `TerrainView` through the window outline seen from the design eye, the cabin around it, the LPD scale (degrees below the body Z axis, as N64 shows), the designated site and, with a sky, the Earth and the stars through the window; the shadow and the dust passed through; in the rendezvous, Columbia as a dot growing to its 11 m apparent size |
| `CruiseMap` | The translunar trajectory in the Earth–Moon plane into a `Pixels` raster: the Earth, the Moon now and at lunar orbit insertion, the trail and the spacecraft (APS-104) |
| `LunarMap` | The orbit about the Moon seen from its pole into a `Pixels` raster: the Moon to scale, the path flown, the spacecraft and the Earth's side (APS-122) |
| `BoostPanel` | The Saturn V's boost and the orbit (APS-121): the acceleration gauge, the stage and its engines, altitude, altitude rate, velocity, the abort mode and the next event; in orbit the apogee and perigee |
| `CruisePanel` | SPS and EMS: SPS propellant, SM RCS, the engine, the S-IVB, the EMS ΔV counter, the distances from the Earth and the Moon and the speed (APS-104) |
| `CruiseDebriefView` | The translunar debrief: distances from the Earth and the Moon over time, the outcome, the score, the pericynthion and the burns beside Apollo 11's (APS-104); the P52's stars, star angle difference and torquing angles beside Apollo 11's noun 93 (APS-112) |
| `AotView` | The LM's alignment optical telescope on the lunar surface (APS-124): the detent's 60° field, the stars with the navigation stars' octal codes, the reticle's cursor line and spiral at their counters, the detent, the nearest navigation star and the counters |
| `OpticsView` | The command module's scanning telescope (60°) or sextant (1.8°) into a `Pixels` raster: background stars dimmer by magnitude, the navigation stars labelled with their octal codes, the Earth, the Moon and the Sun as discs, the reticle and the shaft and trunnion angles with the optics mode (APS-112) |
| `EntryPanel` / `EntryMap` | The entry (APS-105): the g-meter, the EMS range to go and speed, altitude, speed, flight-path and bank angles, peak g and the SM SEP, BLACKOUT, DROGUE, MAIN, SPLASH lights; the ground track to the splash target beside Apollo 11's point. `CruiseDebriefView::entry` gives the entry's debrief |
| `CrossPointer` | The X-pointer indicator into a `Pixels` raster: forward (up) and lateral (right) velocity pointers at 20 or 200 ft/s full scale (X10 placard), pinned beyond, MODE SEL source (landing radar, computer, AGS), read-outs, OFF flag |
| `DebriefView` | The debrief: altitude, altitude rate and descent propellant charts, the flight as a Braille line and Apollo 11 as points, and a summary with the outcome, the score, the distance, the propellant and the touchdown speed; a rendezvous charts range, range rate and RCS against the crew's call-outs and lists the burns beside Apollo 11's; the lunar surface lists each P57's star angle difference and torquing angles beside Apollo 11's, with the final misalignment (APS-124); the launch lists the insertion, the orbit and the P52's N05 and N93 beside Apollo 11's (APS-121) |
| `Fdai` | The flight director attitude indicator into a `Pixels` raster: the ball from the IMU gimbal angles, error needles (full scale 5 1/16°) over it, rate needles (5 or 25°/s) on the scales around it, roll/pitch/yaw read-outs |
| `Gauge` | Labelled bar with a percentage |
| `MissionSelect` | The mission select screen's body: Earthrise art (kept in an `ArtCache`), pixel-font title, phase list from `apollosim_sim::mission::PHASES` with the chosen one highlighted and the others "coming soon", briefing with difficulty, duration and alarm pills; the art goes below 160 columns, the list tightens below 46 rows |
| `PropulsionPanel` | DPS FUEL and OXID of the tank set the PRPLNT QTY MON switch selects (blank at OFF), THRUST CMD and ENG, RCS A and B, DES QTY warning light; `log_lines` (`ascent_log_lines`, `cruise_log_lines` naming the S-IVB then the SPS) turns the simulation's event log, CAPCOM call-outs included ("CAPCOM: …"), into `Timeline` entries |
| `Tape` | Scrolling scale with the current value highlighted |
| `TapeMeter` | The ALT and ALT RATE indicators into a `Pixels` raster: tapes moving by a quarter of a cell, graduation step changing with the value, altitude to 400 nmi, rate pinned at ±700 ft/s, MODE SEL source (landing radar, computer, AGS), read-outs, OFF flag; in the rendezvous the rendezvous radar's RNG and RNG RT |
| `Timeline` | Timestamped entries, coloured by `tone::Tone`; long entries wrap under their text and the newest entries that fit are shown |

Rendering budget: `cargo bench -p apollosim-tui --bench half_blocks` renders the 100×36-cell
window with a procedural image through `HalfBlocks` and through `Pixels`; the budget is 8 ms a
frame in release builds (APS-51). Measured on an Intel Core i7-8565U (1.8 GHz, 2018 laptop):
1.44 ms (`HalfBlocks`) and 1.58 ms (`Pixels`, fill and draw). The lunar surface (`TerrainView`,
APS-52) takes 2.05 ms at the P64 approach (2 km, pitched 45°) and 1.29 ms at 150 m; the
commander's window around it (`CommanderWindow`, APS-53) 1.37 ms, 0.93 ms windows-up with the
Earth and the stars (APS-54), 1.54 ms 15 m up with the shadow and the dust (APS-55). The FDAI (APS-61) takes 0.34 ms at 40×22
cells, the altitude tapes (APS-62) 18 µs at 30×20, the
cross-pointer (APS-63) 12 µs at 24×12, the propulsion panel (APS-64) 9 µs at 32×10. The mission select
screen (APS-71) takes 12 ms at 160×46 to paint its art, more than a frame, so the art is cached:
0.12 ms a frame after.

DSKY (`widgets`):
- `Dsky` draws an `apollosim_agc::dsky::Display`:
  - the 14 status lamps;
  - the electroluminescent display (seven-segment digits with ghost segments);
  - the keypad.
- Arrangements:
  - full at `DSKY_FULL` (59×33, as in the mock-ups);
  - compact at `DSKY_COMPACT` (118×23, side by side);
  - otherwise clipped.
- `blink_on(elapsed)` gives the 1.5 Hz phase of flashing VERB/NOUN.
- `Dsky::pressed(key)` draws a key pressed.
- `key_at(area, column, row)` finds the key under a point; it uses the same geometry as the
  drawing.

Help and footer (`widgets`):
- `ReferencePanel` is the verb/noun cheat sheet of a computer's `Reference`: a filter line, then
  the matching verbs, nouns (one line per register: layout, unit, name) and programs, scrolled.
- `HelpOverlay` is a centred panel listing key bindings by `Section`, cleared beneath and clipped to its area; taller than the area, it lays the sections out in two columns, the actions wrapped.
- `KeyHints` is a one-row footer of `Hint`s. It drops whole entries, lowest priority first, when the row is too narrow.
- `NextLine` is the NEXT hint row (APS-115): a `NEXT`, `FIX` or `DONE` badge on the kind's colour,
  then the text, cut with `…` when too long.

Layout (`layout`):
- `cockpit(area, view, next)` gives the cockpit regions (with `next`, a NEXT row above the footer
  when the terminal is taller than the layout's minimum, else the left 60% of the footer row):
  - full at 160×48 or more, as in the mock-ups;
  - compact at 120×36 or more, with one main view;
  - `None` below that.
- `side(area)` gives a side panel docked on the right: 50 columns, between the header and the
  footer.
- `sandbox(area, next)` gives the DSKY sandbox regions (and the NEXT rect, as for the cockpit):
  - a centred DSKY panel, full (61×35) from 61×36, else side by side (120×25) from 120×26;
  - the footer;
  - `None` when neither fits.
- `TooSmall` is the message screen for small terminals: `new` for the cockpit, `sandbox` for the
  sandbox.

Display fallbacks:

- **Glyphs**: `Theme::with_nerd_font(false)` makes every pill end with plain half blocks (`▐`
  `▌`) instead of the Nerd Font caps, at the same width.
- **Cell shape**: `Theme::with_cell_ratio(r)` gives the height of a terminal cell over its width
  (2 by default, so that half-block pixels are square); the art scales its rows by
  `Theme::pixel_aspect` so that the Moon, the Earth and the window stay round on any font. The
  application measures it from the terminal's size in pixels.
- **Colours**: `color::reduce(buffer, ColorDepth::Palette256)`, applied after drawing a frame,
  maps every RGB colour to the nearest xterm palette entry from 16 to 255.
- **Status**: lights are bold when lit and dim when unlit, and focused panels show `◆`, so no
  state rests on colour alone.

The UI mock-ups live here as an example, built on these widgets:

```sh
cargo run --example mockup                  # ←/→ scene, t theme, q quit
cargo run --example mockup -- --html <dir>  # export scenes × flavors as HTML
cargo run --example mockup -- --no-nerd-font --colors 256   # preview the fallbacks
```

See the [workspace layout](../../README.md#workspace-layout).
