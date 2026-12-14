# Research: Low-altitude effects

## Dust

- Onset 100 ft, increasingly severe lower [SRC-08 §4.10]; a transparent sheet like ground fog
  moving radially outward [SRC-08 §11.2.1]; rocks and craters visible through it, moving dust
  confuses the lateral velocity [SRC-06, Armstrong debrief]; shallow, scooting along the surface
  [SRC-06, Aldrin debrief].
- Decision: opacity = 0.6 × thrust fraction × (1 − h/100 ft) × 1/(1 + (ρ/60 m)²) × streaks;
  streaks: 96 sectors, cells 4 m long moving outward at 15 m/s, faded when the pixel footprint
  exceeds a cell. Numbers other than the onset are placeholders.

## Shadow

- Aldrin saw it at about 260 ft, gear and both stages distinguishable; Armstrong, yawed 13° left,
  did not have it in his window [SRC-06].
- Decision: shape from SRC-29 figure 1 (height 22 ft 11 in from the footpads, 14 ft 1 in wide with
  tankage, 29 ft 9 in across the gear), tread radius [SRC-28], footpads 37 in across [SRC-28 p.
  footpad]. Octagonal descent stage (apothem 2.1 m, 1.65 m tall), ascent block above to the total
  height (4.3 m wide, 3 m deep), legs as 0.1 m capsules, footpads as spheres of the pad radius.
- Alternatives: a flat silhouette projected once per frame (faster but wrong on relief); rejected
  for the per-pixel ray, already cheap behind a bounding sphere.
