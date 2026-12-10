# Quickstart: validate the release pipeline

1. **CLI** (local): `cargo run -q -- --version` → `apollosim 0.1.0-rc.1`, exit 0;
   `cargo run -q -- --nope` → usage on stderr, exit 2; `cargo test -p apollosim` green.
2. **Pre-flight red**: `scripts/check-release.sh v0.1.0-rc.2` → exit 1 naming both versions;
   with `CHANGELOG.md` lacking the section → exit 1. **Green**: `scripts/check-release.sh v0.1.0-rc.1` → 0.
3. **Coverage**: `scripts/coverage.sh` still > 90%.
4. **PR**: all required checks green; workflow YAML valid; all actions pinned.
5. **After merge**: `git tag -a v0.1.0-rc.1 -m v0.1.0-rc.1 && git push origin v0.1.0-rc.1`; the
   Release run is green with 5 `Smoke test` jobs; `gh release view v0.1.0-rc.1` shows
   *Pre-release*, notes = changelog section, 10 assets (5 archives, 5 `.sha256`).
