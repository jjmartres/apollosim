# Data model: Theme selection and persistent settings

## Settings

| Field | Type | Rule |
| --- | --- | --- |
| `theme` | `Option<Flavor>` | From key `theme`; `None` when absent. A non-string or unknown name makes the file invalid (warning, defaults) |

The effective flavor at start-up is the first of: `--theme`, `Settings.theme`, `Flavor::Mocha`.

## Store

| Field | Type | Rule |
| --- | --- | --- |
| `path` | `Option<PathBuf>` | `None` when the platform has no config folder: loading gives the defaults, saving fails with "no configuration folder" |

- `load() -> (Settings, Option<String>)`:
  - missing or empty file: defaults, no warning;
  - unreadable file, invalid TOML or a bad `theme`: defaults and a warning naming the file and
    the reason.
- `save(Flavor) -> Result<(), String>`: re-reads the table (an invalid file starts from an empty
  table), sets `theme` to the slug, and replaces the file atomically.

## Session

1. Load the settings.
2. Run the screen with the effective flavor and a save callback that keeps the first error.
3. After the screen is closed, write the load warning and the save error, if any, one line each,
   prefixed `warning: `.
