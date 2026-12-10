## Story

Closes APS-<n> — spec: `specs/<nnn>-<slug>/`

## Summary

<!-- What changed and why. -->

## Constitution checklist

Tick each item, or write N/A with a short reason.

- [ ] **I** Historical fidelity — behaviour traced to primary sources cited as in [`docs/sources.md`](https://github.com/jjmartres/apollosim/blob/main/docs/sources.md#citing-sources); simplifications documented
- [ ] **II** Layered architecture — no TUI dependency in sim/AGC; the computer only through `Agc`
- [ ] **III** Deterministic simulation — fixed step, seeded randomness, reproducible runs
- [ ] **IV** Test-first — tests written first; unit / snapshot / golden tests as relevant
- [ ] **V** Performance budget — ≥ 30 FPS at 160×48; rendering decoupled from simulation
- [ ] **VI** Accessibility & theming — theme colours only, no-Nerd-Font fallback, not colour alone
- [ ] **VII** Quality gates — fmt, clippy `-D warnings`, tests, MSRV 1.89; no unjustified `unsafe`
- [ ] **VIII** Conventions — English, Conventional Commits with `Refs: APS-n`, no attribution trailers
- [ ] **IX** Portability — works on Linux, macOS and Windows
- [ ] **X** Coverage — line coverage stays above 90%
- [ ] **XI** Documentation — rustdoc, user docs and website updated in this PR

## Release hygiene

- [ ] `CHANGELOG.md` `[Unreleased]` updated (user-visible changes)
- [ ] Screenshots regenerated (UI changes)

## Notes for reviewers

<!-- Optional. -->
