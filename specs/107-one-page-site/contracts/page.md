# Contract: the page

- Anchors: `#replay`, `#about`, `#screens`, `#download`, `#controls`, `#learn`.
- Controls: buttons `Play/Pause` (also Space when the replay has focus), `Restart`, speed
  `1×/4×/16×` (radio group), theme toggle (`aria-pressed`).
- Without JS: replay area shows the P64 screenshot of the current system theme; all sections
  readable.
- `scripts/site.sh [check|build|serve]`: same interface as before; output in `site/_site/`.
