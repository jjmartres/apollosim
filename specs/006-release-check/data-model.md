# Data Model: Verify the release pipeline end to end

## Release

| Field | Constraint |
| --- | --- |
| tag | `v` + workspace version (`[workspace.package] version`), checked by `scripts/check-release.sh` |
| prerelease | true iff the version has a SemVer pre-release suffix (auto by the action) |
| notes | body of `## [<version>]` in `CHANGELOG.md`; missing section → failure before any build |
| commit | contained in `main` (`branch: main`) |

## Asset

| Field | Constraint |
| --- | --- |
| archive | `apollosim-<tag>-<target>.tar.gz` (`.zip` on Windows); binary + README, licences, CHANGELOG |
| checksum | `<archive>.sha256`, verified by the smoke test |

## Target

| Triple | Build & smoke runner |
| --- | --- |
| x86_64-unknown-linux-gnu | ubuntu-latest |
| aarch64-unknown-linux-gnu | ubuntu-24.04-arm |
| x86_64-apple-darwin | macos-15-intel |
| aarch64-apple-darwin | macos-latest |
| x86_64-pc-windows-msvc | windows-latest |
