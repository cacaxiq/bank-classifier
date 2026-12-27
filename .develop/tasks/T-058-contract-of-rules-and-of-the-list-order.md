---
id: T-058
title: Contract of rules and of the list order
spec: SP-010
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
