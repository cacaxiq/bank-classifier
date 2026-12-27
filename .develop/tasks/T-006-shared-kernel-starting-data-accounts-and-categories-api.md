---
id: T-006
title: Shared kernel, starting data, accounts and categories API
spec: SP-002
story: S-001
owner: dev-backend
status: done
depends_on: [T-005]
date: 2026-12-26
---

# T-006 Shared kernel, starting data, accounts and categories API

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `core/shared`: `Money`, `Direction`, `Month`, `OwnerId`, `normalize` (SP-002 Behavior 4), test-first. Replace `chrono` by `time` in `core` ([[0013-date-library-time-instead-of-chrono]]).
- `CurrentOwner` (the local owner) and owner scoping in every repository method; the two-owner test.
- Starting data: the file `starting-data.pt-PT.json` with the 27 categories and the rule list of Behavior 6, **in the order given there**; `StartingDataSource`; loading when the owner has no category, rules with `sequence` 1 to *n* in the order of the file.
- Use cases and HTTP: `CreateAccount`, `ListAccounts`, `ListCategories`; health reporting the store. Failures of the store are answered with `unexpected_error` (T-038) and logged with their cause.
- Extend `contracts/openapi.yaml` and keep the contract test green.

## Contracts and boundaries

- Creates: `POST /api/accounts`, `GET /api/accounts`, `GET /api/categories`; schemas `Account`, `AccountInput`, `Category`; code `name_taken`.
- Ports: `AccountRepository`, `CategoryRepository`, `RuleRepository`, `StartingDataSource`, `CurrentOwner`, `Clock`, `IdGenerator`.
- The rule list is copied from SP-002 Behavior 6 as it is. A missing merchant is a note for the architect, never an addition; nothing is added from a real statement.

## Acceptance criteria covered

S-001/AC-1 (API side), SP-002/TC-1, TC-3, TC-4, TC-6, TC-8.

## Required tests

- Unit: kernel types and `normalize`; starting-data validity (format, category keys, rule text length, specific before general — with a broken file that must fail); TC-8 with the list of common names.
- Business: TC-1, TC-3, TC-4, TC-6; account validation; health `503` with the store unavailable.

## Delivery notes

### For the front end (T-008, T-040)

- `web/src/api/schema.gen.ts` **must be regenerated** (`pnpm --dir web api:types`) from the new `contracts/openapi.yaml`; until then `pnpm --dir web typecheck` fails. Not done here: `web/` is being changed by others.
- New: `GET /api/accounts` and `GET /api/categories` (plain arrays, ordered by name without case or accents), `POST /api/accounts` (`201` with the account). Codes `name_taken` (409), `validation_failed` (422, also for an empty name), `unexpected_error` (500 anywhere; also on `/api/health` with 503).
- The name comes back trimmed. A name made only of accents is refused like an empty one.
- `font-src 'self'` is now in the content security policy, so the local fonts of the design system load.

### Done

- `core`: `shared` (`Money`, `Direction`, `Month`, `OwnerId`, `normalize`), `ports` (`CurrentOwner`, `Clock`, `IdGenerator`, `StoreFailure`), `importing` (account, `CreateAccount`, `ListAccounts`, `AccountRepository`), `categorization` (categories, rules, starting data and its check, `ListCategories`, `LoadStartingData`, their ports). `time` replaces `chrono`.
- `app`: `platform/application.rs` (local owner, clock, ids; runs a use case in one unit of work on a blocking thread), `importing/` and `categorization/` (HTTP and store adapters), `starting_data/starting-data.pt-PT.json` (27 categories, 171 rules, made by script from the table of the spec), loaded in step 6 of the start.
- Asked for by the orchestrator during the task: `font-src 'self'` in the policy of `platform/http.rs`, with the header test `sp001_tc5_…` extended first and seen failing.

### Tests

- `cargo test --manifest-path backend/Cargo.toml --workspace`: **59 unit** (44 in `app`, 15 in `core`) and **58 business** tests pass; 1 ignored on purpose (it rewrites the contract file). Three of the 58 are only the child processes other tests start. `cargo llvm-cov`: 98.41% of lines. fmt and clippy with `-D warnings` clean. `scripts/secret-scan` passed, with the new files still not staged.
- New: `tests/business/sp002_api.rs` and unit tests beside the code. The TC-8 list holds more than 100 names.
- Release executable run on a temporary folder: account created, same name refused, 27 categories, account still there after a restart, both stops with exit code 0. The published executable and the running instance were not touched.

### Not verified
- Windows and macOS. The interface against the new API (T-008).

### Skipped or deviated
- `chrono` is gone from `core` and from the product, but **stays in `backend/Cargo.lock`**: axum-test (tests only) requires it through expect-json, with no feature to turn it off. The audit warning about it therefore remains; ADR 0013 expects otherwise. For the architect.
- New log causes beyond the spec's list: `name_taken`, `validation_failed`, `starting_data_invalid`.
- The check of the starting data also runs when it is loaded, so an invalid file stops the first start instead of being stored.
- The ADR 0007 and architecture §7.4 texts of the policy do not have `font-src` yet. For the architect.
- `500` is not listed per operation in the contract, as in architecture §3.2.

### Only the user can do
- None.
