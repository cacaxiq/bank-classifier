---
id: T-040
title: Harness on a free port, planted-worker test and lint gaps
spec: SP-002
story: 
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
