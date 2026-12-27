---
id: T-086
title: Contract of cycle 10
spec: SP-021
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-086 Contract of cycle 10

Spec: [[SP-021-last-corrections]]

## What to do

First of the cycle: four tasks wait for it. `contracts/openapi.yaml` from the code, the generated types (`pnpm --dir web api:types`) and the functions of `web/src/api/client.ts`:
- **SP-021**: `AccountBehind.unmatched_payment_date` (optional); `Evolution.months_without_checking` (always there).
- **SP-009**: `listGroups` (`GET /api/reports/groups`), `GroupPage`; in `Group`, also inside `top_spending_groups`: `rule_text`, `average_cents`, and `category_id` with `category_name`, together or absent.
- **SP-005**, "Contracts and data": `readable_row_count`, `header_candidates`, `file_kind` with `xlsx` and `xls`; `header_row` in the preview request; `amount_mode: debit_credit` with `debit_column` and `credit_column`; `debit_and_credit_both_filled`; the codes `header_missing` and `debit_credit_columns` (422), with their lines in `logging.rs` and `refusal_text.rs` when the closed lists ask for them.
- **Until the task that fills each one:** `unmatched_payment_date` absent; `months_without_checking` empty; the groups an empty page, with the parameters checked; `rule_text` and `average_cents` can be calculated at once, or be the whole description and the total; `header_candidates` empty; `readable_row_count` the number of rows read; `debit_credit` answers `422 mapping_invalid`, as today.
- Say in the notes "the contract is ready", with what the front end needs to know.

## Contracts and boundaries

- Works in the contract, `platform/http.rs`, `platform/contract.rs`, `reporting/http.rs`, `importing/http.rs`; in `web/`, only `schema.gen.ts` and `api/client.ts`. Leaves `reporting` to T-087 and `importing` to T-051 when it ends. No migration.

## Acceptance criteria covered

None alone: the base of SP-021, SP-009 and SP-005. SP-009/TC-1, the part of the contract.

## Required tests

- Contract test; the new route without the token and from another origin; each value that is not accepted (`422`); no free text in a query parameter.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
