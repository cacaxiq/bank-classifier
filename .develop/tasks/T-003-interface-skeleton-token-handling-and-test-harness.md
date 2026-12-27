---
id: T-003
title: Interface skeleton, token handling and test harnesses
spec: SP-001
story: 
owner: dev-frontend
status: done
depends_on: [T-001]
date: 2026-12-26
---

# T-003 Interface skeleton, token handling and test harnesses

Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]

## What to do

Build `web/` (Vite + React + TypeScript + React Router) as SP-001 Behavior 8 and 9:
- typed message catalogue `messages/pt-PT`; no text in components; `<html lang="pt-PT">`;
- one API client module that adds `Authorization: Bearer`; types generated from `contracts/openapi.yaml` with a staleness check;
- boot sequence: token from the fragment → session storage → fragment removed → `GET /api/session`; the three states (home, "open from the start-up address", "stopped answering");
- lint (typescript-eslint, jsx-a11y, the rule forbidding raw HTML insertion), typecheck, vitest with 80% coverage;
- Playwright in three engines: global set-up that starts the release executable on a temporary data folder and port 18765, **fails if the resolved data folder is the default one**, reads the token from `session.token`, and fails any test that makes a request to a non-loopback host; the `e2e:a11y` run with axe.
Package scripts must match `verify` in `config.yml`: `build`, `lint`, `typecheck`, `test`, `e2e`, `e2e:a11y`.

## Contracts and boundaries

- Consumes: `GET /api/session`, `GET /api/health`; `contracts/openapi.yaml`.
- Creates: `web/src/{api,screens,components,format,messages}`, `web/e2e/` with the harness and `web/e2e/fixtures/`.
- No financial data in browser storage; only the token, in session storage.

## Acceptance criteria covered

SP-001/TC-7, TC-8.

## Required tests

- Unit: fragment handling; the three boot states; catalogue completeness.
- UI: TC-7 in Chromium, Firefox and WebKit with the network blocked; TC-8 (the harness refuses the default data folder).
- Accessibility: axe on the home and "open from the start-up address" screens.

## Delivery notes

**Done.** `web/` as Behavior 8 and 9. Beyond the three states: opening the start-up address in a tab that already shows the product changes only the fragment, so the page listens for it and continues.

**Tests:** `pnpm --dir web test --coverage` — 20 pass, 96% of lines. `pnpm --dir web e2e` — 5 pass in Chromium; `e2e:a11y` — 3 pass, no serious or critical violation on the three screens. lint and typecheck clean.

**Checks proven by making them fail:** lint on raw HTML, text in a component, `fetch` outside the client and an image without text; typecheck on a stale `schema.gen.ts`; a test that leaves the loopback address; the harness on `~/.local/share/bank-classifier` (TC-8: refused, folder not created).

### Not verified
- **TC-7 in Firefox and WebKit**: not installed here. Both stay configured and `pnpm --dir web e2e` fails without them; on this machine it was run with `BANK_CLASSIFIER_E2E_ENGINES=chromium`, which prints what was left out.

### Skipped or deviated
- `@types/react` and `@types/react-dom` are not on the approved list and React ships no types. Instead of adding them, `web/src/react.d.ts` declares the small part used. It will not scale to real screens: approval is needed before SP-002.
- Not the newest version: TypeScript 5.9.3 (typescript-eslint and openapi-typescript do not accept 7) and Playwright 1.63.0 (matches the browser on this machine).
- eslint-plugin-jsx-a11y does not declare support for ESLint 10; ESLint 9 is out of support. ESLint 10 is used with the mismatch allowed in `pnpm-workspace.yaml`; its alt-text rule was seen working.
- `web/src/format/` does not exist yet: nothing to format before SP-002.

### Only the user can do
- Approve `@types/react` and `@types/react-dom` (MIT, development only).
