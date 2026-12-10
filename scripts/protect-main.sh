#!/bin/sh
# Applies the branch protection of `main` (constitution VII: gates are mandatory).
#
# Pull requests are required, every check below must pass on an up-to-date
# branch, administrators included; no force push, no deletion, linear history.
# Keep REQUIRED_CHECKS in sync with the CI job names.
#
# Usage: scripts/protect-main.sh [--dry-run]   (requires an authenticated `gh`)
set -eu

REQUIRED_CHECKS='Format
Clippy
Test (ubuntu-latest)
Test (macos-latest)
Test (windows-latest)
MSRV
Layering
Dependencies
Trivy
Coverage
Site'

contexts=$(printf '%s\n' "$REQUIRED_CHECKS" | sed 's/.*/"&"/' | paste -sd, -)
payload=$(cat <<JSON
{
  "required_status_checks": { "strict": true, "contexts": [$contexts] },
  "enforce_admins": true,
  "required_pull_request_reviews": {
    "required_approving_review_count": 0,
    "dismiss_stale_reviews": false,
    "require_code_owner_reviews": false
  },
  "restrictions": null,
  "required_linear_history": true,
  "allow_force_pushes": false,
  "allow_deletions": false
}
JSON
)

if [ "${1:-}" = "--dry-run" ]; then
  printf '%s\n' "$payload"
  exit 0
fi

repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
printf '%s\n' "$payload" | gh api -X PUT "repos/$repo/branches/main/protection" --input - >/dev/null
echo "main protected on $repo; required checks:"
gh api "repos/$repo/branches/main/protection" --jq '.required_status_checks.contexts[] | "  - " + .'
