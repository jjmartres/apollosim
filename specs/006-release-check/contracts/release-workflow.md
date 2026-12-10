# Contract: release workflow (.github/workflows/release.yml)

Trigger: push of a tag `v[0-9]+.[0-9]+.[0-9]+*`.

1. `create-release`: checkout → `scripts/check-release.sh "$GITHUB_REF_NAME"` → create release
   (`branch: main`, notes from CHANGELOG, pre-release auto).
2. `upload-assets` (needs 1): matrix of 5 targets on the runners of data-model.md Target; archive +
   `sha256` uploaded.
3. `smoke-test` (needs 2): same matrix; download archive + checksum from the release, verify,
   extract, run `apollosim --version`, expect `apollosim <version>`; job name
   `Smoke test <target>`.

`scripts/check-release.sh <tag>`: exit 0 iff tag = `v<version>` and `CHANGELOG.md` has
`## [<version>]`; otherwise prints each mismatch and exits 1.
