---
id: plan
title: Spec plan — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: architect
---

# Spec plan — Bank Classifier

The sequence the team executes, from [[architecture]] (revision 11, variant `rust`) and the eight MVP stories of [[backlog]]. Nothing is implemented without a spec; a spec starts only when the specs it depends on are accepted. Specs of the same wave do not depend on each other and may run at the same time; waves never overlap. With `cycle.worktrees: false` the team runs one spec at a time, in `order`.

## Sequence

| Wave | Order | Spec | Story | Depends on | Owners | Size | Criteria |
|---|---|---|---|---|---|---|---|
| 1 | 1 | [[SP-001-foundation-walking-skeleton-and-local-pipeline]] | — (foundation) | — | infra, dev-backend, dev-frontend | L | 10 technical |
| 2 | 2 | [[SP-002-store-starting-data-shell-and-first-account]] | S-001 | SP-001 | dev-backend, dev-database, dev-ux, dev-frontend, infra | L | S-001/AC-1, 13 technical |
| 3 | 3 | [[SP-003-import-a-csv-statement]] | S-001 | SP-002 | dev-backend, dev-frontend | L | S-001/AC-2, 3, 7, 8, 9, 11, 12, 13, 14, 7 technical |
| 4 | 4 | [[SP-004-categorize-on-import-and-totals-by-category]] | S-001 | SP-003 | dev-backend, dev-frontend | L | S-001/AC-4, 5, 6, 10; S-002/AC-6, 7, 11, 12; 9 technical |
| 5 | 5 | [[SP-006-correct-a-category-and-teach-a-rule]] | S-003 | SP-004 | dev-backend, dev-frontend | L | S-003/AC-1 to 11; 5 technical |
| 5 | 6 | [[SP-015-safe-updates-explained-refusals-and-home-screen]] | — (reports of cycles 02 and 04) | SP-003 | dev-database, dev-backend, dev-ux | M | 12 technical |
| 6 | 7 | [[SP-010-manage-rules]] | S-004, S-003 | SP-006 | dev-backend, dev-frontend | L | S-004/AC-7 to 10; S-003/AC-12; 6 technical |
| 6 | 8 | [[SP-016-import-history-and-delete-an-import]] | S-008, S-002 | SP-004 | dev-backend, dev-frontend | M | S-002/AC-10; S-008/AC-1, 2, 3; 3 technical |
| 7 | 9 | [[SP-007-remembered-mapping-duplicates-and-import-history]] | S-002 | SP-004 | dev-backend, dev-frontend | M | S-002/AC-4, 5; 4 technical |
| 8 | 10 | [[SP-011-credit-card-accounts-and-internal-transfers]] | S-005 | SP-004, SP-006, SP-007 | dev-backend, dev-frontend | M | S-005/AC-1 to 9; 4 technical |
| 8 | 11 | [[SP-008-manage-categories]] | S-004 | SP-006, SP-010 | dev-backend, dev-frontend | M | S-004/AC-1 to 6, 11 |
| 8 | 12 | [[SP-009-group-transactions-by-merchant]] | S-006 | SP-006 | dev-backend, dev-frontend | M | S-006/AC-1 to 7; 1 technical |
| 9 | 13 | [[SP-012-monthly-report]] | S-007 | SP-008, SP-009, SP-011 | dev-backend, dev-ux, dev-frontend | L | S-007/AC-1 to 8; 2 technical |
| 10 | 14 | [[SP-013-evolution-over-time]] | S-007 | SP-012 | dev-backend, dev-frontend | M | S-007/AC-9 to 13 |
| 10 | 15 | [[SP-014-delete-an-import-an-account-or-all-data]] | S-008 | SP-008, SP-011, SP-016 | dev-database, dev-backend, dev-frontend | M | S-008/AC-4 to 8; 2 technical |
| 10 | 16 | [[SP-005-excel-files-header-row-and-more-formats]] | S-002 | SP-003, SP-004, SP-007, SP-011 | dev-backend, dev-frontend | L | S-002/AC-1, 2, 3, 8, 9; 9 technical |

**Why this order (2026-12-27, after cycle 05).** Two things could not be undone: a rule and an import. The owner is waiting to correct the real movements until a wrong rule can be removed, so SP-010 comes next; it needed SP-008 only for `GET /rules`, which it now builds. Deleting an import comes in the same cycle: it touches other files, and once rules have been taught, starting again with an empty folder is no longer a way out. It must also exist before the card, where a second account and the choice of sign make a wrong import more likely. After that the order is the earlier one: remembered mapping, card, categories, groups, reports, the rest of the deletions, and Excel last, because the owner's bank exports CSV.

16 specs, 64 tasks (dev-backend 29, dev-frontend 26, infra 3, dev-ux 3, dev-database 3), 86 story criteria (77 at first; the requirement points added S-002/AC-11, S-003/AC-10, S-003/AC-11 and S-004/AC-11; the real files added S-001/AC-12, AC-13, AC-14 and S-002/AC-12; the checks of cycle 05 added S-003/AC-12).

## Stories and their specs

| Story | Specs | A story is accepted when |
|---|---|---|
| S-001 Import a CSV statement and see totals by category | SP-002, SP-003, SP-004 | SP-004 is accepted |
| S-002 Excel import, remembered mapping, duplicates | SP-004, SP-016, SP-007, SP-005 | SP-005 is accepted |
| S-003 Correct a category and teach a rule | SP-006, SP-010 | SP-010 is accepted |
| S-004 Manage categories and rules | SP-010, SP-008 | SP-008 is accepted |
| S-005 Checking and card without double counting | SP-011 | SP-011 is accepted |
| S-006 Group transactions by merchant | SP-009 | SP-009 is accepted |
| S-007 Monthly report and evolution | SP-012, SP-013 | SP-013 is accepted |
| S-008 Delete my data | SP-016, SP-014 | SP-014 is accepted |

## Critical path

`SP-001 → SP-002 → SP-003 → SP-004 → SP-006 → SP-010 → SP-008 → SP-012 → SP-013` (nine specs). One shorter: `… SP-004 → SP-007 → SP-011 → SP-012 → SP-013`, also with SP-006 or SP-009 in the place of SP-007. Anything that delays SP-010, SP-008, SP-007 or SP-011 delays the report.

**What the owner can do, and when.** Since SP-004: load the exports of the checking account, which overlap. **After cycle 06 (SP-010 and SP-016): load the real files for good, correct and teach, and undo either.** After SP-007: import without choosing columns. After SP-011: load the card. After SP-013: every report, which is the point the owner named as finished. After SP-014: delete an account or everything. After SP-005: Excel and the exports of other banks.

Not on the critical path: SP-015, SP-016, SP-014 and SP-005.

## What may run in parallel

With `cycle.worktrees: false` specs run one at a time, in `order`. Two specs of one wave may share a cycle when they do not touch the same files.

**Cycle 06: SP-010 and SP-016 together.**

| Step | Tasks at the same time | Files |
|---|---|---|
| 1 | T-058, then T-059, by the same dev-backend | contract, generated types, `platform/http.rs`, `platform/logging.rs`, `rules_http.rs`, `reporting/http.rs` · then contract, generated types, `platform/http.rs`, `importing` |
| 2 | T-026 rules (dev-backend) · T-060 order (dev-backend) · T-027 "Regras" (dev-frontend) · T-061 "Movimentos" (dev-frontend) · T-056 "Histórico" (dev-frontend) | `categorization`, `shared/text.rs` · `reporting` · `screens/rules`, `RulesScreen` · `TransactionsScreen`, `screens/transactions` · the history screen |
| 3 | T-062 rules, then T-063 import, by the same dev-frontend | `e2e`, both can touch `TransactionsScreen` |

T-027 and T-056 may start after T-058 and T-059 respectively; T-026, T-060, T-027 and T-061 need only T-058, but T-026 may touch `importing/store.rs` only after T-059.

**Files more than one task touches**, each only its own lines: `contracts/openapi.yaml`, `web/src/api/schema.gen.ts` and `platform/http.rs` (T-058, T-059: one after the other); `api/client.ts` (T-027, T-056, T-061); `App.tsx` and `navigation.ts` (T-027, T-056); `messages/pt-PT.ts` (T-027 `rules`, T-056 `history` and one sentence of `import`, T-061 `transactions`); `styles/components.css`, the gallery and [[design-system]] (T-027, T-056, T-061); `tests/business/main.rs` (T-058, T-059, T-026, T-060); `RuleCreatedMessage` is written by T-027 and used by T-061 through the property agreed in both; `TransactionsScreen` (T-061, T-062, T-063: one after the other).

Each agent builds in its own target folder. Each spec keeps its own change record. If SP-016 is sent back, SP-010 is committed without it, and the other way round: neither needs the other.

- Wave 7: SP-007 alone: T-055, T-020, T-021.
- Wave 8: SP-011, SP-008, SP-009, in this order; SP-008 and SP-009 work in other files and could share a cycle. All add a navigation entry. Inside SP-011, T-028 beside T-029, then T-057.
- Wave 9: SP-012.
- Wave 10: SP-013 (evolution), SP-014 (deletion, settings, start) and SP-005 (file readers). Inside SP-014, T-064, then T-035, then T-036. Inside SP-005, T-051 beside T-015, then T-016, then T-017.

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

**A spec that adds a migration must have SP-015 in its `depends_on`** and, if it comes before SP-014, takes T-064 with it. No planned spec adds one today.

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

**Security C5: closed** by the audit of cycle 04, which saw the guard refuse the invented cases. What it was: the guard that runs the project's scan before a commit exists in the team's plugin (its commit `b857dd4`), but the copy that `AGENTS.md` tells every session to run, `.develop/team/scripts/guard-commit.sh`, is the earlier one. Checked on 2026-12-27 with invented data in a throw-away repository: an IBAN and a file with the shape of a statement pass the copy (exit 0) and are refused by `scripts/secret-scan`. The other half of C5, proof that a fixture is invented, is first needed by SP-005, which commits `.xls` fixtures: its TC-2 covers the document properties, and the fixtures are invented by the task that adds them.

## Reports of cycle 04 — what they changed

SP-006 (version 5), SP-015 (3), SP-007 (6), SP-011 (5), SP-005 (6), SP-012 (3), SP-013 (4), SP-014 (5); SP-008, SP-009 and SP-010 only change place; story S-007 (2); architecture revision 9. This section replaces what the earlier ones say about the order.

| Finding | Where it is closed |
|---|---|
| QA 1 "Saldo" read as the bank balance | SP-004 version 6, built. Same name in SP-012, SP-013 and S-007/AC-2 |
| QA 2 card spending in no total | The sentence: SP-004 version 6, built. The purchases: SP-011, which removes the sentence, TC-4 |
| QA 3, QA 7, review 2, review 3 | Closed in cycle 04 |
| QA 4 the uncategorized note without an action | SP-006 Behavior 7, TC-1; T-019 |
| QA 5 an import that fails after leaving the screen | SP-007 Behavior 5b, TC-4; T-021. Nothing is stored and trying again is safe, so it can wait |
| QA 6 accounts not named when there are two | SP-011 Behavior 5, S-005/AC-9; T-029. Until then the interface cannot create a second account |
| QA 8 percentages that add up to 101% | SP-012 Behavior 3; T-032 |
| Security C11 amounts that overflow the sums | SP-015 Behavior 7, TC-12; T-045: at most 9 digits before the decimals |
| Review 1 the same file read by another date column | SP-007 Behavior 5a, TC-3; T-021: a warning. [[0012-duplicates-by-count-without-the-row-balance]], "Amendments" |
| Review 4 a row repeated between pages during another import | SP-014 Behavior 5, TC-2; T-036. Until deletion exists a row is seen twice, never missed, and only with two windows |
| T-013 the row number outside the read model | [[architecture]] §4.3: with the next migration, not a reason for one |
| T-014 `category_kind` in the totals | SP-006 Behavior 8, TC-2; T-052 |
| Security, the list slow with 210 000 movements | **No work now:** ten times the target; 0.14 s at the target. [[architecture]] §7.5, before publication. The three readings of the list per visit become one: SP-006 Behavior 8 |
| Security C6, C7 | SP-015, as planned, now next |
| Security C10; cycle 03 review 1, 2, 4 and QA 3, 4, 8 | SP-005 (T-051, T-016), now last. The files of the owner's bank do not have these forms, and a debit column alone is stopped by the confirmation |
| Tests proposed by QA | Failure after leaving: T-021. Negative total: T-019. Text and dates of the summary: built, and T-052. **Dropped:** four overlapping files and the list summed over its pages in the interface, already proved through the API (S-002/AC-12, SP-004/TC-1) |

## Reports of cycle 05 — what they changed

New: SP-016 and [[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]]. SP-010 (version 5), SP-007 (7), SP-008 (5), SP-014 (6); SP-009, SP-011, SP-012, SP-013 and SP-005 change place, SP-009 and SP-012 with one more test; stories S-003 (3) and S-004 (2); architecture revision 11. The tables of the earlier cycles are kept as they were written: where they say SP-014 for deleting an import, or SP-007 for the history, read SP-016.

| Finding | Where it is closed |
|---|---|
| QA 1, board 32 a wrong rule cannot be undone; the message names a list that does not exist | SP-010: "Anular regra" at once (Behavior 7, TC-3), "Regras" later (Behavior 6), link in the message; T-026, T-027, T-061 |
| QA 2, the part left: a movement back in "Por categorizar" stays set by hand | SP-010 Behavior 8, S-003/AC-12; T-026. The same after deleting a category: SP-008, S-004/AC-5; T-022 |
| QA 3, 4, 8; review 1 to 5; security C12 | Closed in cycle 05 |
| QA 5 a store damaged in the middle | SP-014 Behavior 6, TC-3; T-064. Low: nothing is lost by waiting, and there is no migration before it that could copy a damaged store over a good copy |
| QA 6 a declined rule is not offered again | SP-010 Behavior 7, TC-4; T-061 |
| QA 7 nothing puts first what repeats most | SP-010 Behavior 9, TC-5; T-060, T-061. Not left for SP-009, which comes after the owner's first session. The 11, 48 and 87 corrections to 25%, 10% and 0% are those of this order; from the top of the list they were 19, 53 and 85 with the earlier rule text |
| Security, rule texts keep invisible characters | SP-010 Behavior 10, TC-6; T-026 |
| Security, rule creation slow on a hostile store | **No work now**: 0.04 s on a usual one. [[architecture]] §7.5, before publication |
| Board 16, 18, 20, 22 | SP-005, as planned (T-051, T-016) |
| Board 25 another date column | SP-007 Behavior 5a, as planned (T-021) |
| Tests proposed by QA | Wrong rule, right rule, import: T-026. Thirty corrections by keyboard, reload with the dialog open, two tabs: T-062. Damaged store: T-064. The preview equal to what changes: built |
| Found while planning | Deleting an import also removes movements that a later, overlapping file had: SP-016 Behavior 3, TC-3; T-056, T-059 |

## Before the first spec starts

- Commit and push to `main` were authorized by the user on 2026-12-26 (`state.md`). Until T-039 is built, stage the files and run `sh scripts/secret-scan` before each commit: the scan does not see untracked files.
- The advisory database must be reachable from this machine, or the dependency audit stays "not run" and the foundation gate does not close ([[design]] finding 6; `scripts/dependency-audit` never passes offline).
- Approval points still ahead: `specs` (this plan), `foundation` (after SP-001), `spec` (each one).
