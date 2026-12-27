---
id: T-081
title: Contract of cycle 09
spec: SP-020
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-081 Contract of cycle 09

Spec: [[SP-020-months-that-look-complete]]

## What to do

First of the cycle: the front end waits for it. The contract, from the code, and then the generated types (`pnpm --dir web api:types`):
- SP-020 Behavior 3: `accounts_behind` in `Summary` and `Evolution`, schema `AccountBehind`.
- SP-008: `createCategory`, `changeCategory`, `deleteCategory`; `CategoryInput`, `CategoryChange`, `CategoryDeletion`; `name_taken` and `category_protected`; `RulePreview.released_count`; `left_by_hand` in `RuleOutcome` and `RuleDeletion`.
- The routes behind the protection that exists, with their parameters checked. **Until T-082, T-022 and T-078:** `accounts_behind` is empty; the three operations store nothing and answer `404 not_found`; `released_count` is 0 whenever there is a `rule_id`; `left_by_hand` is absent.
- Say in the notes "the contract is ready", with what the front end needs to know.

## Contracts and boundaries

- The three routes of SP-014 are **not** here: T-035 adds them, so that SP-014 can pass to the next cycle whole.
- Works in the contract, `platform/http.rs`, `platform/contract.rs`, `reporting/http.rs`, `categorization/http.rs`, `categorization/rules_http.rs`. In `web/`, only `schema.gen.ts` and the functions of `api/client.ts` for the three operations.
- Leaves `reporting/http.rs` to T-082, and `categorization` to T-022, when it ends. No migration.

## Acceptance criteria covered

None alone: the base of SP-020 and SP-008.

## Required tests

- Contract test; the new routes without the token and from another origin; each value that is not accepted (`422`); no free text in a query parameter.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
