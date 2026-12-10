# Contract: pull request template

`.github/pull_request_template.md` MUST contain:

1. **Story** — `Closes APS-n` / `Refs: APS-n` line and link to the spec folder.
2. **Summary** — what changed and why.
3. **Constitution checklist** — one checkbox per principle, each phrased as a verifiable statement
   or "N/A":
   I Historical fidelity (sources cited, simplifications documented) · II Layered architecture ·
   III Deterministic simulation · IV Test-first · V Performance budget · VI Accessibility &
   theming · VII Quality gates · VIII Conventions · IX Portability · X Coverage > 90% ·
   XI Documentation and website.
4. **Release hygiene** — CHANGELOG `[Unreleased]` updated (if user-visible); docs and website
   updated; screenshots regenerated if the UI changed.
5. **Notes for reviewers** — optional.
