# Research: LPD reticle and window geometry

## LPD angle

- Decision: the angle between the line of sight and the body Z axis, measured in the X-Z plane
  toward −X [SRC-18 §6, Eq. (6.8): "the angle between LOSP and the ZB-axis"]; the LGC yaws the LM
  about X to bring the site into that plane, so the scale is the vertical line at heading 0. The
  same as the simplified computer's `lpd_angle` (APS-35).
- 65° is the window's lower edge [SRC-18 §15, window pointing error].

## Window outline

- Decision: polygon digitised from figure 25 of the LM structures study guide (SRC-29), "Visibility
  diagram from commander's eye", visual heading (left positive) and elevation from the design eye:
  top edge about +10°, bottom −65°, right edge about −13°, left about +79°.
- Alternatives: a rectangle (wrong shape: the window is a canted triangle).

## Reticle graduations

- Decision: 5° graduations, labels every 10°, 0 to 65°; horizontal line graduated every 5°.
- Rationale: the exact etching is not in the sources at hand (gap row added).

## Eye offset

- Decision: ignored; parallax of 0.5 m is below 0.1° beyond 300 m.
