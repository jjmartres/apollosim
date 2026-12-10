# Site theme

- `index.hbs` — page template of mdBook **0.5.4** (`mdbook init --theme`), with the theme menu
  reduced to the four Catppuccin flavors. It is version-specific: when upgrading mdBook,
  regenerate it and re-apply that change.
- `catppuccin.css` — [catppuccin/mdBook](https://github.com/catppuccin/mdBook) **v4.0.0**, MIT
  licence, unmodified (sha256 `e08be6a90adf39229cc7a3c08460f91bb238e14376e7de87102085cf3affa7ff`).
- `site.css` — project layout (hero, gallery), built on mdBook's CSS variables so that it follows
  the active flavor.
