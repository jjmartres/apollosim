# Research: DSKY sandbox

## R1 · Command shape

- **Decision**: a positional word, `apollosim dsky`, accepted once, anywhere among the options.
- **Rationale**: it matches the roadmap's acceptance criterion literally, and it keeps the
  hand-written parser (no clap) simple.
- **Alternatives considered**: a `--dsky` flag. Rejected: the roadmap names a command.

## R2 · Sizes

- **Full**: the DSKY in a panel is 61×35. With the footer it needs 61×36, so a 120×36 terminal (the
  cockpit minimum) gets the full DSKY.
- **Compact**: the side-by-side DSKY in a panel is 120×25. With the footer it needs 120×26.
- **Placement**: the panel is centred in the area above the footer.

## R3 · Focus

- **Decision**: in the sandbox, the view is always `View::Dsky` and `Action::View` is ignored.
- **Rationale**: the key table and the footer already depend on the focus (APS-23), so nothing in
  the key table changes. The footer only filters out the `tab` entry.
