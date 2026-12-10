# Research: Historical source inventory

All links were requested on 2026-12-10 with `curl -L` and accepted only if they returned HTTP 200
(or 206 for ranged requests) with the expected content type and, for HTML, the expected page title.

## R1 — Journal hosting moved

`https://www.nasa.gov/history/alsj/...` and `.../afj/...` now redirect to the generic page
`https://www.nasa.gov/history/alsj-and-afj/`, which points to **apollojournals.org**. Some copies
remain under `nasa.gov/wp-content/uploads/static/history/alsj/...` but several files there return
404. **Decision**: cite `https://apollojournals.org/alsj/...` and `/afj/...`; mention NTRS for NASA
reports so a second, institutional copy exists.

## R2 — Rights found at each host

| Host / record | Statement found | Inventory wording |
| --- | --- | --- |
| chrislgarry/Apollo-11 README | "Copyright: Public domain" (GitHub licence field: NOASSERTION) | Public domain (U.S. government work), per repository |
| Virtual AGC (ibiblio) | Apollo software "is in the public domain, to the best of my non-lawyer understanding"; Virtual AGC's own software GPL; new documentation public domain | Public domain per host (non-lawyer statement) |
| NTRS records (TN D-6849, D-7143, D-6740, MSC-00171, TM X-58040) | `GOV_PUBLIC_USE_PERMITTED` | Public use permitted (U.S. government work), per NTRS |
| NTRS 19740044219 (Klumpp, journal reprint) | `OTHER` | Copyrighted journal article — not used; R-695 report used instead |
| ALSJ | "Copyright © 1995-2025 by Eric M. Jones. All rights reserved." (commentary); transcripts are NASA's | Site terms: link and quote briefly |
| AFJ | "protected by copyright… No portion may be reproduced… without express permission" | Site terms: link only, brief quotes |
| Hosted scans of Grumman/MIT documents (ALSJ, Virtual AGC, Internet Archive) | No explicit statement on the item | Unknown (contractor document produced for NASA); link only |
| LROC | Not reviewed in detail | Site terms (credit NASA/GSFC/Arizona State University); check before redistributing |

**Decision**: four rights categories (public domain / public use permitted; open licence; site
terms; unknown); the project links and quotes short excerpts with attribution, never redistributes
scans.

## R3 — Version matching Apollo 11

Apollo 11 flew LM-5 with Luminary 1A (Luminary099) and CM-107 with Colossus 2A (Comanche055).
- LM handbooks online: Systems Handbook **LM-5 to LM-9** (exact match); Operations Handbook Vol I
  "LM 6 and subsequent" (Sept 1969, nearest) and "LM 10 and subsequent" (1971, later); Vol II
  "LM 11 and subsequent" (later). **Decision**: prefer LM-5–LM-9 and LM-6+ documents; later
  revisions only where the earlier is silent, flagged in the citation.
- GSOP R-567 found online only for Luminary 1E / 1C (Section 4 Rev 10, Section 5 Rev 10).
  **Decision**: listed as nearest available; Luminary 1A GSOP recorded as a gap; the Luminary099
  listing (SRC-01) is authoritative for behaviour.

## R4 — DSKY verbs and nouns

The Luminary099 listing itself contains the verb list, noun list (with scaling and "no load"
restrictions) and program list: `ASSEMBLY_AND_OPERATION_INFORMATION.agc`, `PINBALL_NOUN_TABLES.agc`,
`EXTENDED_VERBS.agc`. **Decision**: that is the primary source for APS-20 (SRC-05), more
authoritative than later summaries.

## R5 — LPD procedure

Covered by Klumpp R-695 (LPD reticles, P64 redesignation), Klumpp & Pippenger memo of 27 Aug 1969
(operational use on Apollo 11), Klumpp R-539 (concept), the Luminary099 `THE_LUNAR_LANDING.agc` and
`LUNAR_LANDING_GUIDANCE_EQUATIONS.agc`, and the ALSJ landing commentary (crew's actual use, e.g.
Armstrong's LPD altitude cross-check). **Decision**: SRC-17/18/19 + SRC-01 + SRC-06.

## R6 — Citation convention

Alternatives: footnote links (unstable when hosts move, cf. R1), full bibliographic strings (long).
**Decision**: `[SRC-nn §location]` where location is a page/section (`p. 2.1-34`, `§5.3.2`),
a file and line (`THE_LUNAR_LANDING.agc:120`), or a mission time (`102:38:22`). In code:
`// Source: [SRC-13 p. 12] — DPS throttle range 10–60 %…`. Identifiers never change; links are fixed
in one place.
