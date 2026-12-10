# Research: Verify the release pipeline end to end

## R1 — Non-interactive start-up check

The binary takes over the terminal; on a CI runner without a TTY it would fail or hang.
**Decision**: `--version`/`-V` and `--help`/`-h`, parsed by hand (two flags; `clap` would add ~10
crates for nothing). Unknown argument → usage on stderr, exit 2 (POSIX convention).
`cli::main(args, stdout, stderr, run_tui) -> ExitCode`: every branch is unit-tested with in-memory
writers and a fake `run_tui`; `main.rs` only wires real values (no branching), so the coverage
exclusion stays honest.

## R2 — macOS Intel

`macos-latest` is arm64: the x86_64 build is a cross-compile and cannot be smoke-tested natively
(Rosetta would hide real issues). **Decision**: build and smoke-test `x86_64-apple-darwin` on
`macos-15-intel`.

## R3 — Release creation behaviour (taiki-e/create-gh-release-action v1.12.0, read from source)

- Adds `--prerelease` automatically when the tag has a SemVer pre-release suffix.
- Extracts notes with `parse-changelog` for the tag's version and **fails if the section is
  missing** (unless `allow-missing-changelog`).
- `branch` input rejects tags whose commit is not contained in a matching branch.
**Decision**: set `branch: main`; keep default changelog strictness; run `scripts/check-release.sh`
first so mismatches fail with an explicit message before any release exists.

## R4 — Smoke test from the published release

**Decision**: a `smoke-test` job (needs `upload-assets`) with one runner per target:
`gh release download <tag> --pattern 'apollosim-<tag>-<target>.*'`, verify with
`sha256sum -c` (`shasum -a 256 -c` on macOS), extract (`tar.gz`, `zip` on Windows), run
`apollosim --version` and compare with `apollosim <version>`. Testing what users download rather
than the build tree catches packaging errors.

## R5 — Version for the test release

Tag `v0.1.0-rc.1` with workspace version `0.1.0-rc.1` and a `## [0.1.0-rc.1] - 2026-12-10` section,
following CONTRIBUTING §13. Cargo accepts pre-release versions; MSRV unaffected.

## R6 — Retrying a failed release

`gh release delete vX --cleanup-tag --yes`, fix on `main` through a PR, re-tag. Documented in
CONTRIBUTING.
