# Quickstart: Theme selection and persistent settings

Run from the worktree, with a throw-away config folder (Linux):

```sh
export XDG_CONFIG_HOME=$(mktemp -d)
cargo run -p apollosim            # Mocha, no file created
# press t → Latte shown; q
cat $XDG_CONFIG_HOME/apollosim/settings.toml   # theme = "latte"
cargo run -p apollosim            # opens in Latte
cargo run -p apollosim -- --theme mocha  # Mocha; file still says latte after q
cargo run -p apollosim -- --theme dracula; echo $?   # error listing names, 2
echo 'theme = 3' > $XDG_CONFIG_HOME/apollosim/settings.toml
cargo run -p apollosim            # Mocha; after q: "warning: ignored …"
rm -f $XDG_CONFIG_HOME/apollosim/settings.toml; chmod 500 $XDG_CONFIG_HOME/apollosim
cargo run -p apollosim            # t works; after q: "warning: could not save …"
```

Automated: `cargo test -p apollosim -p apollosim-tui`.

## Results (2026-12-11, Linux, tmux 80×24)

| Step | Result |
| --- | --- |
| First start | THEME Mocha; no file created |
| `t`, then `q` | THEME Latte; file `theme = "latte"`; exit 0 |
| Restart | THEME Latte |
| `--theme mocha` | THEME Mocha; file still says latte |
| `--theme dracula` | `error: invalid flavor 'dracula' (expected …)`, usage, exit 2 |
| `theme = 3` | THEME Mocha; after `q`: one line `warning: ignored …/settings.toml: theme must be a string` |
| Read-only folder, `t` twice | THEME Frappé; after `q`: one line `warning: could not save settings to …` |
