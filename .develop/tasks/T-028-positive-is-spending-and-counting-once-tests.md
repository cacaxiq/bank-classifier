---
id: T-028
title: Positive amounts as spending; proof of counting once
spec: SP-011
story: S-005
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-028 Positive amounts as spending; proof of counting once

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

- `positive_is_spending` in preview and import: sign inverted when reading, refused with debit/credit columns, stored with the mapping (SP-011 Behavior 2).
- Business tests proving Behavior 3 and 4 with the story's figures; fix the summary or list only if a test shows a gap against [[architecture]] §5.2.

## Contracts and boundaries

- Changes: handling of `ColumnMapping.positive_is_spending`. No new operation.

## Acceptance criteria covered

S-005/AC-2, AC-3, AC-4, AC-5, AC-6, AC-8, AC-9 (API side).

## Required tests

- Unit: sign inversion.
- Business: one per criterion with synthetic files for a checking and a card account; AC-4 with 300,00 + 700,00 + 300,00 → 1 000,00.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
