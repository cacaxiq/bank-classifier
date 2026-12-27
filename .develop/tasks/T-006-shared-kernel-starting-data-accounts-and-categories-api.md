---
id: T-006
title: Shared kernel, starting data, accounts and categories API
spec: SP-002
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-005]
date: 2026-12-26
---

# T-006 Shared kernel, starting data, accounts and categories API

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `core/shared`: `Money`, `Direction`, `Month`, `OwnerId`, `normalize` (SP-002 Behavior 4), test-first. Replace `chrono` by `time` in `core` ([[0013-date-library-time-instead-of-chrono]]).
- `CurrentOwner` (the local owner) and owner scoping in every repository method; the two-owner test.
- Starting data: the file `starting-data.pt-PT.json` with the 27 categories and the rule list of Behavior 6, **in the order given there**; `StartingDataSource`; loading when the owner has no category, rules with `sequence` 1 to *n* in the order of the file.
- Use cases and HTTP: `CreateAccount`, `ListAccounts`, `ListCategories`; health reporting the store. Failures of the store are answered with `unexpected_error` (T-038) and logged with their cause.
- Extend `contracts/openapi.yaml` and keep the contract test green.

## Contracts and boundaries

- Creates: `POST /api/accounts`, `GET /api/accounts`, `GET /api/categories`; schemas `Account`, `AccountInput`, `Category`; code `name_taken`.
- Ports: `AccountRepository`, `CategoryRepository`, `RuleRepository`, `StartingDataSource`, `CurrentOwner`, `Clock`, `IdGenerator`.
- The rule list is copied from SP-002 Behavior 6 as it is. A missing merchant is a note for the architect, never an addition; nothing is added from a real statement.

## Acceptance criteria covered

S-001/AC-1 (API side), SP-002/TC-1, TC-3, TC-4, TC-6, TC-8.

## Required tests

- Unit: kernel types and `normalize`; starting-data validity (format, category keys, rule text length, specific before general — with a broken file that must fail); TC-8 with the list of common names.
- Business: TC-1, TC-3, TC-4, TC-6; account validation; health `503` with the store unavailable.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
