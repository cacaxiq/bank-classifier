---
id: T-086
title: Contract of cycle 10
spec: SP-021
story:
owner: dev-backend
status: done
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

**2026-12-27 — the contract is ready.** `contracts/openapi.yaml`, `web/src/api/schema.gen.ts` and `web/src/api/client.ts` have everything of SP-021, SP-009 and SP-005. No migration, no new dependency.

What the front end needs to know:

- **`listGroups`** (`client.ts`, `GET /reports/groups`): `direction` is required (`out` or `in`); `from`, `to`, `account_id` optional; `limit`, `offset`. Answers `GroupPage`, `{ items, total_count }`; `total_count` counts groups. The list behind a group is `listTransactions` with its `group_id`, the same filters and `counted_as: 'counted'`: without it the list also has the internal transfers of the place, and the figures differ.
- **`Group`**: `rule_text` and `average_cents` always there; `category_id` and `category_name` together, or both absent, which means "várias". `rule_text` can be shorter than the 3 characters of a rule, as in the proposal of SP-006.
- **`AccountBehind.unmatched_payment_date`** (`YYYY-MM-DD`): absent without a proof and for a checking account.
- **`Evolution.months_without_checking`** (`YYYY-MM`, the oldest first): always there.
- **`ImportPreview.header_candidates`**: always there, `[{ row_number, cells }]`, digits already replaced by `•`. **`readable_row_count`**: only together with `interpreted_rows`.
- **`previewWithHeader(statement, headerRow)`** is new in `client.ts`; `previewStatement` did not change. `header_row` and `mapping` are not sent together, because a mapping has its own `header_row`: `mapping_invalid`. A `header_row` that is not a whole number from 1 on is `validation_failed`; one that is not a candidate is `mapping_invalid`. An import ignores it.
- **`ColumnMapping`**: `amount_mode` is `signed` with `amount_column`, or `debit_credit` with `debit_column` and `credit_column`; the columns of the other mode are not sent. `positive_is_spending` is sent as `false` with `debit_credit`.
- New values: `file_kind` `xlsx` and `xls`; reject reason `debit_and_credit_both_filled`; codes `header_missing` and `debit_credit_columns` (422).
- The type check of `web/` asks for the new required fields in four data files of tests and of the gallery: `header_candidates` (`gallery/import-samples.tsx`, `ImportScreen.test.tsx`, `ColumnsStep.test.tsx`) and `rule_text`, `average_cents` (`gallery/report-data.ts`). Whoever owns the screen adds them.

**Until the task that fills each one:** the groups are an empty page, with the parameters checked (T-024); `category_id` and `category_name` absent (T-024); `unmatched_payment_date` absent and `months_without_checking` empty (T-087); `header_candidates` empty, so every `header_row` is `mapping_invalid`, and `debit_credit` is `mapping_invalid` (T-016). `rule_text`, `average_cents` and `readable_row_count` are already real.

**For T-015, T-051 and T-016:** `Upload::header_row` is already read in `importing/upload.rs`. Five values that nobody answers yet carry `#[allow(dead_code, reason = "in the contract; T-0xx answers it")]` in `platform/http.rs` and `imports_http.rs`: remove the line when you use the value. The causes `HeaderMissing` and `DebitCreditColumns` are in `logging.rs` and `refusal_text.rs`.

Files: the contract; `platform/http.rs`, `contract.rs`, `logging.rs`, `refusal_text.rs`; `reporting/http.rs`; `importing/imports_http.rs`, `upload.rs`; `core/reporting/groups.rs`; in `web/`, only the two files of `api`. Tests: `sp021_contract.rs`; new fields in the expected answers of `sp001_contract.rs`, `sp003_import.rs`, `sp004_figures.rs`, `sp007_remembered.rs`, `sp012_report.rs`, `sp013_evolution.rs`, `sp019_contract.rs` and `report_model.rs`.

**Tests:** `sp021_contract.rs`, nine tests. Run against the code of cycle 09, seven failed; the two that passed there are the protection of the new route (an unknown route is refused in the same way) and the refusals of `debit_credit` (unknown fields already were).

**2026-12-27, later — words only.** By decision of the orchestrator: the description of `MappingNotRemembered` says that `column_name_like_data` is also the reason when none of the names is known for its column (T-016). Contract and `schema.gen.ts` written again; no type changed. The "until" list above is closed: every value is real since T-087, T-024, T-015, T-051 and T-016.

**Not verified:** Windows and macOS. · **Skipped or deviated:** none. · **Only the user can do:** none.

**2026-12-27, after QA of cycle 10 (findings 1, 4 and 5) — the whole contract is ready again.** Contract, `schema.gen.ts` and the types of `client.ts` (`GroupAsked`, `SheetRead`). Everything new is optional, so nothing that exists has to change. No migration.

- **Finding 1.** `RulePreviewInput.group` and `RuleInput.group`, a `GroupAsked`: `{ group_id, direction, from?, to?, account_id? }`, that is, the group with the direction, the period and the account of the list where it was seen. The direction is that of the list, not that of the rule. Both answers, `RulePreview` and `RuleOutcome`, then have **`group_left_out_count`**: the movements of that group that the rule does not decide, because they have not its text or direction, an older rule decides them, or they were set by hand. It is always there with a `group`, 0 included, and absent without one. A group that is gone: `404 not_found`, and no rule is created. `previewRule` and `createRule` take it as they are. **Real already.** Those held back by an older rule are counted here and in `held_back`: do not add the two.
- **Finding 4.** `ImportPreview.rejected_row_count` (whole file) and `ImportPreview.rejected_rows` (the first 100, `{ row_number, reason, cells }`, as in `ImportResult`), both there together with `readable_row_count` and `interpreted_rows`. **Absent until the dev of T-016 fills them.**
- **Finding 5.** `ImportPreview.sheet`, a `SheetRead`: `{ name, unread_count }`, the name of the sheet that was read and how many other visible sheets with content were not. Absent for a CSV. **Absent until the dev of T-016 fills it.**

For the dev of T-016: `core::importing::SheetRead` exists, and `StatementPreview` has `rejected_row_count`, `rejected_rows` and `sheet`, all `None` in `statement_file.rs`; the HTTP side already passes them on. How the reader gives the sheet (`StatementReader::read`) is yours to change. A sheet name can be personal: it goes through `clean_name`, and never to the log.

**Later the same day — words only:** the descriptions of `Group.rule_text` and `RuleProposal.text` say how the text is chosen now (T-024). No type changed.
