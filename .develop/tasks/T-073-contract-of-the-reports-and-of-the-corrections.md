---
id: T-073
title: Contract of the reports and of the corrections
spec: SP-019
story: 
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
