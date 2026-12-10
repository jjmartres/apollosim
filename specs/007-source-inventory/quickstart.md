# Quickstart: validate the source inventory

1. **Families covered** (SC-001): `docs/sources.md` has at least one entry for each of: Luminary099 /
   Comanche055 source; Apollo 11 landing timeline (ALSJ); LM Operations Handbook DPS, RCS, landing
   radar; DSKY verbs/nouns; LPD procedure.
2. **Links answer** (SC-002): extract every `https://` link of the inventory and request it:
   `grep -oE 'https://[^ )>]+' docs/sources.md | sort -u | while read u; do curl -sL -o /dev/null -r 0-2000 -w "%{http_code} $u\n" "$u"; done`
   → all 200/206.
3. **Epics covered** (SC-003): each of APS-10, 20, 30, 40, 50, 60, 70, 80, 90, 100 appears in the
   matrix.
4. **Identifiers unique**: `grep -oE '^### SRC-[0-9]+' docs/sources.md | sort | uniq -d` → empty.
5. **Convention discoverable**: CONTRIBUTING §4 and the PR template principle I item link to
   `docs/sources.md#citing-sources`.
6. **Lookup test** (SC-004): find sources for: DPS throttle range, alarm 1202, V16N68, LPD in P64,
   landing radar acquisition — each in under 2 minutes using the matrix and "usage" lines.
