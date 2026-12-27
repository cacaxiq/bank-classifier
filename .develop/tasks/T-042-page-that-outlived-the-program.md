---
id: T-042
title: Page that outlived the program
spec: SP-003
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-042 Page that outlived the program

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

SP-003 Behavior 10, in `web/src/api/client.ts` and `App.tsx`, so that no screen handles it: one question to `GET /api/session` when a request has no answer or is `session_required`, and the whole page replaced when the session is lost. New texts in the catalogue: the screen "A aplicação deixou de responder." and the generic message.

## Contracts and boundaries

- Consumes: `GET /api/session`. No new endpoint, nothing stored in the browser.
- `ApiFailure('unexpected_error')` keeps its meaning for the screens.

## Acceptance criteria covered

SP-003/TC-5 (first run and home screen; the import step is proved in T-043).

## Required tests

- Unit: the three answers of the session; one question even when several requests fail together; focus on the new heading.
- UI: first run and home screen open, the program stopped, an action, the program started again on the same data folder, the same page used again, then the new address opened. Tests that expect the old wording are changed.
- Accessibility: axe on the new screen.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
