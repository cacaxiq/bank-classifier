---
id: SP-001
title: Foundation — walking skeleton, protected local API and local pipeline
type: foundation
status: pending          # pending | in progress | accepted
order: 1
wave: 1
depends_on: []
story:
owners: [infra, dev-backend, dev-frontend]
priority: 1
estimate: L
change:
version: 1
external:
date: 2026-12-26
---

# SP-001 Foundation — walking skeleton, protected local API and local pipeline

## Goal

A commit on `main` goes, by one script, from a clean checkout to the product running on this computer: one Rust executable on the loopback address that serves the built React interface and a health endpoint, protected by the start-up token, with every `verify` command, both scans and the test harnesses in place. No feature yet.

## Scope

Included: repository skeleton; settings; loopback refusal; request protection (`Host`, `Origin`, start-up token, response headers, body limits); the logging function and panic hook; `GET /api/health` and `GET /api/session`; the contract file and contract test; the interface skeleton in pt-PT with token handling; unit, business, end-to-end and accessibility harnesses; `scripts/start`, `scripts/pipeline`, `scripts/secret-scan`, `scripts/dependency-audit`; the single environment `local`.

Not included: the store, migrations and starting data (SP-002); any screen with data; a hosted pipeline or a remote (ADR [[0009-local-delivery-pipeline-as-a-local-script]]). `config.yml` (`verify`, `deploy`, `tools`, `infra`) was already written by the architect — this spec makes those commands real, it does not edit them.

## Behavior

Read [[architecture]] sections 3.1, 5, 6, 7, 8, 9.1, 9.3, 10.1 (column `rust`) and ADRs [[0001-local-web-application-on-loopback]], [[0007-protect-the-loopback-api-from-other-web-pages]], [[0008-technology-stack]], [[0009-local-delivery-pipeline-as-a-local-script]], [[0010-start-up-token-on-the-loopback-api]]. Only dependencies of sections 9.1 and 9.3 may be added; anything else goes back to the orchestrator.

**1. Repository.** Layout of architecture §10.1 (`rust`): `backend/` (cargo workspace: crate `bank_classifier_core` in `core/`, crate `bank-classifier` in `app/`, `deny.toml`, `Cargo.lock`), `web/`, `contracts/openapi.yaml`, `scripts/`, `.gitleaks.toml`, `.gitignore` (build output, `node_modules`, any `data/` or `samples/` folder, `*.sqlite*`, `session.token`, test reports). Both crates carry `#![forbid(unsafe_code)]`. `core` depends only on chrono, thiserror and unicode-normalization. The release profile sets `panic = "unwind"` explicitly. A git repository is created on branch `main`; the first commit waits for the user's yes (`git.commit: ask_first`) — the orchestrator asks.

**2. Settings** (environment only, defaults make it run with none): `BANK_CLASSIFIER_ADDRESS` (default `127.0.0.1`), `BANK_CLASSIFIER_PORT` (default `8765`), `BANK_CLASSIFIER_DATA_DIR` (default: the per-user data folder — Linux `$XDG_DATA_HOME/bank-classifier` or `~/.local/share/bank-classifier`, macOS `~/Library/Application Support/bank-classifier`, Windows `%LOCALAPPDATA%\bank-classifier`). An invalid value stops the start with a logged code and a non-zero exit.

**3. Start-up.** In order: read settings; parse the address as an IP literal and stop with code `listen_address_not_loopback` unless it is a loopback address (`0.0.0.0`, `::`, `localhost` and any other name are refused); create the data folder readable by the owner only; generate the start-up token (two version-4 UUIDs, hex, concatenated); write it to `session.token` in the data folder, owner-only, replacing any previous file; bind; log `app_started` (port only); when standard output is a terminal, print `http://127.0.0.1:<port>/#token=<token>` with a line in pt-PT saying to open it — otherwise print nothing with the token. On a clean stop (interrupt signal) remove `session.token`.

**4. Requests.** Checks run before any handler, in this order; each failure is `application/problem+json`:
- `Host` is not `127.0.0.1:<port>` or `localhost:<port>` → `403 request_refused`.
- Method other than `GET`/`HEAD` and `Origin` missing or not `http://127.0.0.1:<port>` / `http://localhost:<port>` → `403 request_refused`.
- Path under `/api` other than `GET /api/health`, and no `Authorization: Bearer <token>` equal to the start-up token (constant-time comparison; a token in the query string is ignored) → `401 session_required`.
- Body over 16 kB, or a body whose `Content-Type` is not `application/json` → `413` / `415` with `validation_failed`. (Upload routes get their own limits in SP-003.)
- Unknown `/api` path → `404 not_found`. Any other path serves the embedded interface (`index.html` for unknown paths, so screen addresses work).

Every response carries `X-Content-Type-Options: nosniff`, `Cross-Origin-Resource-Policy: same-origin`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY` and `Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`; `/api` responses also `Cache-Control: no-store`. No cross-origin header is ever sent. No OpenAPI or documentation endpoint is served.

**5. Endpoints.** `GET /api/health` → `200 {"status":"ok"}` (no token needed, no other information). `GET /api/session` → `204` with a valid token, `401 session_required` otherwise.

**6. Logging.** One function writes one JSON line to standard output: `event` (a fixed name), ids, numbers (counts, positions, durations, status, port) and `cause` — a value of one enumeration. It has no parameter that accepts free text. A panic hook replaces the default and logs `event: panic` with source file and line only. Each request logs method, the matched route template (never the raw path or query), status and duration. The token never reaches a log.

**7. Contract.** `contracts/openapi.yaml` holds `/health`, `/session`, the `Problem` schema with its codes and the bearer scheme. A back-end test generates the document from the code (utoipa) and fails on any difference. Decide here, against the installed utoipa, whether it can sit behind a test-only feature so it is not in the shipped executable; record the answer in the delivery notes. The interface's API types are generated from the file (`openapi-typescript`) and a check fails when the generated file is stale.

**8. Interface skeleton** (`web/`, Vite + React + TypeScript + React Router). All text comes from one typed message catalogue `messages/pt-PT`; no text is written in a component. On load: if the address fragment has `token`, store it in `sessionStorage` and remove the fragment with `history.replaceState`; call `GET /api/session`. Three states: valid → a home screen with the product name "Classificador Bancário" as the page heading and the sentence "A aplicação está pronta."; `401` or no token → only the screen "Abra a aplicação a partir do endereço mostrado no arranque." with the hint that the address is shown by the start command; no answer → "A aplicação deixou de responder — volte a iniciá-la." One API client module adds the `Authorization` header; components never call `fetch` directly. `<html lang="pt-PT">`; a lint rule forbids `dangerouslySetInnerHTML`.

**9. Test harnesses.**
- Back-end business tests build the application through one helper that takes a temporary folder and a free port; nothing else can construct it in tests.
- End to end (Playwright, three engines): global set-up builds nothing itself; it starts the release executable with `BANK_CLASSIFIER_DATA_DIR` = a new temporary folder and port `18765`, and **fails before starting if the resolved data folder equals the default per-user folder**. It reads the token from `session.token` in that folder. Every request to a host other than the loopback address fails the test (network blocked). The accessibility run (`pnpm --dir web e2e:a11y`) scans each screen with axe and fails on a serious or critical violation.
- Coverage thresholds of 80% lines in both `cargo llvm-cov` and vitest.

**10. Scripts** (plain `sh`, in `scripts/`).
- `start`: runs `backend/target/release/bank-classifier`; if it is missing, says which command builds it.
- `secret-scan`: as architecture §6 — gitleaks with `.gitleaks.toml` (default rules plus Portuguese IBAN, 16-digit card number, 9-digit tax/phone number in data-like files; allow-list for the impossible synthetic values) and the check that no `.csv`, `.xls` or `.xlsx` is tracked outside `backend/app/tests/fixtures` and `web/e2e/fixtures`.
- `dependency-audit`: as architecture §6 — `cargo deny check advisories licenses sources` with a fetched database, printing its commit and date; exit non-zero when the database is missing, was not fetched or is older than 7 days; then `pnpm --dir web audit --audit-level high`. `deny.toml`: explicit licence allow-list, crates.io as the only source, warn on unmaintained.
- `pipeline`: from a clean checkout of the commit (a temporary `git worktree` or clone, not the working folder): install with frozen lock files; run every `verify` command of `config.yml` in the order build, lint, typecheck, test, secret_scan, dependency_audit; run `sh .develop/team/scripts/ledger.sh verify` and `sh .develop/team/scripts/audit.sh`; stop the previous instance **only if this script started it** (process id recorded in the data folder); start the new one on the default data folder; smoke check — health answers, `/api/session` without token is `401`, with the token from `session.token` is `204`, `/` returns the interface; write the result to the cycle's `deploy.md`. It stops at the first failure and never prints the token.

**11. Tools on the machine.** Present: cargo/rustc with clippy and rustfmt, a C compiler, Node.js 22, pnpm, git. To install: the `llvm-tools` component, cargo-llvm-cov, cargo-deny, gitleaks, the Playwright browsers. Record the installed versions. If the advisory database cannot be fetched from this machine (the audit saw `github.com/rustsec/advisory-db` refused by the session's network), the dependency audit is reported **not run**, the foundation gate stays open and the step is listed under "Only the user can do" — it is never made to pass offline.

**12. Cost check.** Report the wall time of a cold build, of one test cycle and the tokens spent on the back-end tasks, for the comparison promised in architecture §11.

## Acceptance criteria

Technical criteria (the foundation has no story).

- **SP-001/TC-1** — Given a clean checkout of `main`, When `sh scripts/pipeline` runs, Then every `verify` command passes, the product is running at `http://127.0.0.1:8765` and the smoke check is recorded in `deploy.md`.
- **SP-001/TC-2** — Given the address setting `0.0.0.0`, `::` or `localhost`, When the process starts, Then it exits with a non-zero code and logs `listen_address_not_loopback`.
- **SP-001/TC-3** — Given the running product, When a request arrives with a foreign `Host`, or a changing request with a foreign or missing `Origin`, Then it is refused with `403`.
- **SP-001/TC-4** — Given the running product, When `/api/session` is called with no token, a wrong token or the token in the query string, Then the answer is `401 session_required`; with the token of `session.token` it is `204`; `GET /api/health` answers `200` without a token.
- **SP-001/TC-5** — Given any response, Then it carries the headers of Behavior 4, and no `/api` response is cacheable.
- **SP-001/TC-6** — Given a refused request, an unknown route and a provoked panic, When standard output and standard error are captured, Then they contain no token, no raw path or query and no library error text — only event names, numbers and codes.
- **SP-001/TC-7** — Given the address printed at start-up, When it is opened in each of the three browser engines with the network blocked, Then the home screen is shown in pt-PT, the token is no longer in the address, no request leaves the loopback address and the accessibility scan reports no serious violation; opened without the fragment, only the "open from the start-up address" screen appears.
- **SP-001/TC-8** — Given the end-to-end harness is pointed at the default data folder, When it starts, Then it fails before the application is started.
- **SP-001/TC-9** — Given the advisory database is missing or older than 7 days, When `sh scripts/dependency-audit` runs, Then it exits non-zero; given a tracked file containing `PT50` followed by 21 digits, or a `.csv` outside the fixture folders, When `sh scripts/secret-scan` runs, Then it exits non-zero.
- **SP-001/TC-10** — Given the running API, When the contract test runs, Then the generated document equals `contracts/openapi.yaml`, and no request to the product returns an OpenAPI or documentation page.

## Contracts and data

- `contracts/openapi.yaml`: `GET /health`, `GET /session`, schema `Problem` (codes `session_required`, `request_refused`, `not_found`, `validation_failed`), bearer security on everything but `/health`.
- Files in the data folder: `session.token` (owner-only), the pipeline's process-id file. No store yet.
- Settings: `BANK_CLASSIFIER_ADDRESS`, `BANK_CLASSIFIER_PORT`, `BANK_CLASSIFIER_DATA_DIR`.

## Tasks

- [[T-001-repository-skeleton-scans-and-pipeline-scripts]] — infra
- [[T-002-process-skeleton-request-protection-and-logging]] — dev-backend
- [[T-003-interface-skeleton-token-handling-and-test-harness]] — dev-frontend
- [[T-004-local-environment-and-first-pipeline-run]] — infra

## Tests

- Unit: address parsing and loopback judgement; constant-time comparison; the logging function accepts no free text; message catalogue completeness; fragment handling in the interface.
- Business (through the real HTTP adapter): TC-2 to TC-6, TC-10.
- UI and accessibility: TC-7 in three engines; TC-8 for the harness guard.
- Pipeline: TC-1 and TC-9 exercised by running the scripts, results in the delivery notes.

## Depends on

Nothing. Everything else depends on it.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
