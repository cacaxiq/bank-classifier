---
id: T-040
title: Harness on a free port, planted-worker test and lint gaps
spec: SP-002
story: 
owner: dev-frontend
status: done
depends_on: [T-038]
date: 2026-12-27
---

# T-040 Harness on a free port, planted-worker test and lint gaps

Spec: [[SP-002-store-starting-data-shell-and-first-account]]

## What to do

- `web/e2e/harness.mjs`, `global-setup.mjs`, `test.ts`, `playwright.config.ts`: no port number anywhere, as SP-002 Behavior 1c. `startApplication` returns origin, data folder and the function that stops it, so a test can start its own instance; the shared one is handed over by environment variables. The guard on the default data folder stays. Before the forced kill the harness waits 10 seconds, more than the product's own deadline.
- The test of TC-9, on an instance of its own: start, note the address, stop; a stand-in server of the test takes that address, plants a service worker that records what it sees, and the test checks that it **does** control a page there (otherwise the test proves nothing); start the product again and open its address in the same browser context.
- `web/eslint.config.js`: refuse text inside braces in JSX (`{'Texto'}` and template texts), `fetch` through `window` or `globalThis` and `XMLHttpRequest` outside the API client, `insertAdjacentHTML`, `document.write`, `srcdoc` and the like, and the browser storage of Behavior 1d.

## Contracts and boundaries

- Consumes: `session.address`, `session.token` (T-038). No new dependency.

## Acceptance criteria covered

SP-002/TC-9 (browser part).

## Required tests

- TC-9 in the engines installed; an engine that cannot run service workers under the harness is reported as not verified, never skipped in silence.
- `harness.test.ts` updated: no port passed on, a set `BANK_CLASSIFIER_PORT` ignored, failure when the process ends early.
- Lint: a small set of forbidden snippets that must each be reported, run with the unit tests; the three snippets of the review are in it.
- The SP-001 end-to-end tests pass unchanged in meaning.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**Done (2026-12-27).**
- `web/e2e/harness.mjs`: no port number; port and address settings are not passed on; both session files are read again at each attempt until `/api/session` answers `204`; it fails at once when the process ends; 10 s before the forced kill. `startApplication` returns `origin`, `folder`, `stop`, and takes `dataDir` (`null` = new temporary folder).
- `web/e2e/test.ts`: `application`, `baseURL`, `startupAddress` and `allowedOrigins` are fixtures; `testOnFreshData` gives a test an instance of its own.
- `web/e2e/planted-worker.spec.ts` with `planted-worker.mjs`: TC-9. The test first proves that the worker controls a page of the old address and reads a token there.
- `web/eslint.config.js`: the gaps listed in the task closed, each exception limited to its file. `web/eslint.config.test.mjs`: 42 forbidden snippets (the three of the review included), 4 accepted ones, and the exceptions.
- `web/e2e/start.spec.ts`: same checks; the address comes from the fixture. With T-008 the heading expected after opening is the first-run one.

**Tests.** `pnpm --dir web test`: 234 passed, T-008 included. `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 12 passed (8 of this task and SP-001), with `BANK_CLASSIFIER_PORT=8765` set in one earlier run and ignored; repeated four times, 48 passed. Lint and type check clean. The release executable was built and run in a copy of the tree in a temporary folder, so `backend/target/release/bank-classifier` (the published one, running on port 8765) was not replaced. Before running `pnpm --dir web e2e` in this tree, build both parts (`verify.build`).

**Not verified** — TC-9 and all end-to-end tests in Firefox and WebKit (not installed). Windows and macOS.

**Skipped or deviated** — `harness.test.ts` is now `harness.test.mjs`, and the lint test is `.mjs` too: they use Node modules, and `@types/node` is not an approved dependency. Their content is therefore not type checked.

**Only the user can do** — none.
