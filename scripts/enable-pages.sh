#!/bin/sh
# Enables GitHub Pages for the repository, published by the Site workflow
# (.github/workflows/site.yml), and lets the github-pages environment accept
# deployments from main and from release tags (v*).
# Idempotent; prints the settings read back and fails if one is not as expected.
#
# Usage: scripts/enable-pages.sh   (requires an authenticated `gh` with admin rights)
set -eu

repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)

if gh api "repos/$repo/pages" >/dev/null 2>&1; then
  gh api -X PUT "repos/$repo/pages" -f build_type=workflow >/dev/null
else
  gh api -X POST "repos/$repo/pages" -f build_type=workflow >/dev/null
fi

# Custom policies, so that tags can deploy too (the default allows the default branch only).
gh api -X PUT "repos/$repo/environments/github-pages" --input - >/dev/null <<'JSON'
{ "deployment_branch_policy": { "protected_branches": false, "custom_branch_policies": true } }
JSON
policies=$(gh api "repos/$repo/environments/github-pages/deployment-branch-policies" \
  --jq '.branch_policies[] | "\(.type):\(.name)"')
for policy in branch:main tag:v*; do
  printf '%s\n' "$policies" | grep -qxF "$policy" ||
    gh api -X POST "repos/$repo/environments/github-pages/deployment-branch-policies" \
      -f name="${policy#*:}" -f type="${policy%%:*}" >/dev/null
done

status=0
build_type=$(gh api "repos/$repo/pages" --jq .build_type)
url=$(gh api "repos/$repo/pages" --jq .html_url)
echo "pages: build_type=$build_type url=$url"
[ "$build_type" = workflow ] || status=1
policies=$(gh api "repos/$repo/environments/github-pages/deployment-branch-policies" \
  --jq '.branch_policies[] | "\(.type):\(.name)"')
echo "github-pages deployments allowed from:"
printf '%s\n' "$policies" | sed 's/^/  - /'
for policy in branch:main tag:v*; do
  printf '%s\n' "$policies" | grep -qxF "$policy" || { echo "missing policy $policy"; status=1; }
done
exit $status
