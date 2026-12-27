---
id: T-003
title: Interface skeleton, token handling and test harnesses
spec: SP-001
story: 
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
