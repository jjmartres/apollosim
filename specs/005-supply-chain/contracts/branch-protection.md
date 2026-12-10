# Contract: `scripts/protect-main.sh`

## Usage

```sh
scripts/protect-main.sh            # apply protection to main of the current GitHub repository
scripts/protect-main.sh --dry-run  # print the JSON payload only
```

- Requires `gh` authenticated with admin rights on the repository.
- Idempotent: re-running applies the same settings.
- Prints the resulting required checks read back from the API; exit non-zero on API error.

## Settings applied

| Setting | Value |
| --- | --- |
| Required status checks (strict) | `Format`, `Clippy`, `Test (ubuntu-latest)`, `Test (macos-latest)`, `Test (windows-latest)`, `MSRV`, `Layering`, `Dependencies` |
| Enforce for administrators | yes |
| Pull request required | yes, 0 approving reviews |
| Linear history | yes |
| Force pushes / deletion | forbidden |

The list of required checks lives in the script; adding or renaming a CI job requires updating it
in the same pull request, then re-running the script after merge.
