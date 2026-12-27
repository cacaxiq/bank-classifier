---
id: T-008
title: Application shell, formatting module and first-account screen
spec: SP-002
story: S-001
owner: dev-frontend
status: done
depends_on: [T-006, T-007, T-040]
date: 2026-12-26
---

# T-008 Application shell, formatting module and first-account screen

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Implement the tokens and base components of the design system in `web/src/components`, the shell with navigation and one page heading per screen.
- `web/src/format`: money, date and month formatting exactly as SP-002 Behavior 9 — the product's own formatter, not the browser's pt-PT number format.
- First-run screen and the home screen listing accounts (Behavior 10), through the API client; validation and error messages from the catalogue. `unexpected_error` shows the generic message of Behavior 10.
- Nothing is kept in the browser between runs (Behavior 1d).

## Contracts and boundaries

- Consumes: `POST /api/accounts`, `GET /api/accounts` (generated types).
- Creates: shell, components, `format` module, screens `first-run` and `home`.

## Acceptance criteria covered

S-001/AC-1, SP-002/TC-5.

## Required tests

- Unit: formatters (TC-5 and edge cases: negative, zero, six and seven digits); form validation.
- UI: S-001/AC-1 from a fresh data folder in three engines.
- Accessibility: axe on both screens; keyboard-only creation; error announced and linked to its field.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**Done (2026-12-27).**
- `web/src/format`: money, counts, dates and months. `formatCount` serves the number of movements.
- `web/src/api/client.ts`: `listAccounts`, `createAccount`, `ApiFailure` with the code; types regenerated from the contract.
- `web/src/screens/FirstRunScreen.tsx`, `HomeScreen.tsx`; the shell is around every screen after the session check. `useFocusMain` in `Shell.tsx` moves the focus when a screen changes without a change of address. `Loading.tsx` shows only after 400 ms.
- Local fonts active in `web/src/styles.css`. `web/src/react.d.ts` was already removed by T-007. New texts: `loading`, `months`, `errors.retry`; `home.ready` removed with the screen that used it.

**Tests.** `pnpm --dir web test --coverage`: 234 passed, 100% of lines. `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 12 passed (4 new in `web/e2e/first-account.spec.ts`: S-001/AC-1 on a fresh folder, keyboard only, name taken in another window, both screens in light and dark at 1280 and 320 px with axe). `gallery:test`: 8 passed. Lint, type check and `scripts/secret-scan` clean. The release executable was built and run in a copy of the tree in a temporary folder, so `backend/target/release/bank-classifier` (the published one, running on port 8765) was not replaced. Before running `pnpm --dir web e2e` in this tree, build both parts (`verify.build`).

**Used by script in Chromium, screenshots looked at:** first run, empty, over-long and taken names, a failure (simulated answer `500`), a list that cannot be read (simulated), creation, reload. Images: `.develop/cycles/02/evidence/fe-01` to `fe-05`. In `fe-04` and `fe-05` two of the three accounts were created through the API.

**Not verified** — Firefox and WebKit (not installed), so "three engines" is met in one. A real screen reader.

**Skipped or deviated**
- After the first account there is no way in the interface to create another: SP-011 brings it. A duplicate name can only be met with two windows open.
- `422 validation_failed` shows "Indique um nome para a conta.": the length is checked before sending, so what is left is a name with nothing readable, such as only accents.
- Proposal for `config.yml`, not edited: add `&& pnpm --dir web gallery:test` to `verify.test`.

**Only the user can do** — none.
