# Quickstart: validate the contribution guide

Run from the repository root of the story's worktree.

## 1. Issue forms parse as YAML

```sh
for f in .github/ISSUE_TEMPLATE/*.yml; do uv run -q --with pyyaml python -c 'import sys,yaml; yaml.safe_load(open(sys.argv[1]))' "$f" && echo "ok $f"; done
```

Expected: `ok` for `config.yml`, `story.yml`, `bug.yml`.

## 2. Relative links resolve

```sh
grep -oE '\]\(([^)#]+)' CONTRIBUTING.md README.md .github/pull_request_template.md \
  | sed -E 's/.*\]\(//' | grep -v '^https\?://' | sort -u | while read -r p; do [ -e "$p" ] || echo "missing: $p"; done
```

Expected: no `missing:` line.

## 3. Constitution checklist is complete

```sh
for n in I II III IV V VI VII VIII IX X XI; do grep -q "\*\*$n\b" .github/pull_request_template.md || echo "missing principle $n"; done
```

Expected: no output.

## 4. No attribution trailers in the branch's commits

```sh
git log main.. --format=%B | grep -n -i -E '^co-authored-by:|generated with' || echo clean
```

Expected: `clean`.

## 5. Roadmap branch naming fixed

```sh
grep -n 'NNN-short-name' docs/roadmap.md || echo fixed
```

Expected: `fixed`.

## 6. CI stays green

Open the PR; fmt, clippy, MSRV and the three test jobs pass. On GitHub, "New issue" offers only
Story and Bug, and a new PR shows the template.
