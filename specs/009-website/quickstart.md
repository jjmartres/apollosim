# Quickstart: validate the website

1. **Local build and check**: `scripts/site.sh` → exit 0; `site/book/index.html` exists.
2. **Red link check**: add `[x](nope.md#missing)` to `site/src/guide.md`, run `scripts/site.sh` → exit ≠ 0
   naming the link; revert.
3. **No duplication**: `git ls-files site | grep -E 'generated|screenshots|book/'` → empty;
   `git status --ignored site` lists them as ignored after a build.
4. **Generated pages follow the files**: append a line to `CHANGELOG.md`, rebuild, find it in
   `site/book/changelog.html`; revert.
5. **Themes**: the theme menu of `site/book/index.html` holds *Auto* (system preference) and the four
   flavors `latte`, `frappe`, `macchiato`, `mocha`, nothing else; `default_light_theme = "latte"` and
   `default_dark_theme = "mocha"` present.
6. **Preview**: `scripts/site.sh serve`, check pages visually in light and dark.
7. **CI**: `Site` check green on the PR; no deploy job ran for the PR.
8. **Before merge** (so that the merge's deploy succeeds): `scripts/enable-pages.sh`. **After merge**:
   the deploy of the merge commit on `main` is green; the site answers at
   `https://jjmartres.github.io/apollosim/`; `scripts/protect-main.sh` lists 11 checks including
   `Site`.
