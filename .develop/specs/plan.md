---
id: plan
title: Spec plan — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: architect
---

# Spec plan — Bank Classifier

The sequence the team executes, from [[architecture]] (revision 8, variant `rust`) and the eight MVP stories of [[backlog]]. Nothing is implemented without a spec; a spec starts only when the specs it depends on are accepted. Specs of the same wave do not depend on each other and may run at the same time; waves never overlap. With `cycle.worktrees: false` the team runs one spec at a time, in `order`.

## Sequence

| Wave | Order | Spec | Story | Depends on | Owners | Size | Criteria |
|---|---|---|---|---|---|---|---|
| 1 | 1 | [[SP-001-foundation-walking-skeleton-and-local-pipeline]] | — (foundation) | — | infra, dev-backend, dev-frontend | L | 10 technical |
| 2 | 2 | [[SP-002-store-starting-data-shell-and-first-account]] | S-001 | SP-001 | dev-backend, dev-database, dev-ux, dev-frontend, infra | L | S-001/AC-1, 13 technical |
| 3 | 3 | [[SP-003-import-a-csv-statement]] | S-001 | SP-002 | dev-backend, dev-frontend | L | S-001/AC-2, 3, 7, 8, 9, 11, 12, 13, 14, 7 technical |
| 4 | 4 | [[SP-004-categorize-on-import-and-totals-by-category]] | S-001 | SP-003 | dev-backend, dev-frontend | L | S-001/AC-4, 5, 6, 10; S-002/AC-6, 7, 11, 12; 9 technical |
| 4 | 5 | [[SP-015-safe-updates-explained-refusals-and-home-screen]] | — (reports of cycle 02) | SP-003 | dev-database, dev-backend, dev-ux | M | 11 technical |
| 5 | 6 | [[SP-005-excel-files-header-row-and-more-formats]] | S-002 | SP-003, SP-004 | dev-backend, dev-frontend | L | S-002/AC-1, 2, 3, 8, 9; 8 technical |
| 5 | 7 | [[SP-006-correct-a-category-and-teach-a-rule]] | S-003 | SP-004 | dev-backend, dev-frontend | M | S-003/AC-1 to 11 |
| 6 | 8 | [[SP-007-remembered-mapping-duplicates-and-import-history]] | S-002 | SP-004, SP-005 | dev-backend, dev-frontend | M | S-002/AC-4, 5, 10 |
| 6 | 9 | [[SP-008-manage-categories]] | S-004 | SP-006 | dev-backend, dev-frontend | M | S-004/AC-1 to 6, 11 |
| 6 | 10 | [[SP-009-group-transactions-by-merchant]] | S-006 | SP-006 | dev-backend, dev-frontend | M | S-006/AC-1 to 7 |
| 7 | 11 | [[SP-010-manage-rules]] | S-004 | SP-006, SP-008 | dev-backend, dev-frontend | S | S-004/AC-7 to 10 |
| 7 | 12 | [[SP-011-credit-card-accounts-and-internal-transfers]] | S-005 | SP-004, SP-007 | dev-backend, dev-frontend | M | S-005/AC-1 to 9 |
| 8 | 13 | [[SP-012-monthly-report]] | S-007 | SP-008, SP-009, SP-011 | dev-backend, dev-ux, dev-frontend | L | S-007/AC-1 to 8 |
| 9 | 14 | [[SP-013-evolution-over-time]] | S-007 | SP-012 | dev-backend, dev-frontend | M | S-007/AC-9 to 13 |
| 9 | 15 | [[SP-014-delete-an-import-an-account-or-all-data]] | S-008 | SP-007, SP-011, SP-012 | dev-backend, dev-frontend | M | S-008/AC-1 to 8 |

15 specs, 51 tasks (dev-backend 24, dev-frontend 19, infra 3, dev-ux 3, dev-database 2), 85 story criteria (77 at first; the requirement points added S-002/AC-11, S-003/AC-10, S-003/AC-11 and S-004/AC-11; the real files added S-001/AC-12, AC-13, AC-14 and S-002/AC-12). The request was for roughly 9 to 13 specs; 14, plus SP-015 for the reports of cycle 02, is what keeps every spec small enough to build and accept alone — the two candidates for merging (SP-008 with SP-010, SP-012 with SP-013) would each give a spec of 11 to 13 criteria.

## Stories and their specs

| Story | Specs | A story is accepted when |
|---|---|---|
| S-001 Import a CSV statement and see totals by category | SP-002, SP-003, SP-004 | SP-004 is accepted |
| S-002 Excel import, remembered mapping, duplicates | SP-004, SP-005, SP-007 | SP-007 is accepted |
| S-003 Correct a category and teach a rule | SP-006 | SP-006 is accepted |
| S-004 Manage categories and rules | SP-008, SP-010 | SP-010 is accepted |
| S-005 Checking and card without double counting | SP-011 | SP-011 is accepted |
| S-006 Group transactions by merchant | SP-009 | SP-009 is accepted |
| S-007 Monthly report and evolution | SP-012, SP-013 | SP-013 is accepted |
| S-008 Delete my data | SP-014 | SP-014 is accepted |

## Critical path

`SP-001 → SP-002 → SP-003 → SP-004 → SP-005 → SP-007 → SP-011 → SP-012 → SP-013` (nine specs, six of them L). The other chain, `SP-001 → SP-002 → SP-003 → SP-004 → SP-006 → SP-009 → SP-012 → SP-013`, has eight. Anything that delays the import chain (SP-003, SP-004, SP-005, SP-007) delays the report.

**What the owner can do, and when.** **Before SP-004 is accepted, no real statement goes into the lasting data folder:** a file imported twice counts twice, a card file enters as money in, nothing can be undone, and what is already there keeps "Por categorizar". After SP-004: load all the exports of the checking account, which overlap, without mapping them by hand, and see them categorized with totals. The card is refused unless confirmed; it should wait. After SP-006: correct and teach rules. After SP-007: the mapping is remembered. After SP-011: load the card, whose sign is the opposite. After SP-013: every report.

Not on the critical path: SP-015 (delays nothing: no spec depends on it today), SP-010 (ends its own branch) and SP-014 (ends in the last wave).

## What may run in parallel

Only if the user turns on `cycle.worktrees`; otherwise in `order`.

- Wave 4: SP-004 (rules, list, summary) with SP-015 (store, start-up, home screen): expect a small merge in the home screen.
- Wave 5: SP-005 (file readers, import screen) with SP-006 (categorization, transaction list).
- Wave 6: SP-007 (import flow), SP-008 (categories screen), SP-009 (groups) — three different contexts. SP-008 and SP-009 both use the rule work of SP-006, not each other. All three add a navigation entry: expect a small merge in the shell.
- Wave 7: SP-010 (rules screen) with SP-011 (accounts, mapping option, list filter).
- Wave 9: SP-013 (evolution) with SP-014 (deletion, settings).
- Waves 1 to 3 and 8 hold one spec each. Inside SP-001, T-002 (back end) and T-003 (front end) can run side by side after T-001; inside SP-002, T-038 (start-up) comes first; then T-039 (scripts and scan), T-040 (harness) and the line T-005 → T-006 can run side by side, T-007 (design system) at any time, and T-008 (screens) closes; inside SP-003, T-041 (contract) beside T-042 (page that outlived the program), then T-009, T-037 and T-011 at the same time, then T-010, then T-043; inside SP-004, T-047 (contract), then T-012, T-013, T-048, T-014 and T-049 at the same time, then T-050; inside SP-005, T-051 beside T-015, then T-016, then T-017; inside SP-015, T-044 beside T-046, then T-045.

## Requirement points — resolved

Raised for the PO at the end of [[architecture]] §11 and **all resolved on 2026-12-27** ([[discovery]], "Requirement points resolved (2026-12-27)"; [[prd]] version 2). No spec waits for a requirement answer any more. Only SP-001 had started, and it is not affected: nothing built changes. Every spec revised for them says what changed under "Revisions".

| # | Point | Decision | Who | Specs revised |
|---|---|---|---|---|
| 1 | A new rule and an existing rule match the same transaction: which decides? | The **older** rule, whatever the length of the texts; starting rules are the oldest, in the order of the starting list; editing keeps a rule's age; the person is told, before and after confirming, what an older rule holds back. Differs from the assumption (longest text) — [[0011-rule-precedence-the-oldest-rule-wins]] | User (principle), PO (wording, message) | SP-002, SP-004, SP-006, SP-010 |
| 2 | Can a category's kind be changed? | Yes, for every category except "Por categorizar", after a confirmation with the number of transactions that count differently; leaving "Despesa" removes the fixed-commitment mark (S-004/AC-11) | PO | SP-008 |
| 3 | Source of transactions moved by a category deletion | Set by hand stay set by hand; the others are decided by no rule until a rule created or changed later matches them; no re-evaluation at that moment | PO | SP-008 |
| 4 | Label of the kind of "Por categorizar" | "Por categorizar (conta como receita ou despesa conforme o sinal)" | PO | SP-008 |
| 5 | Equal rows against earlier imports | Compared **by count**: of *m* equal rows, as many are skipped as the account already holds. Differs from the assumption (literal reading) | PO | SP-007 (built by SP-004 since cycle 03) |
| 6 | What a formula cell gives | The stored value, otherwise empty; never the formula text, never evaluated; a row left without date or amount is rejected with its reason | PO | SP-005 |
| R1 | "How many transactions a rule currently matches" | Those the rule currently decides; the list is ordered oldest first | PO | SP-010 |
| R2 | "The last 12 months with data" | Twelve calendar months ending at the most recent month with data; with a shorter history, from the earliest month with data | PO | SP-013 |
| R3 | A deleted import and the history | It leaves the history; nothing about it is kept | PO | SP-014 |
| R4 | A newer starting list and an existing store | Only through "delete all data" | PO | SP-014 (and SP-002, which already said so) |

Not revised for these points, though they depend on a revised spec: SP-003, SP-009, SP-011 and SP-012. The first three were revised later, for the real files (next section).

## Real bank files — what they changed

Real exports of one bank arrived on 2026-12-27: four of a checking account (476 rows, one year, overlapping) and one of a credit card (67 rows). Their structure is in [[bank-export-formats]]; the files stay outside the repository and nothing of their content is in any record. The specs were checked against them by script.

| Spec | Version | What changed |
|---|---|---|
| SP-002 | 3 | Starting rules from the wording seen: rows categorized 14% → 49% (checking), 9% → 54% (card). Port bound before the token file; `time` replaces `chrono` |
| SP-003 | 2 | Reads the real file as it is: UTF-16 without a mark, header below the account data, footer ignored, decimal point, mapping proposed; account number and balances never shown, stored or logged |
| SP-004 | 3 | Criterion with the real wording; measured coverage |
| SP-005 | 3 | Header detection and decimal convention moved to SP-003; keeps Excel, choosing another header row (digits masked), debit and credit columns, `,` and tab, `aaaa-mm-dd` |
| SP-006 | 3 | The proposed rule text leaves out card and reference numbers |
| SP-007 | 3 | Overlapping exports proved (S-002/AC-12); header found by its names; row balance neither used nor stored |
| SP-009 | 2 | Grouping definition kept; the rule for a group uses the rule text, not the group's name |
| SP-011 | 2 | The sign of a card file is proposed and shown before importing; both sides of the bill payment caught by the starting rules although booked on different days |

Not affected: SP-001 (being built; SP-002 changes the order of its start-up steps), SP-008, SP-010, SP-012, SP-013, SP-014 — they read the same categories, rules and figures. Order, waves and dependencies did not change; SP-003 gained one task (T-037).

**Still not seen:** an Excel export, another bank, separate debit and credit columns, a card file with negative purchases. SP-005 says what it assumes. An optional test, `real_samples`, runs on the owner's own files when `BANK_CLASSIFIER_SAMPLES_DIR` is set and prints counts only.

## Review and security audit of cycle 01 — what they changed

Only SP-002 (version 4) and the architecture (revision 6). Order, waves and dependencies did not change, and SP-002 was not split.

| Finding | Where it is closed |
|---|---|
| C1 a fixed port lets another account plant a service worker | SP-002 Behavior 1a, 1c, 1d; T-038, T-039, T-040; [[0015-free-port-at-each-start-and-one-instance-per-data-folder]] |
| C2 token file, C3 open data folder, unfinished request at the stop | SP-002 Behavior 1, 1a, 1b; T-038 |
| C4 `chrono` | SP-002 Behavior 4; T-006 |
| F1 (scan part), F2, F3 | SP-002 Behavior 1f; T-039 |
| Suggestions of the review | 1 to 7 in T-038, T-039 and T-040; 8 declined, reason in SP-002 "Revisions" |

SP-003 to SP-014 name no port and keep nothing in the browser, so none was revised for these findings. Until SP-002 is accepted, real statements should not be loaded: the fixed port of SP-001 is still there.

## Reports of cycle 02 — what they changed

SP-003 (version 3) and the new SP-015; architecture revision 7. The specs from SP-005 on move one place in the order; their waves and dependencies are the same. SP-015 is not inside SP-003 because that spec is already L and has everything the import needs without it. It comes after SP-004, so that the owner's first real import and totals do not wait, and it depends on SP-003 because the home screen leads to the import.

**A spec that adds a migration must have SP-015 in its `depends_on`.** No planned spec adds one today.

| Finding | Where it is closed |
|---|---|
| QA 1 the page repeats an advice that cannot work | SP-003 Behavior 10; T-042 |
| QA 2 a refused start shows only a code | SP-015 Behavior 3; T-045 |
| QA 3, security C6 invisible and direction characters | Names: SP-015 Behavior 4, T-045. Direction of what is shown: SP-003 Behavior 9, T-011 |
| QA 4 no next step after the first account | The action: SP-003, T-011. The look: SP-015 Behavior 5, T-046 |
| QA 5 tiles between 640 and 831 px | SP-015 Behavior 6; T-046 |
| Security C7, review 5 permissions of the store | SP-015 Behavior 2; T-044 |
| Security C8 `font-src 'self'` | [[architecture]] §7.4, [[0007-protect-the-loopback-api-from-other-web-pages]] |
| Review 1 to 4 migrations | [[architecture]] §4.2, [[0003-embedded-relational-store-money-in-cents]], SP-015 Behavior 1; T-044 |
| Review, ADR 0013 | [[0013-date-library-time-instead-of-chrono]], "Amendments" |

## Reports of cycle 03 — what they changed

SP-004 (version 5), SP-005 (5), SP-007 (5), SP-011 (4), SP-014 (4), SP-015 (2); architecture revision 8. The order and the waves are the same. SP-005 and SP-007 now depend on SP-004 too, which comes before them anyway. SP-004 needs no migration, so it does not depend on SP-015.

| Finding | Where it is closed |
|---|---|
| QA 1, review 5 a card file enters as money in | SP-004 Behavior 9, TC-4; T-048, T-049; [[0016-a-file-that-is-mostly-money-in-is-confirmed]]. Read correctly: SP-011, TC-3 |
| QA 2 the same file twice | SP-004 Behavior 8, S-002/AC-6, 7, 11, 12, TC-5 to TC-7; T-048 |
| Review 1 moved columns with an empty last cell | SP-005 Behavior 4c, TC-3; T-051 |
| QA 3, review 2 a file without a header loses its first row | SP-005 Behavior 4a, TC-4; T-051 |
| QA 4 "Débito" chosen alone | Confirmation: SP-004 TC-4. Refused: SP-005 Behavior 5, TC-7; T-016 |
| Security C10, review 3 the account line shown as the header | SP-005 Behavior 4a, TC-5; T-051 |
| Review 4 `Data (valor)` and columns per currency | SP-005 Behavior 4b, TC-6; T-051 |
| QA 5 the reading below the fold, QA 10 the result without account and file | SP-004 Behavior 10, TC-9; T-049 |
| QA 6 leaving during an import | SP-004 Behavior 10, TC-8; T-050 |
| QA 7 a CSV with commas or tabs told that it is not a CSV | SP-005 Behavior 6 reads it, S-002/AC-8. **Dropped:** a separate sentence for PDF, because the one that exists says what to do |
| QA 8 every date in another format | SP-005 Behavior 7, TC-8; T-051, T-017 |
| QA 9 three clicks fired by a script | **Dropped:** a person cannot do it, and since SP-004 the second import adds nothing. The test of the double click is in T-050 |
| Security, memory at the limits | Measured again by T-015; bounded before publication ([[architecture]] §7.5) |
| Security C9 the card exception too wide | Closed in `.gitleaks.toml` (commit 9fcfc42): only the nine exact values pass |
| Security C6, C7 | SP-015, as planned |
| Tests proposed by QA | Double click and leaving: T-050. Killed and interrupted import: SP-015/TC-11, T-045. No header: T-051. Card into a checking account: T-048 |

**Security C5: still open, in no spec (infra).** The guard that runs the project's scan before a commit exists in the team's plugin (its commit `b857dd4`), but the copy that `AGENTS.md` tells every session to run, `.develop/team/scripts/guard-commit.sh`, is the earlier one. Checked on 2026-12-27 with invented data in a throw-away repository: an IBAN and a file with the shape of a statement pass the copy (exit 0) and are refused by `scripts/secret-scan`. It closes when the copy is updated and the same check gives a refusal. Until then, run `sh scripts/secret-scan` by hand before every commit. The other half of C5, proof that a fixture is invented, is first needed by SP-005, which commits `.xls` fixtures: its TC-2 covers the document properties, and the fixtures are invented by the task that adds them.

## Before the first spec starts

- Commit and push to `main` were authorized by the user on 2026-12-26 (`state.md`). Until T-039 is built, stage the files and run `sh scripts/secret-scan` before each commit: the scan does not see untracked files.
- The advisory database must be reachable from this machine, or the dependency audit stays "not run" and the foundation gate does not close ([[design]] finding 6; `scripts/dependency-audit` never passes offline).
- Approval points still ahead: `specs` (this plan), `foundation` (after SP-001), `spec` (each one).
