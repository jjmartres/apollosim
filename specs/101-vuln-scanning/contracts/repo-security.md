# Contract: `scripts/repo-security.sh`

```sh
scripts/repo-security.sh   # requires an authenticated `gh` with admin rights
```

- Enables Dependabot vulnerability alerts and automated security fixes on the current repository.
- Ensures the `dependencies` label exists (used by Dependabot pull requests).
- Prints the settings read back: `vulnerability alerts: enabled`,
  `automated security fixes: enabled`; exit non-zero if either is not enabled.
- Idempotent.
