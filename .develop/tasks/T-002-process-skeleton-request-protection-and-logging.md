---
id: T-002
title: Process skeleton, request protection, start-up token and logging
spec: SP-001
story: 
owner: dev-backend
status: done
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

**Done.** `backend/` as Behavior 2 to 7, `contracts/openapi.yaml`, business-test helper `bank_classifier::testing` (refuses any folder outside the temporary one). Work found on disk was reviewed and kept, with these corrections:
- the release build did not compile: axum's `matched-path` feature was missing and only test builds got it through axum-test. It adds no crate;
- a setting that is not valid text was silently replaced by the default; it is now refused;
- dead-code warning in the contract module; the contract file and all business tests were missing.

**utoipa** sits behind the feature `test-support`, enabled only by a self dev-dependency: `cargo tree -e normal` and the strings of the release executable contain no utoipa. R16 (utoipa-axum) was not needed.

**Tests:** `cargo test --manifest-path backend/Cargo.toml --workspace` — 29 unit and 20 business tests pass (one of the 20, `panic_child`, is the process the panic test starts); 1 ignored on purpose: it rewrites the contract file. Coverage 98.01% of lines (`cargo llvm-cov`). fmt and clippy with `-D warnings` clean.

**Cost check (4 cores, crates already downloaded):** interface + release executable from nothing 19 s; release rebuild after a change 2.4 s; tests from nothing 27 s; one test cycle after a touch 1.1 s. Nothing slowed the cycle. Tokens: not measurable from inside the agent.

### Not verified
- macOS and Windows.

### Skipped or deviated
- axum feature `matched-path`, not named in R1 (same crate, no new dependency): it gives the route template for the log.
- The unused-dependency lint of cargo is off for the workspace: `core` lists its three approved crates before any code uses them.
- A request refused before routing is logged with route `unmatched` plus its cause. A request the HTTP library cannot parse gets the library's own empty `400`, without the headers of Behavior 4.
- For the architect: the token file is written before the port is bound (order fixed by Behavior 3), so a second start on the same data folder replaces and then removes the token file of the instance already running. That instance keeps working for tabs already open, but its address can no longer be read. Binding first would fix it.
- For the architect: a loopback address such as `127.0.0.2` is accepted (Behavior 3) but every request to it is refused by the `Host` rule (Behavior 4).

### Only the user can do
- None.
