#!/bin/sh
# Enables Dependabot vulnerability alerts and automated security fixes on the
# repository, and makes sure the label used by Dependabot pull requests exists.
# Idempotent; prints the settings read back and fails if one is not enabled.
#
# Usage: scripts/repo-security.sh   (requires an authenticated `gh` with admin rights)
set -eu

repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)

gh api -X PUT "repos/$repo/vulnerability-alerts" >/dev/null
gh api -X PUT "repos/$repo/automated-security-fixes" >/dev/null
gh label create dependencies --repo "$repo" --color 0366d6 \
  --description "Dependency updates" --force >/dev/null

status=0
if gh api "repos/$repo/vulnerability-alerts" >/dev/null 2>&1; then
  echo "vulnerability alerts: enabled"
else
  echo "vulnerability alerts: DISABLED"; status=1
fi
fixes=$(gh api "repos/$repo/automated-security-fixes" --jq '.enabled')
if [ "$fixes" = "true" ]; then
  echo "automated security fixes: enabled"
else
  echo "automated security fixes: DISABLED"; status=1
fi
exit $status
