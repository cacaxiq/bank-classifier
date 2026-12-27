---
id: T-052
title: Contract of corrections and rules, and the summary additions
spec: SP-006
story: S-003
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
