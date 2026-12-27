---
id: plan
title: Spec plan — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: architect
---

# Spec plan — Bank Classifier

The sequence the team executes, from [[architecture]] (revision 19, variant `rust`) and the eight MVP stories of [[backlog]]. Nothing is implemented without a spec; a spec starts only when the specs it depends on are accepted. Specs of the same wave do not depend on each other and may run at the same time; waves never overlap. With `cycle.worktrees: false` the team runs one spec at a time, in `order`.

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
| 7 | 9 | [[SP-017-a-program-the-owner-can-open]] | — (report of cycle 06) | SP-015 | infra, dev-backend, dev-frontend | L | 12 technical |
| 7 | 10 | [[SP-018-corrections-before-daily-use]] | — (reports of cycle 06) | SP-010, SP-016 | dev-frontend, dev-database | S | 7 technical |
| 7 | 11 | [[SP-007-remembered-mapping-duplicates-and-import-history]] | S-002 | SP-004 | dev-backend, dev-frontend | M | S-002/AC-4, 5; 4 technical |
| 8 | 12 | [[SP-011-credit-card-accounts-and-internal-transfers]] | S-005 | SP-004, SP-006, SP-007 | dev-backend, dev-frontend | M | S-005/AC-1 to 9; 5 technical |
| 9 | 13 | [[SP-019-corrections-after-the-card]] | — (reports of cycle 07) | SP-007, SP-011, SP-016 | dev-backend, dev-frontend | M | 7 technical |
| 10 | 14 | [[SP-012-monthly-report]] | S-007 | SP-006, SP-011, SP-019 | dev-backend, dev-ux, dev-frontend | L | S-007/AC-1 to 8; 5 technical |
| 11 | 15 | [[SP-013-evolution-over-time]] | S-007 | SP-012, SP-019 | dev-backend, dev-frontend | M | S-007/AC-9 to 13; 3 technical |
| 12 | 16 | [[SP-020-months-that-look-complete]] | — (reports of cycle 08) | SP-012, SP-013, SP-019 | dev-backend, dev-frontend | M | 10 technical |
| 12 | 17 | [[SP-008-manage-categories]] | S-004 | SP-006, SP-010, SP-019 | dev-backend, dev-frontend | M | S-004/AC-1 to 6, 11; 3 technical |
| 13 | 18 | [[SP-014-delete-an-import-an-account-or-all-data]] | S-008 | SP-008, SP-011, SP-016 | dev-database, dev-backend, dev-frontend, infra | M | S-008/AC-4 to 8; 4 technical |
| 14 | 19 | [[SP-021-last-corrections]] | — (reports of cycle 09) | SP-008, SP-013, SP-014, SP-020 | dev-backend, dev-database, dev-frontend | S | 7 technical |
| 14 | 20 | [[SP-009-group-transactions-by-merchant]] | S-006 | SP-006, SP-012 | dev-backend, dev-frontend | M | S-006/AC-1 to 7; 3 technical |
| 14 | 21 | [[SP-005-excel-files-header-row-and-more-formats]] | S-002 | SP-003, SP-004, SP-007, SP-011 | dev-backend, dev-frontend, infra | L | S-002/AC-1, 2, 3, 8, 9; 12 technical |
| 15 | 22 | [[SP-022-the-last-gate]] | — (the end) | SP-005, SP-009, SP-014, SP-017, SP-021 | dev-frontend, infra, qa | M | 6 technical |

**Why this order now (2026-12-27, after cycle 09): the last cycle.** SP-021 comes first: it is small, corrects what the owner has already, and writes the contract of the three. SP-009 and SP-005 follow at the same time, in Reporting and in Importing. SP-022 closes: its tests are built with the others, and its checklist is gone through on the file the owner downloads.

**Why the order was this (2026-12-27, after cycle 08): two cycles to the end.** Cycle 09 has SP-020, SP-008 and SP-014; cycle 10 has SP-009 and SP-005. SP-020 comes first because the owner meets it at the next import. SP-008 was already waiting. SP-014 comes with them and not with SP-005: both work in Importing, and SP-014 also closes what can leave the owner without a way out (a damaged store, a folder left open). SP-009 passes to cycle 10, where it is in Reporting and SP-005 in Importing, so nothing meets; until then "Onde gastou mais" and "Mais repetidos primeiro" already answer most of it. SP-005 stays last: the owner's bank exports CSV and no file of another bank exists.

**Why this order now (2026-12-27, after cycle 07).** The owner will load a year of a checking account and a card, correct the categories, and then want to see where the money goes month by month. So the reports, which were the last wave, come next: SP-012 and SP-013. They waited for SP-008 and SP-009, and neither was needed. The mark of fixed commitment is in the starting data, and names and kinds are read at each request; of the groups the report needs only the calculation, which moves into SP-012. SP-019 comes first, because a movement counted twice, or a card with missing months, makes every report wrong. SP-008 shares the cycle: it is in other files, and who corrects a year of movements soon wants a category that is not in the list. SP-009 waits: the list that starts with what repeats most already gives one rule for many movements.

**Why SP-017 and SP-018 come first (2026-12-27, after cycle 06).** QA approves the use with the real checking files, and the owner has no way to run the product. SP-018 corrects what the owner would meet in the first sessions. Then the card, which the owner has and the screen says is missing.

**Why this order (2026-12-27, after cycle 05).** Two things could not be undone: a rule and an import. The owner is waiting to correct the real movements until a wrong rule can be removed, so SP-010 comes next; it needed SP-008 only for `GET /rules`, which it now builds. Deleting an import comes in the same cycle: it touches other files, and once rules have been taught, starting again with an empty folder is no longer a way out. It must also exist before the card, where a second account and the choice of sign make a wrong import more likely. After that the order is the earlier one: remembered mapping, card, categories, groups, reports, the rest of the deletions, and Excel last, because the owner's bank exports CSV.

22 specs, 92 tasks (dev-backend 39, dev-frontend 36, infra 8, dev-database 5, dev-ux 3, qa 1), 86 story criteria (77 at first; the requirement points added S-002/AC-11, S-003/AC-10, S-003/AC-11 and S-004/AC-11; the real files added S-001/AC-12, AC-13, AC-14 and S-002/AC-12; the checks of cycle 05 added S-003/AC-12).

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

What is left: `SP-021`, `SP-009` and `SP-005` at the same time, then `SP-022`. Inside them the longest line is T-086 → T-051 → T-016 → T-090 → the gate, the push and the run → T-092.

**What the owner can do, and when.** Built: load the checking account and the card, correct, teach, undo either, see each month, compare months and follow one category. Built in cycle 09, and not yet in the version the owner has: be told when a statement is missing at the end; create, rename, mark and delete categories; delete an account or everything; know where the data is; and have a damaged store explained. **After cycle 10:** the groups as a screen, one rule for a whole group, Excel, and the CSV files of other banks. That is the whole MVP.

## When the product is finished

Each line can be checked, and all of them are needed. Then the team stops: what is in [[prd]] §5 or in "Next" of [[roadmap]] starts only when the owner asks for it. Who proves each line, how, and where it is written: [[SP-022-the-last-gate]] Behavior 6; the report is `.develop/cycles/10/last-gate.md`.

1. **Every criterion of S-001 to S-008 is met**: the 86 are in one spec each, every spec is accepted, and QA has a line "met" for each one, with a test that names it. S-007/AC-13 is met by keyboard and by what the browser gives to a screen reader; a real one stays "not verified", and the owner is not asked for it.
2. **It opens by double click**: a green run on Windows and on both kinds of Mac of the commit that is delivered (SP-017), with the end-to-end suite in the three engines.
3. **Journeys J1 to J6 of the PRD**, each done once from the start to the end on that program, without a terminal and without the network; J1 in under 5 minutes and J2 in under 1.
4. **The figures are right**: on the owner's real files, by script and with counts only, each movement is there once and every monthly total is that of the files, to the cent.
5. **The limits of PRD §6 and §7 are measured**: 5 000 rows in under 10 seconds, every report in under 2 with 20 000 movements, no request to another address, nothing personal in the log or in the repository, axe without serious violations in both themes and at 320 px.
6. **Nothing open above low**: no finding high or medium on the board; each low one is closed or accepted in writing in this plan.
7. **The gate of the last commit is green** (`sh scripts/pipeline`), and the guide and the README describe that version, with nothing "still to come".
8. **The owner has used it once with their own files**, on their own computer, following only the guide, and says what stopped them. Only the owner can do this one. They already opened version 2026-12-27-120b005 without problems; what is left is one sitting with the last version (SP-022 Behavior 7). The team does not stay open for it: with lines 1 to 7 met, the state is "finished, waiting for the word of the owner". It is not a new round of requirements: what stopped them is corrected, the rest goes to "Next".

"Finished" does not say that it reads the files of any bank: it has read those of one ([[SP-005-excel-files-header-row-and-more-formats]], "What is built on invented files").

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

**Cycle 07: SP-017, SP-018, SP-007 and SP-011.**

| Step | Tasks at the same time | Files |
|---|---|---|
| 1 | T-055 contract (dev-backend) · T-070 store (dev-database) · T-071 list (dev-frontend) | contract, generated types, `platform/http.rs`, `logging.rs`, `refusal_text.rs` · `platform/store.rs`, `migrations.rs`, the deletion in `importing/store.rs` · `walk.ts`, `TransactionsScreen`, `Pages` |
| 2 | T-065, then T-066, by one dev-backend · T-020, then T-028, by another · T-029 (dev-frontend, after T-071) | `platform/startup.rs`, `session.rs`, `refusal_text.rs`, `logging.rs`, `files.rs` · `importing`, `reporting` tests · the new screen "Contas", `TransactionsScreen`, `SummaryPanel`, `App.tsx`, `navigation.ts` |
| 3 | T-067 (dev-frontend, after T-065) · T-021 (dev-frontend, after T-020), then T-057 (after T-028 too) | two screens, `e2e/start`, `e2e/stopped-program`, the harness · `ImportScreen`, `screens/import`, `api/client.ts`, `Shell` |
| 4 | T-068, then T-069 (infra) · T-072 (dev-frontend) | `.github`, `scripts/check-program.mjs`, `infra.md`, `config.yml`, `docs`, README · `e2e` |

T-065 may start in step 1 on `session.rs`; it writes `logging.rs` and `refusal_text.rs` after T-055. T-068 may write the workflow from the table in SP-017 Behavior 1 before T-066 ends.

**Files more than one task touches**, each only its own lines: `messages/pt-PT.ts` (T-067 `openFromStart` and `notResponding`; T-021, then T-057 `import`; T-029 `accounts` and `transactions`; T-071 `transactions`); `tests/business/main.rs` (T-055, T-070, T-065, T-066, T-020, T-028); `importing/store.rs` (T-070 what deletes, T-020 the rest); `styles/components.css`, the gallery and [[design-system]] (T-021, T-029, T-057). One after the other: `TransactionsScreen` (T-071, T-029), `ImportScreen` (T-021, T-057), `logging.rs` and `refusal_text.rs` (T-055, T-065, T-066), the mapping (T-055, T-020, T-028).

**Gate and commits.** Four change records, one gate, commits in the order SP-017, SP-018, SP-007, SP-011. None needs a later one: if the card is late, the cycle closes with SP-017 and SP-018 and the other two pass to cycle 08. SP-011 depends on SP-007 and shares its cycle, an exception to the rule of waves: its tasks T-028, T-057 and T-072 start only when those of SP-007 they name are done, and if SP-007 is sent back so is SP-011. SP-017 is accepted only with a green run on the three machines, which exists after the push, and the first push of the workflow waits for the yes of the owner.

**Cycle 08: SP-019, SP-012, SP-013 and SP-008.** Fifteen tasks, six agents at most at the same time.

| Agent | In this order | Files |
|---|---|---|
| dev-backend A | **T-073 contract** · T-076 card payments · T-030 months and groups · T-033 evolution | the contract, generated types, `api/client.ts` · then only `reporting` (and, in T-076, `categorization/starting_data.rs`) |
| dev-backend B, after T-073 | T-074 file in another account · **T-022 contract of categories**, then categories · T-078 what a rule leaves | `importing` · the contract, `categorization`, `platform/logging.rs` · `change.rs`, `correction.rs`, `rules_http.rs` |
| dev-ux | T-031 charts and layout | `components`, [[design-system]], the gallery. Needs nothing: starts with T-073 |
| dev-frontend A, after T-073 | T-077 "Movimentos" · T-032 "Relatório" | `TransactionsScreen`, `screens/transactions`, `format` · `screens/report` |
| dev-frontend B, after T-073 | T-075 "Importar" and the note about the card · T-023 "Categorias" · T-079 "Regras" | `screens/import`, `InternalTransfers`, `MissingPurchases` · `screens/categories` · `screens/rules` |
| dev-frontend C | T-034 "Evolução" · T-080 the year, end to end | `screens/evolution` · `e2e`. Starts when T-031 says that the properties of the chart are settled, and T-077 and T-075 have said their first part is ready |

**First parts that others wait for**, each a small piece handed over and announced before the rest: T-073 (all), the contract in T-022 (T-023), `address.ts` and the lines of the totals in T-077 (T-032, T-034), the note in T-075 (T-032, T-034), the properties of `MonthColumns` in T-031 (T-034). The screens start on the contract and do not wait for the calculations. T-032 and T-034 need their own back-end task only for the end-to-end tests. T-022 waits for T-074 and not only for T-073, because the same agent does both.

**Files more than one task touches**, each only its own lines: `navigation.ts` and `App.tsx` (T-032, T-034, T-023: one entry each); `messages/pt-PT.ts` (T-075 `import` and the texts of older payments, T-077 `transactions`, T-032 `report`, T-034 `evolution`, T-023 `categories`, T-079 `rules`); `styles/components.css`, the gallery and [[design-system]] (T-031, T-075, T-077, T-023); `tests/business/main.rs`. One after the other: the contract, `schema.gen.ts`, `api/client.ts`, `platform/http.rs` (T-073, T-022); `categorization/store.rs` (T-022, T-078); all of `reporting` (T-073, T-076, T-030, T-033). Never both: `screens/transactions` is of T-077, but `InternalTransfers.tsx` is of T-075.

**Gate and commits.** Four change records, one gate, commits in the order SP-019, SP-012, SP-013, SP-008. SP-012 and SP-013 share a cycle although one depends on the other, as SP-007 and SP-011 did: if SP-012 is sent back, so is SP-013. **What gives way if the cycle is long is SP-008**: nothing of the others needs it and its contract comes apart, so T-022, T-023, T-078 and T-079 pass whole to cycle 09.

**Cycle 09: SP-020, SP-008 and SP-014.** Eleven tasks, five agents at most at the same time.

| Agent | In this order | Files |
|---|---|---|
| dev-backend A | **T-081 contract of SP-020 and SP-008** · T-022 categories · T-078 what a rule leaves | the contract, generated types, `platform/http.rs`, `reporting/http.rs`, `categorization` http files · then only `categorization` |
| dev-backend B, after T-081 | T-082 accounts behind · T-035 deletions, which begins with its own contract | `reporting` · the contract, `importing`, the new `datacontrol`, `categorization/purge` |
| dev-database | T-064 damaged store and data folder. Needs nothing: starts with T-081 | `platform/store.rs`, `migrations.rs`, `startup.rs`, `files.rs`, `settings.rs`, `logging.rs`, `refusal_text.rs` |
| dev-frontend A, after T-081 | T-083 incomplete months · T-036 "Contas" and "Definições", after the contract of T-035 | `screens/evolution`, `screens/report`, `Confirmation.tsx` · `screens/accounts`, `screens/settings` |
| dev-frontend B, after T-081 | T-023 "Categorias" · T-079 "Regras" | `screens/categories` · `screens/rules` |
| infra, last | T-084 the guide, when SP-017 is closed | `docs`, `README.md` |

**Files more than one task touches**, each only its own lines: `platform/logging.rs` (T-064 first; then T-022 and T-035, one event each for each operation); `navigation.ts` and `App.tsx` (T-023, T-036); `messages/pt-PT.ts` (T-083 `evolution`, `report`, `import`; T-036 `accounts`, `settings`; T-023 `categories`; T-079 `rules`); `styles/components.css`, the gallery and [[design-system]] (T-083, T-023, T-036); `tests/business/main.rs`. One after the other: the contract, `schema.gen.ts`, `api/client.ts` and `platform/http.rs` (T-081, T-035); `categorization/store.rs` (T-022, T-078).

**Gate and commits.** Three change records, one gate, commits in the order SP-020, SP-008, SP-014. SP-014 shares the cycle with SP-008 although it depends on it, an exception as before: only the proof of S-008/AC-6 with a category of her own needs T-022; if SP-008 is sent back, so is SP-014. **What gives way if the cycle is long is SP-014 without T-064**: T-035, T-036 and T-084 pass whole to cycle 10, and T-064 is committed on its own, because it touches nothing of theirs and protects the data.

**Cycle 10, the last: SP-021, SP-009, SP-005 and SP-022.** Fourteen tasks, seven agents at most at the same time.

| Agent | In this order | Files |
|---|---|---|
| dev-backend A | **T-086 contract of the cycle** · T-087 proof, card payments, month without the account · T-024 groups | the contract, generated types, `api/client.ts`, `platform/http.rs`, the two `http.rs` · then only `reporting`, and `categorization/card_payments.rs` |
| dev-backend B, after T-086 | T-051 header and rows · T-016 header chosen, debit and credit, separators | `importing`: `table.rs`, `row.rs`, `mapping.rs`, `csv_reader.rs`, `http.rs` |
| dev-backend C | T-015 spreadsheets. Needs nothing: starts with T-086 | a new file of `importing`, `Cargo.toml`, the settings, both fixture folders |
| dev-database | T-088 store that is a link. Needs nothing: starts with T-086 | `platform/store.rs` |
| dev-frontend A, after T-086 | T-089 last corrections · T-025 "Grupos" | `screens/evolution`, `screens/report`, the message of the deletion · `screens/groups` |
| dev-frontend B, after T-086 | T-017 "Importar" · T-090 journeys and limits, when T-016, T-024 and T-025 are done | `screens/import` · `web/measured`, one test in `web/e2e` |
| infra | T-091 criteria check and GitHub, from the start, closed after T-090 · T-085 the guide, after T-017, T-025 and T-089 | `scripts`, `.github`, `config.yml`, `infra.md` · `docs`, `README.md` |
| qa | T-092 the last gate, after the push and the green run | `.develop/cycles/10` |

T-024 waits for T-087 because both write in `reporting/store.rs`. T-016 waits for T-015 and T-051.

**Files more than one task touches**, each only its own lines: `messages/pt-PT.ts` (T-089 `evolution`, `report`, `settings`; T-025 `groups`; T-017 `import`); `navigation.ts` and `App.tsx` (T-025 only); `styles/components.css`, the gallery and [[design-system]] (T-025, T-017); `tests/business/main.rs`; `importing/mod.rs` (T-015 one line, T-051); `web/package.json` (T-090 one script). One after the other: the contract, `schema.gen.ts`, `api/client.ts` and `platform/http.rs` (T-086 only); `reporting` (T-086, T-087, T-024); `importing/http.rs` (T-086, T-051, T-016); `web/e2e/fixtures` (T-015, then who uses them).

**Gate and commits.** Four change records, one gate, commits in the order SP-021, SP-009, SP-005, SP-022 (without T-092). The push starts the run on the three machines; when it is green, T-092. SP-005 and SP-009 depend on nothing of each other: if one is sent back the others are committed, and it goes on alone in the same cycle. If the contract of T-086 is committed with parts that nobody fills yet, they answer as T-086 says. Nothing passes to a later cycle, because there is none: what cannot be closed goes to the owner as a decision.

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

## Reports of cycle 06 — what they changed

New: SP-017, SP-018 and [[0018-one-file-per-system-built-by-github-actions]]. SP-007 (version 8), SP-011 (7), SP-008 (6), SP-014 (7); SP-009, SP-012, SP-013 and SP-005 change place; architecture revision 13. No story changed.

| Finding | Where it is closed |
|---|---|
| QA, patience: started by a command in a terminal | SP-017 |
| QA, there is no other copy of the data and the product does not say so | The guide: SP-017 Behavior 13. "Definições": SP-014, as planned |
| Not verified in any cycle: Windows, macOS, Firefox, WebKit | SP-017 Behavior 12, TC-11 |
| QA, do not import the card yet | SP-007 and SP-011 |
| Board 40, review 6: by date, going back is often needless | SP-018 Behavior 1, TC-3; T-071 |
| Board 41, QA 6: "Seguinte" shows page 1 again after a correction without a rule | SP-018 Behavior 1, TC-1; T-071 |
| Board 40, review 5: a changed order opens page 2 without a message | SP-018 Behavior 3, TC-4; T-071 |
| QA 7, the message says somebody else changed the list | SP-018 Behavior 2, TC-5; T-071 |
| QA 1, the part left: a wrong rule changed later does not name the movement it began with | SP-008, with `released_count`: same answer, same screen. Until then the guide of QA stands: correct that movement too |
| QA 1, a category has no link to its movements | SP-011 Behavior 5, TC-5; T-029 |
| QA 5, how many leave the rule | SP-008, `released_count`, as noted |
| Board 34, security C14: the copy keeps deleted imports | SP-018 Behavior 5, TC-7; T-070. For an account: SP-014 |
| Board 39, security C15: rows past the end of the file | SP-018 Behavior 4, TC-6; T-070 |
| Security C10 | SP-005, as planned (T-051) |
| Security, rules slow on a hostile store | **No work now.** [[architecture]] §7.5 names the routes |
| Security, a file name that is empty or invisible | **Dropped:** a browser does not send one, and the date, the account and the count identify the import |
| 10 MB of screenshots in a cycle | [[architecture]] §6: at most 12 and 2 MB for each cycle. What is sealed stays |
| Tests proposed by QA | Double click on destructive buttons: T-071. Program killed during a deletion: T-070. The first session: T-072. The others were built in cycle 06 |

## Reports of cycle 07 — what they changed

New: SP-019 and [[0019-charts-are-plain-svg-beside-their-table]]. SP-012 (version 6), SP-013 (7), SP-008 (8), SP-009 (7), SP-014 (8), SP-005 (9), SP-017 (2); architecture revision 16; [[flows]]. No story changed.

| Finding | Where it is closed |
|---|---|
| Board 54, QA 8: the right account is told that the file belongs to the card; a small overlap is not told | SP-019 Behavior 1 to 3, TC-1, TC-2; T-074, T-075 |
| Board 51, review 6: the sign cleared without a word | SP-019 Behavior 5, TC-5; T-075 |
| Board 52, review 7: bills of a card never registered | SP-019 Behavior 6, TC-6; T-076 |
| Board 53, review 8: false alarms in very short files | SP-019 Behavior 1, TC-3; T-074. **Accepted:** a short file with three or more transfers between own accounts in both directions still asks for one tick |
| Board 55, QA 10: the note about older bills lost with a second card | SP-019 Behavior 6, TC-6; T-076. **Accepted:** a bill that is in the card file but paid earlier purchases cannot be told from the files |
| Board 56, QA 9: four texts at once | SP-019 Behavior 4, TC-4; T-075 |
| QA 7: `ux/flows.md` | Corrected with this plan. `errors.unexpected` was corrected in cycle 07 |
| `released_count`, and a rule changed later that does not name the movement it began with | SP-008 Behavior 5, TC-1, TC-2; T-078, T-079 |
| The renamed category of card payments | Found by SP-019 Behavior 7, TC-7, T-076; proved with the real renaming in SP-008/TC-3 |
| Board 20, security C10, and what is left of C16: names without digits | SP-005 Behavior 4a and 5b, TC-5, TC-10; T-051 |
| Board 16, 18, 22 | SP-005, as planned (T-051, T-016). Do not happen with the files of the owner |
| Board 25: the same file by another date column | Built by SP-007 Behavior 5a (a warning) in cycle 07: **can be closed** |
| Board 42, security C19: a stranger's pull request | SP-017 version 2; T-068, T-069. Before the first file is offered to the owner |
| Security C17 | Closed: text of architecture revision 14 and comment in the code |
| QA 6: a refund is income until corrected | **Accepted:** "Reembolsos" also holds what is not a purchase given back, such as a health insurance. The guide says it (T-069), and the report leads from the figure to the movement |
| Tests proposed by QA | The wrong account and back: T-075. A small overlap: T-074. A second, empty card: T-076. "Seguinte" on more than 1 000 in the browser: **dropped**, proved by the walks in the unit tests and by two rounds of QA by hand |
| Found while planning | A month without the card, or not finished, looks like a cheap month: "Relatório" and "Evolução" say what is missing (SP-012 Behavior 4, SP-013 Behavior 2) |

## Reports of cycle 08 — what they changed

New: SP-020 and [[0020-an-account-that-stops-is-told-from-its-own-movements]]. SP-008 (version 9), SP-014 (9), SP-009 (8), SP-005 (10); story S-006 (version 2, its note); architecture revision 17; [[flows]]. SP-012, SP-013 and SP-019 are committed and were not touched.

| Finding | Where it is closed |
|---|---|
| Board 65, review 6, QA 9: months after the last card statement look complete and cheaper | SP-020 Behavior 1 to 5, TC-1 to TC-6; T-082, T-083 |
| Review 6, the rest: a range before the card begins, the month where it begins, the words of the legend | SP-020 Behavior 4, TC-7; T-083 |
| Board 66, review 7: the first month shown can be wrong | SP-020 Behavior 6, TC-8; T-083 |
| Board 67, QA 11: half of the rows called a coincidence | SP-020 Behavior 7, TC-9; T-083 |
| QA 10: too much text before the chart | SP-020 Behavior 4; T-083 |
| Board 60, review 3: transfers to different phone numbers are one place | SP-009 Behavior 1a, TC-2; T-024 |
| Board 57: a copy put back on a Mac leaves the folder open | SP-014 Behavior 7, TC-4; T-064 |
| A damaged store that shows only a generic error | SP-014 Behavior 6, TC-3; T-064 |
| `released_count`, and what a changed rule leaves behind | SP-008 Behavior 5, TC-1, TC-2; T-078, T-079 |
| The renamed category of card payments | Built by SP-019 Behavior 7; proved with a real renaming in SP-008 Behavior 6, TC-3; T-022 |
| Board 16 (medium): a moved column reads a wrong amount | SP-005 Behavior 4c, TC-3; T-051 |
| Board 18, 22 (medium), 20 and security C10: no header, account line taken for the header, a "Débito" column alone | SP-005 Behavior 4a, 4b, 5, 5b, TC-4 to TC-7, TC-10; T-051, T-016 |
| QA: money moved to the owner's own savings counts as spending until its category is changed | **Accepted:** the product cannot know whose account it is. One correction makes a rule, and from SP-009 it can be made for the whole place |
| QA: "Onde gastou mais" first when most is uncategorized | **Dropped:** an order that changes from month to month is harder to read than one block further down |
| Tests proposed by QA | A card that stops one and three months before: T-083. Two wrong imports, one deleted, then the whole file: T-083, with TC-9 |

**Accepted, low, with no work planned:** a gap in the middle of a statement is told only by the bills without purchases; a date up to one year ahead is imported (SP-020 Behavior 1).

## Reports of cycle 09 — what they changed

New: SP-021 and SP-022. SP-009 (version 9), SP-005 (11); ADR 0020, "Changed again"; architecture revision 19; [[flows]]; [[roadmap]]. No story changed.

| Finding | Where it is closed |
|---|---|
| Board 77, QA 11 (medium): an old card statement imported on the same day says nothing | SP-021 Behavior 1, TC-1 to TC-3; T-087, T-089. By the bill, as QA proposes; the period declared by the file goes to "Next" |
| Board 75, review 5: joining the category of card payments makes bills of transfers | SP-021 Behavior 2, TC-4; T-087 |
| Board 76, security C26: the store itself a link | SP-021 Behavior 4, TC-6; T-088 |
| QA 8: a month of the checking account forgotten in the middle | SP-021 Behavior 3, TC-5; T-087, T-089 |
| Security: other open pages still show what was deleted | SP-021 Behavior 5, TC-7; T-089. The pages are not closed by the program: a sentence is enough on one computer |
| Board 16 (medium), 18, 20 with security C10, 22 (medium) | SP-005 Behavior 4a, 4b, 4c, 5, 5b; T-051, T-016 |
| Tests proposed by QA | Old card file with a later bill: T-087. A folder left by the older version in the middle of a write: done by hand in cycle 09 (90 cuts), **not repeated**, because only one version ever left such folders |
| Not verified: SP-014/TC-5, the guide against the program | SP-022, line 7; T-085, T-092 |

**Accepted, low, and why.** With the "Accepted" of the earlier tables, this is all that stays open at the end.

| What | Why it is accepted |
|---|---|
| C28 A crafted `.xls` can take gigabytes and end the program (security, cycle 10) | It needs a file made on purpose, the page says that the program ended, and the stored data was whole after every one. A smaller limit does not close it; what does (our own reader of the container, a new direct dependency, a child process) costs more than the risk for one person who imports files of their own bank |
| A closing line with a date ("Saldo final") in a file enters as a movement (QA, cycle 10, 7) | It cannot be told from a movement by its content, and guessing would leave out real ones. It is seen in the list after the import and the import can be undone |
| Amounts that can be read in two ways in a file that mixes conventions or uses commas for everything, such as `-1,234` beside rows with an amount and a balance (QA, cycle 10, 8) | Nothing in the file tells which one is true, all of them need an unusual file, none was seen in a real one, and the reading is on the screen before anything is stored |
| A comma file with whole euros and a balance with cents is refused whole (QA, cycle 10, 9) | The price of never losing the cents in silence; the message gives the way out |
| A proposed rule can still be a street or a kind of operation in an unusual description (QA, cycle 10; SP-006 1a, limits) | The dialog shows everything it takes before it is made, the text can be changed there, and the rule can be undone |
| Two criteria have no test of their own on Windows: S-001/AC-11 and S-008/AC-6 (last gate, 1) | Their tests run on the Macs and on Linux. On Windows the journey J6 finds 0 of 58 names left in the folder and 0 of 295 texts in output and log; the temporary folder and the amounts left in the data file were not looked at there |
| C29 Two data folders linked to one store file run two programs (security, cycle 10) | Only who makes such a link on purpose meets it, and the store stayed whole. A second lock file would remain in the person's folder after "delete everything" |
| QA 7: after creating a category, "Continuar com os movimentos por categorizar" goes to page 1 and not to the page she was on | The list and its filter are kept, and what she corrects changes the pages. Creating a category from the list itself would solve it better: "Next" |
| A savings account with one movement each quarter is told after 35 days | The text says "podem faltar" and how to make it go away |
| With two checking accounts, one forgotten in the middle of the year is not told | Nothing in the files shows it without false alarms |
| "Relatório" does not mark a month without the checking account | 0,00 € of income is the sign, and "Evolução" marks it |
| A renamed category of card payments does not count bills of another wording put there by hand | SP-021 Behavior 2: silence instead of a false note |
| SQLite checks one byte in 200 of a journal; `quick_check` does not compare the indexes | It takes a kill and a damaged disk at once |
| Two copies of a store used apart by an older version could share a journal | It takes going back to the old version, on both, and a cut |
| A store closed by force by 2026-12-27-120b005 in the middle of a write needs that version once | Nothing is lost; the window and the guide say what to do |
| The file of the data has a new date at each start | It is the price of knowing whose journal it is |
| Look-alike letters in names of categories | Only the person writes them |
| The folder's path in "Definições" has the name of the account of the computer | Only who holds the token sees it |
| Rules or lists slow with ten times the target | [[architecture]] §7.5, before publication |

## Before the first spec starts

- Commit and push to `main` were authorized by the user on 2026-12-26 (`state.md`). Until T-039 is built, stage the files and run `sh scripts/secret-scan` before each commit: the scan does not see untracked files.
- The advisory database must be reachable from this machine, or the dependency audit stays "not run" and the foundation gate does not close ([[design]] finding 6; `scripts/dependency-audit` never passes offline).
- Approval points still ahead: `specs` (this plan), `foundation` (after SP-001), `spec` (each one).

**Decided by the orchestrator when opening cycle 08:** SP-008 (T-022, T-023, T-078, T-079) moves whole to cycle 09, as this plan allows, so that one review, security check and QA fit the cycle.
