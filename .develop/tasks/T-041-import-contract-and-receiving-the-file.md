---
id: T-041
title: Import contract and receiving the file
spec: SP-003
story: S-001
owner: dev-backend
status: done
depends_on: []
date: 2026-12-27
---

# T-041 Import contract and receiving the file

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

First task of the spec: it lets the readers, the detection and the screen be built at the same time.

- The two routes with their schemas and problem codes, as [[architecture]] §3.2; write `contracts/openapi.yaml` from the code and generate the front-end types. The list of served paths in the contract test follows (the two new ones are `POST`).
- Receiving, complete (SP-003 Behavior 1): multipart only on these routes, limits measured while receiving, parts, account, file name, form of the mapping. Until T-010 the routes then answer `422 file_not_readable`.
- In `core/importing`: `StatementLine`, the port `StatementReader`, and the modules that T-009 and T-037 will fill, declared so that neither edits the other's files.

## Contracts and boundaries

- Creates: `previewStatementFile`, `importStatementFile`; schemas `StatementUpload`, `ColumnMapping`, `ImportPreview`, `ImportResult`, `Import`; the codes of SP-003 "Contracts and data".
- Uses the `multipart` feature of axum (approved).

## Acceptance criteria covered

S-001/AC-8 (size); SP-003/TC-6 (API).

## Required tests

- Contract test; missing, repeated and unknown parts; unknown account; mapping that is not JSON or over 4 kB; file and request over the limit, with health still answering; the `Origin` and token checks on both routes; the 16 kB and JSON rules unchanged on the others.
- Unit: file-name cleaning.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### For the front end (T-011)

- `web/src/api/schema.gen.ts` **must be regenerated** (`pnpm --dir web api:types`) from `contracts/openapi.yaml`; not done here because `web/` belongs to others. The contract is final for SP-003.
- Both routes are `POST` with `multipart/form-data`: `account_id`, `file`, and `mapping` as a **text** part holding the JSON of a `ColumnMapping` (at most 4 kB). Let the browser set `Content-Type` (it carries the boundary). `mapping` without `amount_column`, with a key that is not in the schema, or with `positive_is_spending: true` is `mapping_invalid`.
- Codes: `413 file_too_large`; `404 not_found` (account); `422` with `validation_failed` (parts), `file_not_readable`, `file_type_not_accepted`, `mapping_required`, `mapping_invalid`, `no_readable_rows`. A body that is not a form is `415 validation_failed`.
- `interpreted_rows` has one entry per row of `sample_rows`, in the same order: either `reject_reason`, or `movement_date`, `description`, `amount_cents` and `direction`. A row of `sample_rows` has at least as many cells as `columns`, and more when the file has text beyond the last column.
- Optional fields are absent, never `null`.

### Done

- Contract: `previewStatementFile`, `importStatementFile`, their schemas and six problem codes, generated from `backend/app/src/importing/imports_http.rs`. Small schemas got names of their own (`AmountMode`, `FileKind`, `Direction`, `InterpretedRow`, `RejectReason`, `RejectedRow`). Only what SP-003 accepts is in it; SP-005 and SP-007 add their values and fields, as their specs say.
- Receiving: `backend/app/src/importing/upload.rs`; `platform/protection.rs` lets only the two routes pass a form, after the `Host`, `Origin` and token checks; limits in `Settings` (`StatementLimits`), lowered in tests by `testing::start_with_limits`.
- `core/importing`: `StatementLine`, `StatementReader`, `StatementUnreadable`, `ColumnMapping`, `clean_file_name`, `FindAccount`; empty modules `row` (T-009) and `table` (T-037).

### Tests

- `cargo test --manifest-path backend/Cargo.toml --workspace`: 63 unit and 70 business tests pass, 1 ignored on purpose. New: `tests/business/sp003_upload.rs`, unit tests for the file name, the mapping and the upload routes.

### Not verified
- The generated types and the screen against this contract (T-011, T-043).

### Skipped or deviated
- The front-end types were not generated (see above).
- When the size is over the limit it is told before anything wrong with the parts, so a flawed form is read to its end, up to the limit, without being kept.

### Only the user can do
- None.
