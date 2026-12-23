# Research: APS-116 display fixes

## R1. Reading the cell size

- **Decision**: `crossterm::terminal::window_size()` (TIOCGWINSZ on Unix, which carries
  `ws_xpixel`/`ws_ypixel`; on Windows it returns an error or zero pixels) at start and on each
  `Event::Resize`. Ratio = (pixel height / rows) / (pixel width / columns). Used only when both
  pixel sizes and both cell counts are non-zero and the ratio is within [1, 4]; otherwise 2.
- **Rationale**: one call, already a dependency, no escape-sequence round trip (CSI 16 t would need
  to read the reply from stdin and race the input loop).
- **Alternatives**: ratatui `Backend::window_size` (rejected: the test backend reports a fixed
  640×480, which would change every app test); CSI 16 t query (rejected: input race); a
  `--cell-ratio` option (out of scope).
- The probe is enabled by the binary only (`App` flag set by `main`), so tests keep 2.

## R2. Applying the ratio

- **Decision**: `Theme.cell_ratio: f64` (default 2.0) and `Theme::pixel_aspect() = cell_ratio / 2`,
  the height of a half-block pixel over its width. Art computes in "square" units by multiplying
  pixel row coordinates by the aspect. At 2.0 the aspect is exactly 1.0, so every computation is
  bit-identical and no snapshot changes.
- Earthrise: `y * a`, the canvas height `rows * 2 * a`; the cache key adds the ratio.
- Cruise map and optics view: the vertical projection divides by `scale * a`; discs test
  `dx² + (dy·a)² ≤ r²`; the scale's reach uses the physical height.
- Terrain camera: the ray's vertical component is `(cy - y) * a` and the projection's row is
  `cy - k·up / a`; the dip test in the terrain tests is unchanged at a = 1.

## R3. Wrapping the log

- **Decision**: `Timeline` wraps each entry's text to `width - 13` columns at spaces (a word longer
  than the column is split), continuation lines start at the text column; a connector `│` row
  separates entries as today. The widget picks the newest entries whose lines fit, walking back
  from the newest; if even the newest does not fit, it shows its first lines. Callers pass all the
  lines they have (the event ring holds at most `CAPACITY`).
- **Rationale**: one place for every log (descent, ascent, rendezvous, translunar, entry, mock-up).

## R4. Engine names in the cruise log

- **Decision**: `cruise_log_lines(events)` names an engine event "S-IVB" when it happens no later
  than one minute after the TLI cutoff (`TLI_CUTOFF` + 60 s) and "SPS" afterwards. The entry phase
  starts at GET 194:40 so all its engine events are SPS (none are flown there today).
- **Rationale**: the events carry no engine identity; the first SPS burn (evasive manoeuvre) is
  more than an hour after TLI (Apollo 11 flight plan), so the time split is exact for the flown
  timeline.
- **Alternatives**: a new `EventKind` variant carrying the engine (rejected: changes the sim crate
  and saved-flight formats for a wording fix).
