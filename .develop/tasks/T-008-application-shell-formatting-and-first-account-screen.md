---
id: T-008
title: Application shell, formatting module and first-account screen
spec: SP-002
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
