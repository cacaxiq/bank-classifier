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

- `core/shared`: `Money`, `Direction`, `Month`, `OwnerId`, `normalize` (SP-002 Behavior 4), test-first.
- `CurrentOwner` (the local owner) and owner scoping in every repository method; the two-owner test.
- Starting data: the file `starting-data.pt-PT.json` with the 27 categories and the synthetic rule set of Behavior 6; `StartingDataSource`; loading when the owner has no category.
- Use cases and HTTP: `CreateAccount`, `ListAccounts`, `ListCategories`; health reporting the store.
- Extend `contracts/openapi.yaml` and keep the contract test green.

## Contracts and boundaries

- Creates: `POST /api/accounts`, `GET /api/accounts`, `GET /api/categories`; schemas `Account`, `AccountInput`, `Category`; code `name_taken`.
- Ports: `AccountRepository`, `CategoryRepository`, `RuleRepository`, `StartingDataSource`, `CurrentOwner`, `Clock`, `IdGenerator`.
- The starting rules are **synthetic** — label the file's rule section so in a sibling README note and in the test name.

## Acceptance criteria covered

S-001/AC-1 (API side), SP-002/TC-1, TC-3, TC-4.

## Required tests

- Unit: kernel types and `normalize`; starting-data validity (format, category keys, rule text length).
- Business: TC-1, TC-3, TC-4; account validation; health `503` with the store unavailable.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
