# Research: Procedural lunar terrain in perspective

## Rendering approach

- Decision: per-pixel ray cast against the landing-site sphere, shading from an analytic, footprint-
  prefiltered terrain gradient; coverage from four sub-rays against the sphere only.
- Rationale: one terrain evaluation costs ≈ 0.6 µs (measured); with gradients by finite differences
  and 2×2 supersampling a 100×36 view would cost ≈ 50 ms. An analytic gradient in one pass, one
  shading sample per pixel and dropping sub-pixel craters keeps it within budget and is the proper
  anti-aliasing for procedural detail (prefiltering rather than supersampling).
- Alternatives: clipmap height caches (complex, incremental updates at 1.6 km/s); heightfield ray
  marching (occlusion, far too slow).

## Sun

- Decision: elevation 11.1° (SRC-08 §11: 14.5° to 16° during the EVA, which began at 109:24 GET;
  0.508°/h; landing 102:45:40), azimuth due east; direction in the simulation frame at the site
  (sin e, 0, −cos e) (+X up, −Z east, uprange).
- Alternatives: an ephemeris (APS-54 computes the Earth; the Sun can follow there).

## West crater

- Decision: radius 90 m (180 m across and 30 m deep, SRC-08 §11.1), centre (down −400 m, cross 0),
  same bowl profile as the procedural craters (36 m rim to floor at this size); boulder cells of
  10 m, one in two occupied, heights 0.3–2.5 m, from the rim (90 m) to 290 m from the centre,
  outside the clear disc.
- Rationale: Apollo 11 landed ≈ 400 m west of it, flying west (SRC-06); blocks up to 5 m across,
  100–200 m beyond the rim (SRC-08 §11.1). The ALSJ commentary's 165 m is superseded by the
  mission report's survey.
- Alternatives: a dedicated profile 30 m deep (the shared one is close enough at this scale).

## Performance

- Decision: `Sampler`, which keeps for each population the contents of the last 3×3 block of
  cells read, bit-identical to `Terrain::surface`; populations finer than the footprint are not
  visited at all.
- Rationale: measured on an i7-8565U, the view took 7.4 ms at the approach with `surface` alone
  (0.6 µs a pixel in the terrain), 5.4 ms with a hash-map cache, 1.9 ms with the block memory.

## Shading

- Decision: b = 0.04 + 0.56 · max(0, n·s) / sin(e) clamped to 1: flat ground 0.6, sunward slopes up
  to 1, slopes facing away 0.04; colour = theme ramp(b); sky = void.
