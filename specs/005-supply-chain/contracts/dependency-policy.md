# Contract: dependency policy check

## Command

```sh
cargo deny check            # all checks
cargo deny check licenses   # one check: advisories | bans | licenses | sources
```

- Exit `0` when the policy holds (warnings allowed, e.g. duplicate versions).
- Non-zero exit with a diagnostic naming the crate, the version and the rule otherwise.

## CI

- Workflow `.github/workflows/supply-chain.yml`, job name **`Dependencies`** (stable; it is a
  required check — renaming it requires updating `scripts/protect-main.sh`).
- Triggers: pull requests, pushes to `main`, Monday 06:00 UTC, manual dispatch.

## Exceptions

- Advisory: add `{ id = "RUSTSEC-YYYY-NNNN", reason = "… (issue #N, revisit by YYYY-MM-DD)" }` to
  `[advisories] ignore`.
- Licence: add a `[[licenses.exceptions]]` entry for the single crate with a comment justifying
  compatibility.
- Both land through a pull request reviewed against constitution VII.
