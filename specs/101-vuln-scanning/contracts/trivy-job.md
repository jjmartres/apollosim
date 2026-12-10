# Contract: Trivy job

- Workflow `.github/workflows/supply-chain.yml`, job name **`Trivy`** (required check).
- Triggers: pull requests, pushes to `main`, Mondays 06:00 UTC, manual dispatch.
- Permissions: `contents: read`, `security-events: write`, `actions: read`.
- Steps:
  1. checkout (pinned);
  2. Trivy fs scan, `vuln,secret,misconfig`, all severities → `trivy-results.sarif`, never fails;
  3. upload SARIF to code scanning, category `trivy` — skipped for pull requests from forks;
  4. Trivy fs scan, HIGH + CRITICAL, `ignore-unfixed`, table output, **fails** on any finding.
- Ignores: `.trivyignore` at the root, one id per line, preceded by a `#` reason.

Local equivalent:

```sh
trivy fs --scanners vuln,secret,misconfig --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 .
```
