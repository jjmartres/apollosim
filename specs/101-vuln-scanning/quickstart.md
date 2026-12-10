# Quickstart: validate vulnerability scanning

Run from the root of the story's worktree. Requires `trivy` and `gh`.

## 1. Repository is clean

```sh
trivy fs --scanners vuln,secret,misconfig --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 .
```

Expected: exit 0.

## 2. A planted secret is caught

```sh
printf 'aws_access_key_id = AKIA%s\naws_secret_access_key = %s\n' QZ7XKR4N2MWB6TYC \
  'wJalrXUtnFEMI/K7MDENG/bPxRfiCYzQ3pLs9vTe' > planted-secret.txt
trivy fs --scanners secret --exit-code 1 .; echo "exit $?"   # → 1, planted-secret.txt named
rm planted-secret.txt
```

## 3. Every action is pinned

```sh
grep -rhE '^\s*-?\s*uses:' .github/workflows | grep -vE '@[0-9a-f]{40}( |$)' || echo "all pinned"
```

Expected: `all pinned`.

## 4. Dependabot config and YAML validity

```sh
for f in .github/dependabot.yml .github/workflows/*.yml; do uv run -q --with pyyaml python -c 'import sys,yaml; yaml.safe_load(open(sys.argv[1]))' "$f" && echo "ok $f"; done
```

## 5. On the pull request

`Trivy` and the eight existing checks pass; the Security tab → Code scanning lists a `trivy`
analysis.

## 6. After merge

```sh
scripts/repo-security.sh     # → both settings enabled
scripts/protect-main.sh      # → nine required checks, including Trivy
```
