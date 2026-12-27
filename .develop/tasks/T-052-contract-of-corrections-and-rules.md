---
id: T-052
title: Contract of corrections and rules, and the summary additions
spec: SP-006
story: S-003
owner: dev-backend
status: done
depends_on: []
date: 2026-12-27
---

# T-052 Contract of corrections and rules, and the summary additions

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

The contract of the whole spec first, so that the other tasks can run side by side.
- `contracts/openapi.yaml`, from the code: `correctCategory`, `previewRule`, `createRule`; the schemas `Correction`, `RulePreview`, `HeldBack`, `RuleInput`, `Rule`, `RuleOutcome`, `RuleDirection`; the code `rule_text_too_short` ([[architecture]] §3.2). Then the generated types, `pnpm --dir web api:types`.
- The three routes behind the protection that exists, with their bodies validated (SP-006 Behavior 1 to 3) and the wiring of the use cases; until T-018 a valid request answers `404 not_found`. The new problem code and any cause of the log this spec needs, in `platform/http.rs` and `platform/logging.rs`.
- Complete here, since it is small: `category_kind`, `first_movement_date` and `last_movement_date` of the summary (Behavior 8), in `reporting`.

## Contracts and boundaries

- Creates the operations and schemas above. No migration, no new dependency.
- **Finish `platform/logging.rs` and `platform/http.rs` first and say so:** T-044 of SP-015 starts then.
- `web/src/api/schema.gen.ts` belongs to this task; nothing else in `web/` does.

## Acceptance criteria covered

SP-006/TC-2 (API side). The rest is the base of the other tasks.

## Required tests

- Contract test; each body with a value that is not accepted gives its code; the three routes refuse a request without the token, and one of another origin.
- Business: TC-2, with internal transfers, with an account and a period, with no transaction, and with the uncategorized category renamed in the store.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Finished, free for T-044

`backend/app/src/platform/logging.rs` and `backend/app/src/platform/http.rs`: T-052 is done with both and T-018 will not change them.

### Done

- `contracts/openapi.yaml`, from the code: `correctCategory`, `previewRule`, `createRule`; the schemas of the spec, plus the names the generator needs for what the architecture writes inline: `CorrectionInput`, `RulePreviewInput`, `RuleProposal`, `RuleOrigin`; the code `rule_text_too_short`; `category_kind`, `first_movement_date`, `last_movement_date`.
- `app/categorization/rules_http.rs` (new): the three routes, their bodies validated. Until T-018 a valid request answers `404 not_found`.
- `core/categorization/rule_text.rs` (new): `RuleText`, 3 to 100 characters, spaces cleaned. A control character is refused with `validation_failed`: no description has one.
- `platform/http.rs`: the code and the new routes. `platform/logging.rs`: events `category_corrected`, `rule_created`; causes `rule_text_too_short`, `category_unknown`; fields `transaction_id`, `category_id`, `rule_id`, `changed_count`, `held_back_count`.
- Reporting: the kind and the two dates, from the one query that exists.

### Tests

- `sp006_contract.rs` (4): bodies, token and origin, TC-2 twice. The dates test was seen to fail with the two dates exchanged. Unit: `rule_text.rs` (2), `summary.rs` (1).
- Changed because the contract grew: `s001_ac6_the_figures_equal_the_file_to_the_cent` expects the kind and the dates; `sp001_contract.rs` knows the new paths, and its free-text check now covers path parameters too.
- `cargo test`: 60 + 123 + 58 passed, 1 ignored (the writer of the contract file). Clippy with `-D warnings` and format clean.

### Not verified
- `web/` with the new contract.

### Skipped or deviated
- **`web/src/api/schema.gen.ts` was not generated**: the brief of this cycle keeps the back end out of `web/`. The front end generated it meanwhile; `pnpm --dir web api:check` passes.

### Only the user can do
- None.

### Contract changed after review (cycle 05) — front end, read this

`contracts/openapi.yaml` is final for this cycle; run `pnpm --dir web api:types`. The routes already answer like this.

- `RulePreview.examples`, always present, in the proposal and in `POST /rules/preview`: up to 5 of the different descriptions counted in `applies_count`, each `{ description, count }` (new schema `RuleExample`), the most numerous first, then alphabetical. Empty when `applies_count` is 0. `applies_count` minus the counts shown is what is left out.
- `Correction.rule_proposal` is **optional now**: absent when the category chosen is the uncategorized one, so no dialog opens. The movement stays `manual`.
- `RulePreviewInput.category_id`, new and optional: without it a preview cannot know that the rule goes to the uncategorized category. When sent, that category or an unknown one is refused with `validation_failed`; it changes nothing else in the answer. A preview without it works as before.
- `POST /rules` to the uncategorized category: `422 validation_failed`.
- A rule text without any letter or digit: `422 validation_failed`, in both routes (the code `rule_text_too_short` stays for length).
