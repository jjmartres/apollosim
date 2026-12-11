# Research: One-page website with descent replay

## R1 — Timeline source

ALSJ "The First Lunar Landing" (apollojournals.org, fetched 2026-12-10) [SRC-06], transcript with
GET to the second. Key events extracted:

| GET | Event |
| --- | --- |
| 102:33:05 | Armstrong: "proceed" — PDI sequence (Aldrin "Proceed. One, Zero." 102:33:08) |
| 102:33:11 | Ignition, 10 percent |
| 102:33:25 | Throttle up |
| 102:38:04 / :11 | Landing radar lock-on; Delta-H minus 2,900 |
| 102:38:26 / :30 | Program alarm, "It's a 1202" |
| 102:38:53 | Duke: "We're Go on that alarm" |
| 102:39:14 | Aldrin: same alarm "when we have a 16/68 up" |
| 102:39:35 | Throttle down on time |
| 102:41:35 | P64 |
| 102:42:08 | Go for landing |
| 102:42:19 | 1201 alarm; 102:42:41 Duke copies a 1202 |
| 102:43:22 | P66, manual (ALSJ commentary citing Mission Report Table 5-I [SRC-08]) |
| 102:41:51 → 102:45:32 | Aldrin altitude / rate / forward velocity / LPD callouts |
| 102:44:00 / 102:44:45 | Fuel 8 percent; 5 percent, quantity light |
| 102:45:02 / 102:45:31 | Duke: 60 seconds; 30 seconds |
| 102:45:40 / :44 / :58 | Contact Light; Engine Stop; "The Eagle has landed" |

**Decision**: replay window 102:32:55 → 102:46:06; quotes verbatim (editorial parentheses kept
only when they clarify units); each event carries its source.

## R2 — Values between callouts

Only called-out values are historical. **Decision**: altitude and rates are linearly interpolated
between callouts (the page says so). Before the first altitude callout the altitude starts from
the ~50,000 ft perilune reported at 102:26:29 [SRC-06], then follows the Journal's own altitude
notes during P63: 33,500 ft at the 1202 (102:38:32), 21,000 (102:39:50), 16,000 (102:40:47) and
13,500 (102:40:55); without them a straight line from 50,000 ft showed ~20,800 ft at the 1202.
Aldrin's "You're at 7000" (102:41:10) is kept as a quote but not used as an altitude: it
contradicts the 13,500 ft noted fifteen seconds earlier. Fuel shows only called-out figures
(blank before 102:44:00). DSKY: P63 shows V16 N68 with R3 = Delta-H once called out, other
registers blank; P64 shows V06 N64 (R1 LPD angle as called, R2 altitude rate, R3 altitude); P66
shows V06 N60 (R1 forward velocity, R2 altitude rate, R3 altitude) — noun meanings from the
Luminary099 listing [SRC-05].

## R3 — Theme without flash

Inline `<head>` script sets `data-theme` from `localStorage` before first paint, else from
`prefers-color-scheme`; CSS custom properties per theme; screenshots rendered twice
(`.shot-light`/`.shot-dark`) with `display:none` on the inactive one — browsers do not fetch
lazy images that are not displayed.

## R4 — Animation clock

`requestAnimationFrame` with `performance.now()`; per-frame delta clamped to 250 ms so a
background tab resumes where it was. Reduced motion: no autoplay, no transitions; the play button
still works (user-initiated).

## R5 — Build and check

No generator. `scripts/site.sh` copies `site/*.{html,css,js}` and the 6 Latte/Mocha screenshots
into `site/_site/`, then `lychee --offline --include-fragments`. CI drops the mdBook install.

## R6 — Audit (2026-12-10)

`scripts/check-timeline.py` (committed; needs the network, not run in CI) parses the timeline and
checks each quote verbatim in the Journal transcript segment of its GET with its speaker; Journal
notes are matched next to their GET. Result: 70 events, 0 problems.

## R7 — Rendering checks (2026-12-10)

Headless Chrome renders: light and dark at 1366×657 (terminal visible above the fold), the 1202
(V05 N09, R1 01202), P64 at 102:42:40 (V06 N64, LPD 47°), P66 at 102:44:50 (V06 N60, ALT/VEL and
DES QTY lamps), touchdown, a 390 px phone layout, and the page without scripts (still screenshot,
no toggle). `?t=hhh:mm:ss` opens the replay paused at that GET, for checks and for sharing a
moment. Weight: 53 kB of page code + ~0.44 MB of screenshots for one theme.

## R8 — Platform detection (review follow-up, 2026-12-10)

OS from `navigator.userAgentData.platform` or the user agent; architecture from User-Agent Client
Hints (`getHighEntropyValues(["architecture"])`, Chromium only). Safari and Firefox do not expose
it, so Macs default to Apple Silicon and PCs to x86_64, with the other archive one click away.
Phones get "All downloads". The version in the links is the latest `v*` tag, injected when
`scripts/site.sh` assembles the page (CI checks out with `fetch-depth: 0`): no request to the
GitHub API from the page. Checked: all 10 archive and checksum URLs of v0.1.0-rc.1 answer 200;
renders with Safari/macOS, Chrome/Windows and Firefox/Linux user agents show the right button.
After review the button moved under the title, the install section was removed, "Other
platforms" became a link to the release page, the header got slimmer with the release version and
a GitHub icon, and the fonts became Jost and JetBrains Mono (Fontsource latin subsets, 27 kB and
40 kB, OFL; licences in `site/fonts/`).
