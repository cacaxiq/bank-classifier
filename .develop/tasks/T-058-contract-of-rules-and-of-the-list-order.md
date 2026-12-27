---
id: T-058
title: Contract of rules and of the list order
spec: SP-010
story: S-004
owner: dev-backend
status: done
depends_on: []
date: 2026-12-27
---

# T-058 Contract of rules and of the list order

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

The contract of the whole spec first, so that the other tasks can run side by side.
- `contracts/openapi.yaml`, from the code: `listRules`, `changeRule`, `deleteRule`; `RulePage`, `RuleChange`; `rule_id` on `previewRule`; `order` (`newest`, `most_repeated`) on `listTransactions` ([[architecture]] §3.2). Then the generated types, `pnpm --dir web api:types`.
- The routes behind the protection that exists, bodies validated, use cases wired. `GET /api/rules` is complete here (SP-010 Behavior 1). Until T-026, a valid change or deletion answers `404 not_found` and a `rule_id` in the preview too. Until T-060, `order` is accepted and has no effect.
- The events `rule_changed`, `rule_deleted` and, for T-059, `import_deleted`, in `platform/logging.rs`.

## Contracts and boundaries

- Creates the operations above. No migration, no new dependency.
- Works in `categorization/rules_http.rs`, `categorization/store.rs` (list), `reporting/http.rs`, `platform/http.rs`, `platform/logging.rs`. **Finish these before T-026, T-059 and T-060 start, and say so.**
- `web/src/api/schema.gen.ts` belongs to this task and then to T-059; nothing else in `web/` does.

## Acceptance criteria covered

S-004/AC-7 (API side). The rest is the base of the other tasks.

## Required tests

- Contract test; each body and parameter with a value that is not accepted; the new routes without the token and from another origin; another owner's rule is `404`.
- Business: AC-7: starting rules first, in the order of the starting list, then own ones; `decided_count` with movements set by hand, and 0 for a rule entirely held back; `category_id`; pages.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### The contract is ready (front end, read this)

`contracts/openapi.yaml` holds the whole contract of SP-010 and SP-016, generated from the code. Run `pnpm --dir web api:types`: this cycle the back end generates nothing in `web/`. If anything changes it is said here, under "Contract changed".

- `GET /rules` (`listRules`): `category_id`, `limit`, `offset`; `RulePage`, oldest first. `PATCH /rules/{ruleId}` (`changeRule`): `RuleChange` in, `RuleOutcome` out. `DELETE /rules/{ruleId}` (`deleteRule`): `RuleDeletion { changed_count }`.
- `RuleChange`: what is absent stays; `null` is refused; `{}` is accepted and changes nothing in the rule.
- `RulePreviewInput.rule_id`, optional. An unknown rule is `404 not_found`, which `previewRule` can now answer.
- `order` on `listTransactions` (`TransactionOrder`): `newest` when absent, or `most_repeated`.
- No new error code. An identifier that is not one, in a path, is `404`; in a query, `422 validation_failed`.
- Choosing the uncategorized category in `correctCategory` will answer `source: "default"` (T-026).
- Until T-026: a valid change or deletion, and a preview with `rule_id`, answer `404`. Until T-060: `order` has no effect.

### Done

- `contracts/openapi.yaml` from the code. `GET /rules` complete. The three events in `platform/logging.rs`, with the field `removed_count`; `record` and `identifier` moved there from `rules_http.rs`, because the deletion of an import writes the same line.
- Shared by the three lists: `Page` moved from `core/reporting` to `core/shared/page.rs`; `Id`, the default limit and the bounds from `reporting/http.rs` to `platform/http.rs`.
- `read_json` now refuses a body that is not an object. The library also reads an object from a list, so `[]` was accepted as a change with nothing in it.
- The "until" answers above are over: T-026, T-059 and T-060 are done and the contract file did not change since it was announced.

### Tests

- `sp010_contract.rs` (3): bodies, parameters, token and origin, for the operations of both specs. `sp010_rules.rs`, `s004_ac7_...`: order, count, 0 for a rule held back, `category_id`, pages.
- `sp001_contract.rs` knows the new paths and 22 address parameters (was 13).
- `cargo llvm-cov --manifest-path backend/Cargo.toml --workspace --fail-under-lines 80`, with the private samples: 72 + 192 + 81 passed, 1 ignored (the writer of the contract file), 0 failed; 98.9% of lines. Clippy with `-D warnings`, format and `scripts/secret-scan` clean.

### Not verified
- Windows and macOS.

### Skipped or deviated
- `web/src/api/schema.gen.ts` was not generated here: the brief of this cycle keeps the back end out of `web/`.
- The deletion of a rule has a named schema, `RuleDeletion`, where the architecture writes it inline.

### Only the user can do
- None.
