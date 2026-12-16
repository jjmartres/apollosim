# Research: Flight recorder, replay and debrief

## R1. What to record
- **Decision**: DSKY inputs and snapshots of the crew's controls whenever they differ from the
  last step's, keyed by step count; plus options and seed. Everything else is deterministic.
- **Alternatives**: recording the state every step (large, no replay value).

## R2. Apollo 11 profile
- Read on 2026-12-16 from the ALSJ landing page (SRC-06,
  <https://apollojournals.org/alsj/a11/a11.landing.html>): commentary altitudes 33,500 ft
  (after 102:38:32), 21,000 (102:39:50), 16,000 (102:40:47), 13,500 (102:40:55); call-outs 5000
  at 100 ft/s (102:41:51), 3000 at 70 (102:42:13), 2000 at 50 (102:42:24), 1000 at 30
  (102:42:37), 750 at 23 (102:43:01) … 20 ft at ½ (102:45:25); "Eight percent" (102:44:00); the
  low-level light latched at 102:44:31 at 5.6 %; "Five percent" (102:44:45). Aldrin's "You're at
  7000" (102:41:10) is left out: no unit, and inconsistent with 13,500 ft 15 s before.
- SRC-06 also gives "about 770 pounds of fuel remaining" at landing (post-flight analysis).
- SRC-08: PDI 49,376 ft (table 5-III); 18,184 lb of descent propellant loaded (tables 9-XIII to
  9-XV, as in `scenario`). The commentary's altitudes stand between two transcript lines and are
  placed at the earlier one (up to 20 s early).

## R3. Charts
- **Decision**: ratatui's `Chart` (Braille line for the player, dots for Apollo 11): no new
  dependency.

## R4. Score
- **Decision**: the rule in the spec; a game rule, documented as such.
