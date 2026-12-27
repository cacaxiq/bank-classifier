---
id: plan
title: Spec plan — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: architect
---

# Spec plan — Bank Classifier

The sequence the team executes, from [[architecture]] (revision 3, variant `rust`) and the eight MVP stories of [[backlog]]. Nothing is implemented without a spec; a spec starts only when the specs it depends on are accepted. Specs of the same wave do not depend on each other and may run at the same time; waves never overlap. With `cycle.worktrees: false` the team runs one spec at a time, in `order`.

## Sequence

| Wave | Order | Spec | Story | Depends on | Owners | Size | Criteria |
|---|---|---|---|---|---|---|---|
| 1 | 1 | [[SP-001-foundation-walking-skeleton-and-local-pipeline]] | — (foundation) | — | infra, dev-backend, dev-frontend | L | 10 technical |
| 2 | 2 | [[SP-002-store-starting-data-shell-and-first-account]] | S-001 | SP-001 | dev-database, dev-backend, dev-ux, dev-frontend | M | S-001/AC-1 |
| 3 | 3 | [[SP-003-import-a-csv-statement]] | S-001 | SP-002 | dev-backend, dev-frontend | L | S-001/AC-2, 3, 7, 8, 9, 11 |
| 4 | 4 | [[SP-004-categorize-on-import-and-totals-by-category]] | S-001 | SP-003 | dev-backend, dev-frontend | M | S-001/AC-4, 5, 6, 10 |
| 5 | 5 | [[SP-005-excel-files-header-row-and-more-formats]] | S-002 | SP-003 | dev-backend, dev-frontend | L | S-002/AC-1, 2, 3, 8, 9 |
| 5 | 6 | [[SP-006-correct-a-category-and-teach-a-rule]] | S-003 | SP-004 | dev-backend, dev-frontend | M | S-003/AC-1 to 9 |
| 6 | 7 | [[SP-007-remembered-mapping-duplicates-and-import-history]] | S-002 | SP-005 | dev-backend, dev-frontend | M | S-002/AC-4, 5, 6, 7, 10 |
| 6 | 8 | [[SP-008-manage-categories]] | S-004 | SP-006 | dev-backend, dev-frontend | M | S-004/AC-1 to 6 |
| 6 | 9 | [[SP-009-group-transactions-by-merchant]] | S-006 | SP-006 | dev-backend, dev-frontend | M | S-006/AC-1 to 7 |
| 7 | 10 | [[SP-010-manage-rules]] | S-004 | SP-006, SP-008 | dev-backend, dev-frontend | S | S-004/AC-7 to 10 |
| 7 | 11 | [[SP-011-credit-card-accounts-and-internal-transfers]] | S-005 | SP-004, SP-007 | dev-backend, dev-frontend | M | S-005/AC-1 to 9 |
| 8 | 12 | [[SP-012-monthly-report]] | S-007 | SP-008, SP-009, SP-011 | dev-backend, dev-ux, dev-frontend | L | S-007/AC-1 to 8 |
| 9 | 13 | [[SP-013-evolution-over-time]] | S-007 | SP-012 | dev-backend, dev-frontend | M | S-007/AC-9 to 13 |
| 9 | 14 | [[SP-014-delete-an-import-an-account-or-all-data]] | S-008 | SP-007, SP-011, SP-012 | dev-backend, dev-frontend | M | S-008/AC-1 to 8 |

14 specs, 36 tasks (dev-backend 17, dev-frontend 14, infra 2, dev-ux 2, dev-database 1), 77 story criteria. The request was for roughly 9 to 13 specs; 14 is what keeps every spec small enough to build and accept alone — the two candidates for merging (SP-008 with SP-010, SP-012 with SP-013) would each give a spec of 10 to 13 criteria.

## Stories and their specs

| Story | Specs | A story is accepted when |
|---|---|---|
| S-001 Import a CSV statement and see totals by category | SP-002, SP-003, SP-004 | SP-004 is accepted |
| S-002 Excel import, remembered mapping, duplicates | SP-005, SP-007 | SP-007 is accepted |
| S-003 Correct a category and teach a rule | SP-006 | SP-006 is accepted |
| S-004 Manage categories and rules | SP-008, SP-010 | SP-010 is accepted |
| S-005 Checking and card without double counting | SP-011 | SP-011 is accepted |
| S-006 Group transactions by merchant | SP-009 | SP-009 is accepted |
| S-007 Monthly report and evolution | SP-012, SP-013 | SP-013 is accepted |
| S-008 Delete my data | SP-014 | SP-014 is accepted |

## Critical path

`SP-001 → SP-002 → SP-003 → SP-005 → SP-007 → SP-011 → SP-012 → SP-013` (eight specs, three of them L). The other chain of the same length, `SP-001 → SP-002 → SP-003 → SP-004 → SP-006 → SP-009 → SP-012 → SP-013`, is lighter. Anything that delays the import chain (SP-003, SP-005, SP-007) — above all the arrival of real bank files — delays the report.

Not on the critical path: SP-010 (ends its own branch) and SP-014 (ends in the last wave).

## What may run in parallel

Only if the user turns on `cycle.worktrees`; otherwise in `order`.

- Wave 5: SP-005 (file readers, import screen) with SP-006 (categorization, transaction list).
- Wave 6: SP-007 (import flow), SP-008 (categories screen), SP-009 (groups) — three different contexts. All three add a navigation entry: expect a small merge in the shell.
- Wave 7: SP-010 (rules screen) with SP-011 (accounts, mapping option, list filter).
- Wave 9: SP-013 (evolution) with SP-014 (deletion, settings).
- Waves 1 to 4 and 8 hold one spec each. Inside SP-001, T-002 (back end) and T-003 (front end) can run side by side after T-001; inside SP-002, T-007 (design system) can run beside T-005 and T-006.

## Open requirement points

Raised for the PO at the end of [[architecture]] §11 and **still open**. Each spec below states the design's working assumption and must not start until the PO has answered; an answer that differs from the assumption is a revision of that spec (new `version`).

| # | Point | Working assumption written in the spec | Blocks |
|---|---|---|---|
| 1 | S-003/AC-3 says matching transactions "take the new category"; AC-7 says the longer rule wins. Which holds when a new rule matches a transaction that an existing longer rule also matches? | AC-7: the transaction keeps the longer rule's category and is not counted as changed | SP-006 (and through it SP-010, which reuses the policy) |
| 2 | S-004/AC-6 implies a category's kind can be changed; no criterion describes it | Allowed for non-system categories; leaving `spending` clears the fixed-commitment mark | SP-008 |
| 3 | S-004/AC-5: what source do transactions moved by a category deletion have? | Set by hand stay set by hand; the others become `default` in the receiving category until a rule change re-evaluates them | SP-008 |
| 4 | How is the kind of "Por categorizar" labelled in the categories screen (S-004/AC-1 names three kinds)? | "Por categorizar (conta como receita ou despesa conforme o sinal)" | SP-008 |
| 5 | Assumption A5 applied literally: a row equal to a transaction of an earlier import is skipped however many equal rows either file has | Literal reading | SP-007 |
| 6 | S-002/AC-9: does a formula cell show its stored value or nothing? (`.xlsx` can give either, `.xls` only the stored value) | The stored value when the file has one, otherwise empty; never the formula text, never evaluated | SP-005 |

Readings the architect made where the stories leave room, for the PO to confirm with the specs (not blockers): "how many transactions a rule currently matches" (S-004/AC-7) is counted as the transactions the rule currently decides (SP-010); "the last 12 months with data" (S-007/AC-9) is the twelve calendar months ending at the most recent month with data (SP-013); a deleted import also leaves the import history (SP-014); an existing store receives a new version of the starting rules only through "delete all data" (SP-002).

## Real bank files — what waits for them

No real export file has been seen (PRD assumption A1). The import specs are written against **synthetic** fixtures, labelled as such, that follow the layout features the PRD and the stories describe for Portuguese banks; none claims to be a particular bank's format. Each of these specs has a section "Depends on real files" saying exactly what is assumed:

| Spec | What must be confirmed against real files |
|---|---|
| SP-002 | Wording of the starting rules |
| SP-003 | Header on the first row, `;` separator, sign of the amount, footer rows, encoding |
| SP-004 | That real descriptions match the starting rules' texts |
| SP-005 | `.xls` or `.xlsx`, title rows, number or text cells, sign of debits, date cells, first worksheet, decimal heuristic |
| SP-007 | Stability of header texts between months; identical repetition of rows in overlapping exports |
| SP-009 | Whether removing digits groups real descriptions well |
| SP-011 | Whether a card export exists at all, its sign convention, wording of the bill payment and of the payment received |

When the files arrive: the user keeps them outside the repository (folder named by `BANK_CLASSIFIER_SAMPLES_DIR`), the architect compares their **structure** — never their rows — with these sections and revises the affected specs (`impact.sh` lists what depends on each). Specs already accepted go back through verification.

## Before the first spec starts

- The user's yes for the first commit (`git.commit: ask_first`) — there is no git repository yet.
- The advisory database must be reachable from this machine, or the dependency audit stays "not run" and the foundation gate does not close ([[design]] finding 6; `scripts/dependency-audit` never passes offline).
- Approval points still ahead: `specs` (this plan), `foundation` (after SP-001), `spec` (each one).
