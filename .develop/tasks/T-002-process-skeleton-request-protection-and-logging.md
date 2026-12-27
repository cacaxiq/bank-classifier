---
id: T-002
title: Process skeleton, request protection, start-up token and logging
spec: SP-001
story: 
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-001]
date: 2026-12-26
---

# T-002 Process skeleton, request protection, start-up token and logging

Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]

## What to do

Build the executable `bank-classifier` (crate `app`) and the empty `core` crate, test-first, as SP-001 Behavior 2 to 7:
- settings from the environment with defaults; refusal to start on a non-loopback address (IP literal only);
- data folder owner-only; start-up token generated, written to `session.token`, printed with the address only when standard output is a terminal, removed on a clean stop;
- the request checks in the stated order (`Host`, `Origin`, token, body limits and content type), the response headers, the embedded interface with the fallback to `index.html`, `404` for unknown `/api` paths;
- `GET /api/health`, `GET /api/session`;
- the logging function (fixed event names, ids, numbers, cause codes from one enumeration — no free-text parameter) and the panic hook;
- `contracts/openapi.yaml` for these two operations and the contract test; decide and record whether utoipa can sit behind a test-only feature;
- the business-test helper that builds the application on a temporary folder and a free port.
Verify axum, utoipa and rust-embed against the installed versions, not from memory. Report the cold-build time, one test-cycle time and anything that made the Rust cycle slow (Behavior 12).

## Contracts and boundaries

- Creates: `GET /api/health`, `GET /api/session`; `Problem` with codes `session_required`, `request_refused`, `not_found`, `validation_failed`; `contracts/openapi.yaml`.
- Ports and modules: `platform` (composition root, settings, request protection, logging, embedded interface). Dependency rule: `core` lists only chrono, thiserror, unicode-normalization.
- Boundary with T-003: the interface is whatever `web/dist` holds at build time; the token reaches it only through the address fragment.

## Acceptance criteria covered

SP-001/TC-2, TC-3, TC-4, TC-5, TC-6, TC-10.

## Required tests

- Unit: address parsing and loopback judgement; constant-time comparison; logging function.
- Business, one per criterion named above, through the real HTTP adapter (axum-test), names carrying the criterion id.
- Coverage ≥ 80% lines (`cargo llvm-cov`). Report the commands and their real output.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
