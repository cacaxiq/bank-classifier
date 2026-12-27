---
id: T-082
title: Which accounts are behind
spec: SP-020
story:
owner: dev-backend
status: in-review
depends_on: [T-081]
date: 2026-12-27
---

# T-082 Which accounts are behind

Spec: [[SP-020-months-that-look-complete]]

## What to do

SP-020 Behavior 1 to 3, test-first: a pure function in `core/reporting` that receives the accounts with their first and last dates and the card payments, and gives the accounts behind; used by the summary and by the evolution.

## Contracts and boundaries

- Works only in `core/reporting` (a new module; `card_payments.rs` shares its matching, whose results do not change) and `app/reporting`. The contract is there since T-081.
- The payments are read once for each request, for this and for `older_card_payments`.
- The same dev-backend goes on to T-035.

## Acceptance criteria covered

SP-020/TC-1 to TC-4 and TC-10 (API side).

## Required tests

- Unit: Behavior 1 and 2 at their limits.
- Business: as in the spec, with each figure of the summary and of the evolution unchanged by the new field. TC-10 in a release build, with the time reported.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-backend.** SP-020 Behavior 1 to 3: `accounts_behind` has its value in the summary and in the evolution.

- `core/reporting/accounts_behind.rs`: a pure function over the accounts, their dates and the payments without their other side. One reading of the accounts and one of the payments serve this and `older_card_payments`, whose matching is the same and whose tests did not change in what they expect.
- Order: the first in doubt first, then the one that stopped first.
- "The only checking account" is the only one **with movements**: an empty second one has nothing that could replace it. `AccountsBehind.tsx` counts the empty ones too, so in that case it offers "este aviso desaparece sozinho", which will not happen. To be corrected in T-083: count those with `last_movement_date`.
- `in_doubt_from`: up to `R` there are always 7 days or more, because the account would not be behind otherwise, so only the end of the month decides. Same result as the spec.

**Tests:** 5 unit (6, 7, 89 and 90 days; 50 and 51; 6 and 7 days to the end of the month, February of a leap year and of another; the end of the period) and 7 business in `sp020_behind.rs` (TC-1 to TC-4, a deleted import, another owner, the log, TC-10). Seen to fail: the business ones without the calculation; the unit ones with each number moved by one. The figures of the reports are those of before (the random ledgers of SP-012 and SP-013).
**TC-10**, release, 20 000 movements in two checking accounts and two cards: summary 227 ms, evolution of 60 months 197 ms (target 2 s).
**Real files** (counts only): 0 accounts behind, 0 months marked. The card stops before the checking account by less than 7 days, the first line of the table of Behavior 1.

- **Not verified:** none.
- **Skipped or deviated:** none.
- **Only the user can do:** none.
