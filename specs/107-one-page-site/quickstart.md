# Quickstart: validate the one-page site

1. `scripts/site.sh` → exit 0 (assemble + link check); red first with a planted `href="#nope"`.
2. `scripts/site.sh serve` → open http://localhost:8000; replay starts, reaches "The Eagle has
   landed" at 16× in under a minute; pause/restart/speed work; alarms at 102:38:26, 102:42:19,
   102:42:41.
3. Toggle theme, reload: choice kept; screenshots switch flavor.
4. Headless render with reduced motion: replay paused at start.
5. Headless render with JS disabled: sections visible, still screenshot in the replay area.
6. `du -ch site/_site/*.{html,css,js} site/_site/screenshots/*` < 1.5 MB; `grep -E 'https?://'`
   in html/css/js shows only links (no `src=` to another origin).
7. Timeline audit: `scripts/check-timeline.py` → "0 problems".
8. `?t=102:38:31` opens the replay paused on the 1202 (V05 N09, R1 01202).
