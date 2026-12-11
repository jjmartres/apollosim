# Research: Widget library from the mock-ups

## R1 — Snapshot tool

**Decision**: `insta` 1.49 as a dev-dependency.
- The snapshot is `format!("{buffer:?}")` of a ratatui `Buffer` rendered at a fixed size.
- The dump holds every symbol and the style runs (fg, bg, modifiers), so both the drawing and the
  colours are covered.
- There is one snapshot per widget per flavor, named `<widget>@<flavor>`.

**Rationale**:
- It is the tool named by the story and the de facto standard.
- Apache-2.0 is already allowed by `deny.toml`.
- Under `CI=true`, insta fails on missing or changed snapshots instead of writing them.

**Alternatives**:
- Hand-written expected strings: unreadable for colours.
- ratatui's `assert_buffer_eq` against a built buffer: verbose, no review workflow.

## R2 — Pill caps and "what is behind"

**Decision**:
- `Pill` draws its rounded caps with the colour behind them. By default, that colour is read from
  the buffer: the cell's background, or the fg of a half-block cell.
- `.outside(color)` forces it. The rebuilt example passes the same explicit colours as before, so
  every cell stays identical.

**Rationale**: it removes the `pill`/`pill_over` duplication without changing any output.

## R3 — Widget shape

**Decision**:
- Builder structs `Widget<'a> { theme: &'a Theme, … }` with `impl Widget for Widget<'_>`. They
  render into the given `Rect`, clipped with `area.intersection(buf.area)`, and nothing is written
  outside it.
- Natural sizes are exposed (`Pill::width`, `Register::width`), so callers can lay them out.

**Rationale**:
- Same pattern as ratatui's own widgets.
- Borrowing the theme avoids copying 26 colours into each widget.

**Mapping from the example** (helper → widget):

| Example helper | Library |
| --- | --- |
| `panel()` | `Panel` (also `Panel::block()` for `inner`) |
| `pill()`, `pill_over()`, `pill_width()` | `Pill`, `Pill::width` |
| `status_light()` | `StatusLight` (caution/warning decided by the caller; the DSKY label set stays in the example) |
| `seven_seg()`, `segments()`, `segment_pixels()` | `Register` |
| `paint()`, `supersample()` | `HalfBlocks` |
| `bitmap()`, `under()`, `overlay()` | `canvas::{bitmap, under, overlay}` |
| `bar()` | `Gauge` |
| the `tape` closure | `Tape` |
| `log_panel` body, `Tone`, `tone()` | `Timeline`, `Tone` |

## R4 — Regression proof

**Decision**:
- Before the refactor, run `cargo run -p apollosim-tui --example mockup -- --html <baseline>` on
  `main` (done: 12 files).
- After the refactor, export again and run `cmp` on every file.

**Rationale**: the strongest possible statement that the mock-ups, and so the published
screenshots, are unchanged.

## R5 — Bounds safety

**Decision**:
- Every widget clips to `area ∩ buffer`. Positions are computed with saturating arithmetic, and
  nothing is drawn when the area is empty.
- A gauge ratio is clamped to [0, 1] and must not be NaN (NaN counts as 0).
- A property-style test renders each widget into every area from 0×0 to 20×6 inside a larger
  buffer, and checks that cells outside the area are untouched.

## Validation (T016, 2026-12-11)

- **Regression**: the 12 mock-up exports (3 scenes × 4 flavors) of the rebuilt example are
  **byte-identical** to the baseline exported from `main` before the refactor (`cmp` on each
  file).
- **Size**: `examples/mockup.rs` went from 1,326 to 1,181 lines.
  - What remains is scene content: lunar terrain and craters, the Earth, the LPD reticle, the FDAI
    ball, the pixel-font title, the header and footer bars, the scene data and the HTML export.
  - The only widget-related code left is a 20-line `pill` adapter, which places a library `Pill`
    at a position and returns its width.
- **Snapshots**: 32 reviewed `.snap` files (8 widgets × 4 flavors).
