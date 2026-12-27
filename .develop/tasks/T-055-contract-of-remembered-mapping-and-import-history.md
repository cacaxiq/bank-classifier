---
id: T-055
title: Contract of the remembered mapping
spec: SP-007
story: S-002
owner: dev-backend
status: done
depends_on: []
date: 2026-12-27
---

# T-055 Contract of the remembered mapping

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- `contracts/openapi.yaml`, from the code, for the whole spec: `ImportPreview.remembered_mapping`, `mapping` optional on import, the code `layout_changed` with `409`. Then the generated types.
- The history is built by T-059 (SP-016).

## Contracts and boundaries

- Creates: code `layout_changed`. No migration. The remembered mapping itself is T-020.
- `web/src/api/schema.gen.ts` belongs to this task; nothing else in `web/` does. It is the only task of cycle 07 that changes the contract, and it comes first: it also adds the `Cause` of `layout_changed` to `platform/logging.rs` and `refusal_text.rs`, which T-065 and T-066 write afterwards.

## Acceptance criteria covered

None alone: the base of S-002/AC-4 and AC-5.

## Required tests

- Contract test; an import without a mapping, for an account that has none, is `422 mapping_required`.

## Delivery notes
**The contract is ready (2026-12-27). It covers T-020 and T-028 too; no other change is planned in this cycle.** Until those two are in review the API still answers as before: `remembered_mapping` absent, `layout_changed` false, `positive_is_spending: true` refused.

What changed in `contracts/openapi.yaml`:

- `ImportPreview.remembered_mapping` (optional): there whenever the account has a mapping, **also when another one is sent**, so the *Colunas* step can compare the date column (Behavior 5a). `header_row` is the line found in this file; when the layout changed, the line of the last file it was sent with.
- `proposed_mapping`: absent when the remembered mapping fits the file. For a card it proposes the sign.
- `interpreted_rows`: read with the mapping sent, otherwise the remembered one that fits, otherwise the proposed one.
- `sample_rows` and `interpreted_rows`: up to 12 rows, no longer 10, one for one: after the first 10 comes the first row of a sign they lack (SP-011 Behavior 2a). `row_number` tells there is a gap.
- `mapping` is optional on import. Without it: `422 mapping_required` when the account has none, `409 layout_changed` (new code) when a mapped column is missing.
- `positive_is_spending: true` is accepted.

**`web/src/api/schema.gen.ts` was not generated here**: the brief of this work keeps `web/` to the front-end dev. Run `pnpm --dir web api:types`; it was tried into a temporary file and works. Until then `pnpm --dir web typecheck` fails.

### Files
- `contracts/openapi.yaml`, `backend/app/src/importing/imports_http.rs` (descriptions and the field), `platform/http.rs`, `platform/logging.rs`, `platform/refusal_text.rs` (`layout_changed`), `tests/business/sp007_contract.rs`, `tests/business/main.rs`.

### Tests
- `sp001_tc10_generated_document_equals_the_contract_file`: seen to fail before the file was written, then passes. `sp007_an_account_without_a_mapping_needs_one_to_import`: that answer existed since SP-003, so it passed at once. The full suite is reported in T-028.

### Not verified
- None.

### Skipped or deviated
- The generated types, as said above.

### Only the user can do
- None.

### Changed after review, security and QA (cycle 07) — **the contract is ready again**

`contracts/openapi.yaml` changed; run `pnpm --dir web api:types`. The shapes are final; T-020 and T-028 say when each answer is built.

- **Sign.** `ColumnMapping.positive_is_spending` is optional. `ImportPreview.sign_undecided` (always there): the file does not tell the sign. Then `proposed_mapping` comes without it, `interpreted_rows` and `mostly_money_in` are absent, and the import without a sign is `422 sign_required`. Show the choice with **neither** side chosen, and preview again with the sign she chooses. A mapping sent without a sign (columns chosen by hand) comes back completed in `proposed_mapping` when the file tells it. `mapping_used` and `remembered_mapping` always have it. When the layout changed and the sign proposed is not the one of `remembered_mapping`, say so.
- **A mapping that cannot be remembered.** `mapping_not_remembered` in `ImportPreview` and `ImportResult`: `column_without_name`, `column_name_repeated` or `column_name_like_data`. She chooses the columns each time; if there was one remembered (`remembered_mapping`), importing forgets it.
- **File in another account.** `ImportPreview.found_in_other_account`: `account_id`, `account_name`, `row_count` of `file_row_count`. The import is `409 found_in_other_account` until the new part `other_account_confirmed` is `true`. It can come together with `mostly_money_in`: send both confirmations. It is there also while the sign is undecided.
- **Older card payments.** `Summary.older_card_payments`: the card, the day of its first movement, `transaction_count` and `total_cents`, for the period and account asked. Absent when there are none, or when there is not exactly one credit card account.
