# Contract: source citation

Form: `[SRC-nn §location]`, several separated by `;`.

| Location kind | Syntax | Example |
| --- | --- | --- |
| Page | `p. <page>` | `[SRC-13 p. 12]` |
| Section | `§<section>` | `[SRC-22 §4.2.3]` |
| Source file and line(s) | `<file>:<line>[-<line>]` | `[SRC-01 THE_LUNAR_LANDING.agc:120-134]` |
| Mission elapsed time | `GET <hhh:mm:ss>` | `[SRC-06 GET 102:38:22]` |
| Table / figure | `table <n>` / `fig. <n>` | `[SRC-08 table 5-I]` |

- Specs: in the requirement or a "Sources" section of the spec.
- Code: `// Source: [SRC-nn …] — <what>`; deviations: `// Deviation from [SRC-nn …]: <real
  behaviour>; simulator: <difference>, because <reason>.`
- A citation to a later or nearest document version says so: `[SRC-10 p. 2.1-5, LM-10+ rev.]`.
