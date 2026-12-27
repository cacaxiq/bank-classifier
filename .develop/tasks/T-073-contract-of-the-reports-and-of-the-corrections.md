---
id: T-073
title: Contract of the reports and of the corrections
spec: SP-019
story: 
owner: dev-backend
status: done
depends_on: []
date: 2026-12-27
---

# T-073 Contract of the reports and of the corrections

Spec: [[SP-019-corrections-after-the-card]]

## What to do

First of the cycle: the other tasks wait for it. The contract of SP-019, SP-012 and SP-013, from the code, and then the generated types (`pnpm --dir web api:types`).
- SP-019: `ImportPreview.found_in_other_account` with `confirmation_required`, `import_id`, `import_file_name`, `imported_at`; in `OlderCardPayments`, the three fields of the card optional.
- SP-012: `GET /reports/months` (`listMonthsWithData`, `MonthsWithData`); `Group` (`group_id`, `name`, `transaction_count`, `total_cents`); `Summary.top_spending_groups` of at most 10; `group_id` and `404` on `listTransactions`.
- SP-013: `GET /reports/evolution` (`getEvolution`, `Evolution`, `EvolutionPoint`), Behavior 1.
- The routes behind the protection that exists, with their parameters checked, and the empty modules of `core/reporting` that T-030 and T-033 fill, wired. **Until those tasks**: no months, no points, no groups; a `group_id` answers `404`; `confirmation_required` is `true` whenever the field is there today, with the newest import of that account; the card fields are always there.
- Say in the notes "the contract is ready", with what the front end needs to know.

## Contracts and boundaries

- The only task that changes the contract until T-022 (SP-008), which starts after it. It owns `web/src/api/schema.gen.ts` and `web/src/api/client.ts` for the three reading functions (`listMonths`, `getEvolution`, `group_id` and the other filters of `listTransactions`); nothing else in `web/`.
- Works in `importing/imports_http.rs`, `reporting/http.rs`, `platform/http.rs`. Finishes there before T-074 and T-076 start.
- No migration, no new dependency.

## Acceptance criteria covered

None alone: the base of SP-019, SP-012 and SP-013.

## Required tests

- Contract test; each parameter with a value that is not accepted (`422`); the new routes without the token and from another origin; no free text in a query parameter.

## Delivery notes

**The contract is ready (2026-12-27).** It covers SP-019, SP-012 and SP-013; no other change is planned in this cycle. SP-008 is not in it.

What changed in `contracts/openapi.yaml`, and what the front end needs to know:

- **`ImportPreview.found_in_other_account`** has five more fields, all always there: `confirmation_required`, `import_id`, `import_file_name`, `imported_at` and **`import_row_count`**, asked for by the coordinator during the task because the text "A maior parte delas entrou…" of SP-019 Behavior 3 needs it: from 1 to `row_count`, how many of the rows found came with that import. The field can now be there without a confirmation: only `confirmation_required: true` leads to `409`.
- **`OlderCardPayments`**: `card_account_id`, `card_account_name` and `card_first_movement_date` are optional and come together. Without them, the text that names no card.
- **`listMonthsWithData`**: `GET /reports/months?account_id=` → `{ months: ["2026-03", …] }`, the newest first.
- **`Summary.top_spending_groups`**: at most 10 of `Group` (`group_id`, `name`, `transaction_count`, `total_cents`, positive). The list behind one: `group_id`, `direction=out`, `counted_as=counted`, and the same period and account.
- **`listTransactions`** takes `group_id`, with any other filter and both orders; `404 not_found` when no movement has that id.
- **`getEvolution`**: `GET /reports/evolution?from=&to=&account_id=&category_id=` → `points`, the oldest first. Without data and without a range: an empty list. `category_*` only with `category_id`; `category_change_cents` absent in the first point, `category_change_basis_points` also when the total before is zero. `422 validation_failed`: `from` after `to`, more than 60 months, a category of internal transfers, "Por categorizar" or unknown.

T-074, T-076, T-030 and T-033 are in review too: every answer is the real one.

**`web/src/api/schema.gen.ts` and `web/src/api/client.ts` were not touched by this task**: the brief of this work keeps `web/` to the front-end devs, as in T-055. They generated the types and wrote the reading functions; `api:check` agrees with the contract.

### Files
- `contracts/openapi.yaml`; `backend/app/src`: `reporting/http.rs`, `importing/imports_http.rs`, `importing/store.rs`, `platform/contract.rs`; `backend/core/src`: `reporting/{mod,evolution,groups,months,summary,transactions,card_payments}.rs`, `importing/{mod,import,elsewhere}.rs`.
- Tests: `sp019_contract.rs` (new), `sp001_contract.rs`, `sp004_contract.rs`, `sp011_other_account.rs`, `main.rs`.

### Tests
- `sp019_contract.rs`: 5 tests, 4 seen to fail before the routes existed; the one of the protection passed at once, because every address under `/api` is behind it. The contract test failed until the file was written. The full suite is reported in T-033.

### Not verified
- None.

### Skipped or deviated
- The generated types and the reading functions of `web/`, as said above.
- `import_row_count` was not in version 1 of SP-019; version 2 has it.

### Only the user can do
- None.

### Changed after review, QA and security (cycle 08) — **the contract is ready again**

`contracts/openapi.yaml` changed; run `pnpm --dir web api:types`. Both answers are the real ones.

- **`Account.first_movement_date` and `last_movement_date`**: of the movements the account has now; both absent without movements. The line "Cartão desde…" takes the date from here (`listAccounts`), and no longer from `older_card_payments`.
- **`FoundInOtherAccount.import_count`** (always there, at least 1): how many imports of that account hold any of the rows found. When it is 1, `import_row_count` equals `row_count`. An equal movement held by two imports counts in both.
- Not in the contract file: a row with a date before 1990-01-01 or more than one year after today now has `reject_reason: date_unreadable` (T-074).
