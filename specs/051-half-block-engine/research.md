# Research: Half-block rendering engine

## Raster layout

- Decision: row-major `Vec<[u8; 3]>` of 2W × 4H samples; `resize` uses `Vec::resize`, which keeps
  the capacity when shrinking.
- Rationale: compact (3 bytes a sample), cache friendly, no allocation per frame.
- Alternatives: storing `ratatui::Color` (16 bytes, enum) wastes memory and needs matching.

## Averaging

- Decision: (a + b + c + d + 2) / 4 in integers: rounded to nearest, ties up.
- Rationale: no darkening, exact, fast. `HalfBlocks` keeps its truncating average so its snapshots
  stay valid.

## Benchmark

- Decision: criterion, `harness = false`, two benches on a 100×36 `Buffer`: `HalfBlocks` with a
  procedural pixel function and `Pixels::fill` + draw with the same function.
- Rationale: the roadmap names criterion; statistics over many frames.
- Alternatives: an ignored timing test (noisy on CI machines).
