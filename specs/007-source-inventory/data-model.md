# Data Model: Historical source inventory

## Source (one entry in docs/sources.md)

| Field | Constraint |
| --- | --- |
| id | `SRC-nn`, unique, never reused or renumbered |
| title | as on the document |
| author | person(s) and/or organisation (NASA MSC, MIT IL/Draper, Grumman…) |
| version | revision/date; for Apollo 11 applicability, state match (exact / nearest / later) |
| links | primary link checked 2026-12-10; secondary institutional copy (NTRS) when available |
| rights | one of: public domain / public use permitted (per host); open licence (named); site terms; unknown |
| usage | what the simulator takes from it |
| epics | list of APS epics depending on it |

## Gap

| Field | Constraint |
| --- | --- |
| need | what is missing |
| impact | why it matters for fidelity |
| epics | blocked or weakened epics |
| workaround | nearest available source, if any |

## Citation

`[SRC-nn §location]`; see contracts/citation.md.
