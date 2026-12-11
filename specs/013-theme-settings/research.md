# Research: Theme selection and persistent settings

## Config folder

- **Decision**: a small `config_dir(env)` function in the binary, given an environment lookup:
  - Linux and other Unix: `$XDG_CONFIG_HOME` if it is absolute, else `$HOME/.config`;
  - macOS: `$HOME/Library/Application Support`;
  - Windows: `%APPDATA%`;
  - then append `apollosim`.
  `None` when the variables are missing (the "cannot save" edge case).
- **Rationale**: these are the same rules as the `directories` crate. That crate was tried
  first, but it pulls in `option-ext`, which is MPL-2.0 and not on the licence allow-list
  (`cargo deny` rejected it). Fifteen lines of code, tested with a fake environment, are cheaper
  than a licence exception.
- **Alternatives**:
  - `directories` or `dirs` (MPL-2.0 dependency);
  - `etcetera` (it uses XDG paths on macOS, which surprises Mac users).

## File format

- **Decision**: TOML, read and written as a `toml::Table`. Only the `theme` key is read; every
  other key is kept as it is on save.
- **Rationale**: TOML is the usual format for Rust tools and is easy to edit by hand. A table
  read-modify-write keeps unknown keys from newer versions (FR-006). Comments are lost on save;
  this is documented.
- **Alternatives**: serde structs (they would drop unknown keys unless flattened, and are heavy
  for one key); a hand-written `key = value` parser (yet another format to document).

## Atomic save

- **Decision**: write `settings.toml.tmp` in the same folder, flush and `sync_all`, then
  `fs::rename` it over `settings.toml`. Create the folder first.
- **Rationale**: a rename within one folder is atomic on POSIX, and `std::fs::rename` replaces
  the target on Windows (`MoveFileExW` with `MOVEFILE_REPLACE_EXISTING`).
- **Alternatives**: the `tempfile` or `atomicwrites` crates (one more dependency for a few lines).

## When to save, how to report

- **Decision**: save on each `t` press. Keep the first failure and print it on stderr after the
  terminal is restored. Load warnings are printed at the same point.
- **Rationale**: a crash cannot lose the choice. stderr is hidden while the alternate screen is
  open.

## Flavor names

- **Decision**: `Flavor::from_name`: ASCII case-insensitive match on the slug, after replacing
  `é`/`É` with `e`.
- **Rationale**: covers `frappé`, `Frappé`, `FRAPPE`. It also accepts the `name()` of each
  flavor, so the file and the screen use the same words.
