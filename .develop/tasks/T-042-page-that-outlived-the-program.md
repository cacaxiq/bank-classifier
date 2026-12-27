---
id: T-042
title: Page that outlived the program
spec: SP-003
story: S-001
owner: dev-frontend
status: done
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

### Done

- `web/src/api/client.ts`: a request without an answer, or with `session_required`, asks `GET /api/session` once; requests that fail together share the question. `onSessionLost` tells `App.tsx`, which replaces the whole page. The screens still see only `unexpected_error`.
- `NotRespondingScreen` with the new texts and no button; `Screen` puts the focus on its heading, and its bar is now a `header` (axe found the name of the product outside any landmark). Generic message changed.

### Tests

- `pnpm --dir web lint`, `typecheck`: clean. `pnpm --dir web test`: **276 passed**; coverage 100% of lines, 96.23% of branches.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: **25 passed**, and again with each test three times (75). It ran in a copy of the working folder with a release build of its own, so as not to replace the files the back-end dev was using. `gallery:test`: **8 passed**.
- New: `e2e/stopped-program.spec.ts` (TC-5: first run, home screen, step 2 of an import, a request that fails while the program answers), `e2e/checks.ts` (shared checks). Changed: the tests with the old wording, and `HomeScreen.test.tsx`, whose stand-in now answers the session question.

### Not verified
- Firefox and WebKit: not installed here.

### Skipped or deviated
- An answer that is not of the API (for example HTML of another program on that address) also asks the question. The spec names only "no answer" and `session_required`.

### Only the user can do
- None.
