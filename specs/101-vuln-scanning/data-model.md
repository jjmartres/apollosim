# Data Model: security scanning

| Entity | Fields | Rules |
| --- | --- | --- |
| Finding | type (vuln, secret, misconfig), severity, location, fixed version | blocks if severity ∈ {HIGH, CRITICAL} and (type ≠ vuln or a fix exists) |
| Ignore entry (`.trivyignore`) | finding id, `# reason` comment above it | reason mandatory |
| Security setting | vulnerability alerts, automated security fixes | both enabled |
| Pinned action | `owner/repo[/path]@<40-hex>` + `# version` | every `uses:` in `.github/workflows` |
| Dependabot group | ecosystem, update types (minor, patch), prefix, label | one group per ecosystem |
| Required check | `Trivy` added to the eight existing contexts | applied after merge |
