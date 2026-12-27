---
id: SP-007
title: Remembered mapping, duplicates skipped and import history
type: feature
status: pending          # pending | in progress | accepted
order: 8
wave: 6
depends_on: [SP-005]
story: S-002
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 4
external:
date: 2026-12-26
---

# SP-007 Remembered mapping, duplicates skipped and import history

## Goal

The monthly import takes a minute: the account remembers how its files are read, a file whose layout changed is noticed, transactions already present are not added twice, and Marta can see the history of what she imported.

## Scope

Included: storing the column mapping per account; importing without a mapping; `layout_changed`; duplicate recognition against earlier imports; `GET /imports`; the shortened import flow and the screen "Histórico de importações".

Not included: editing a remembered mapping without uploading a file; ready-made mappings per bank; deleting an import (SP-014).

Open requirement point 5 is **resolved** (PO, 2026-12-27 — see "Revisions" and [[plan]]): equal rows are compared **by count**, not by the literal reading this spec assumed. This spec is no longer blocked.

## Behavior

Read [[architecture]] sections 1.3 (Account, Import), 3.2 (`ImportPreview`, `ImportResult`, `ImportPage`) and [[prd]] assumption A5.

**1. Remembering.** Every successful `POST /imports` that carried a `mapping` stores it as the account's column mapping, replacing the previous one as a whole (header row, columns, amount mode, `positive_is_spending`), in the import's unit of work. `Account.has_mapping` becomes true. An import that fails stores no mapping.

**2. Preview with a remembered mapping.** When the account has a mapping and the request sends none, the preview uses the remembered one, before any proposal. It looks for the header by its **names**, not by its place, because the number of lines above it can change from one export to the next: the first of the candidate lines (SP-003 Behavior 4) that contains every mapped column name, and
- if there is one (exact text after trimming): returns `remembered_mapping` with `header_row` set to that line, `layout_changed: false` and `interpreted_rows`;
- if there is none: returns `layout_changed: true`, `remembered_mapping`, and what a first preview returns — `columns`, `sample_rows` and, when the names are recognised, a new `proposed_mapping` with its `interpreted_rows`.

**3. Import without a mapping.** `POST /imports` with no `mapping` uses the remembered one, finding the header in the same way. No remembered mapping: `422 mapping_required`. A mapped column missing: `409 layout_changed`, nothing imported, the remembered mapping untouched. A `mapping` sent with the request always wins and replaces the remembered one (this is how a changed layout is mapped again).

**4. Duplicates — compared by count.** Two rows are *equal* when they have the same movement date, the same amount in cents and the same description (the stored text, compared exactly), in the **same account**. For each set of equal rows among the readable rows of the file being imported:
- *m* = how many rows of the file are in the set;
- *n* = how many equal transactions the account already holds, from earlier imports, counted before this import adds anything;
- the first min(*m*, *n*) rows of the set, in file order, are **skipped**: not stored, counted in `skipped_count`; the remaining *m − n* rows (none when *n* ≥ *m*) are **added**.

So: on a first import *n* is 0 and rows equal to each other inside the file are all kept (two coffees stay two); the account holds one and the file has two → one skipped, one added; the account holds two and the file has three → one added; the account holds three and the file has two → none added; importing the same file a second time adds nothing. The judgement is a pure function — the rows of the file and, per set, the number *n* — and the lookup is one grouped count over the account's transactions within the date range of the file. The rows are compared as they are read: the description already without surrounding or repeated spaces. *n* counts what the account holds **now**: after an import is deleted (SP-014) its transactions no longer count. `added + skipped + rejected` equals the data rows read. A file whose readable rows are all skipped is a valid import with `added_count: 0`.

**The row balance is not used and not stored**, although the checking-account export has one ([[0012-duplicates-by-count-without-the-row-balance]]): counting already gives the right answer, the card export has no balance, and a balance depends on the order in which the bank lists the rows of a day, so using it could add a movement twice. The rows of a file are never assumed to be in date order.

**5. History** — `GET /api/imports` (paginated, newest first): for each import the time, file name, account id and name, `added_count`, `skipped_count`, `rejected_count` and `transaction_count` (those that exist now).

**6. Interface.**
- "Importar", after choosing account and file: when the preview says a remembered mapping applies, the *Colunas* step is replaced by "A usar o mapeamento guardado para esta conta" with the mapping in words (Linha de cabeçalho, Data, Descrição, Montante or Débito/Crédito) and "Como vai ser lido" for the first rows; buttons "Importar" and "Mapear de novo" (opens the *Colunas* step; the new mapping replaces the old one on import).
- When `layout_changed`: the message "O formato do ficheiro mudou em relação ao último que importou nesta conta. Indique de novo as colunas." and the *Colunas* step, with the new proposal already chosen when there is one; nothing has been imported.
- *Resultado*: "N movimentos adicionados, M ignorados por já existirem, K linhas rejeitadas."
- New screen "Histórico de importações" (navigation "Histórico"): table with Data e hora (`dd/mm/aaaa hh:mm`, local time), Ficheiro, Conta, Adicionados, Ignorados, Rejeitados; newest first; paginated. Empty state: "Ainda não importou nenhum ficheiro."

## Acceptance criteria

Copied from [[S-002-excel-import-and-remembered-mapping]]; AC-11 and AC-12 were added on 2026-12-27.

- **S-002/AC-4** — Given Marta has imported a file into the account "Conta à ordem CGD", When she later uploads another file with the same columns to the same account, Then no mapping is asked, she is shown which mapping is being used and the import proceeds.
- **S-002/AC-5** — Given a remembered mapping, When Marta uploads to that account a file whose columns no longer fit it (a mapped column is missing), Then nothing is imported, she is told the layout changed and she is asked to map again; the new mapping replaces the old one.
- **S-002/AC-6** — Given the file for 1–31 March was imported, When Marta imports a file for 15 March–15 April into the same account, Then the transactions of 15–31 March already present (same date, amount and description) are not added again, and she is told how many were added and how many were skipped as already present.
- **S-002/AC-7** — Given one file contains two rows with the same date, amount and description (two coffees on the same day), When it is imported for the first time, Then both are kept.
- **S-002/AC-10** — Given several imports were made, When Marta opens the import history, Then she sees for each one the date and time, the file name, the account, and the number of transactions added, skipped and rejected.
- **S-002/AC-11** — Given the account already holds, from earlier imports, one transaction of 20 March, `-1,20`, "CAFE CENTRAL", When Marta imports a file that contains two rows with that same date, amount and description, Then one is skipped as already present and one is added: of *m* equal rows in a file, as many are skipped as the account already holds (*n*) and the remaining *m − n* are added. Importing the same file a second time adds nothing. *(Added 2026-12-27.)*
- **S-002/AC-12** — Given several exports of the same account whose periods overlap, one of them with two different movements that have the same date, amount and description, When Marta imports all of them, in any order, Then the account holds each movement exactly once and both of those two movements are there. *(Added 2026-12-27.)*
- **SP-007/TC-1** — Given two accounts, Then each keeps its own mapping, and a transaction of one account is never a duplicate for the other.
- **SP-007/TC-2** — Given a remembered mapping whose header was on line 13, When a file with the same header on line 11 is uploaded, Then the mapping applies and `layout_changed` is false.
- **SP-007/TC-3** — Given a card account and a file without a balance column that has two rows identical in every column, When it is imported twice, Then the first import adds both and the second adds none.

## Contracts and data

- Adds `listImports`, `ImportPage`; `ImportPreview.remembered_mapping` and `layout_changed`; error codes `layout_changed`, `mapping_required` (import without mapping).
- Writes `column_mappings`; reads `transactions` of the same account for the duplicate check — a count per (movement date, amount, description) within the date range of the file. No schema change: the count is calculated, not stored.

## Tasks

- [[T-020-remembered-mapping-duplicate-check-and-import-history-api]] — dev-backend
- [[T-021-import-with-remembered-mapping-and-history-screen]] — dev-frontend

## Tests

- Unit: duplicate judgement by count — for *m* in the file and *n* held: (2, 0) → 2 added; (2, 1) → 1 skipped, 1 added; (3, 2) → 1 added; (2, 3) → 0 added; (1, 1) → 0 added; the skipped rows are the first of the set in file order; sets do not affect each other; layout check.
- Business: AC-4, AC-5, AC-6 (two synthetic files with overlapping periods; counts asserted), AC-7, AC-10, AC-11 (the story's example, then the same file a second time: 0 added, all skipped), AC-12 (three synthetic files with the structure of the real export, overlapping two by two, one with two equal movements inside the overlap and different balances; imported in all six orders, each time into a new account), TC-1 to TC-3.
- Optional, real files: `real_samples` (SP-003) also imports all the checking-account files of the folder into one account, in the order of the folder and in the reverse order, and asserts that the number of transactions equals the number of different (date, amount, description, balance) rows, counted by the test itself, and that importing any of them again adds nothing. Card files go to one card account and only the second import is asserted. Counts only, no content.
- UI: second import with no mapping asked; the layout-changed path; the history screen — three engines.
- Accessibility: axe on the changed steps and on the history screen.

## Depends on

- SP-005: the full column mapping (header row, debit/credit) that is remembered here, and all file formats.

**Real files (assumption A1) — checked on 2026-12-27.** Four exports of one checking account cover one year and overlap: 78 of their 476 rows repeat a row of another file, identical in every column. By count, the account ends with the 398 different movements in all 24 orders of import, and the two pairs of equal but different movements are both kept. The card export has two pairs of rows identical in every column. Header texts are the same in the four files. One case no rule can tell apart: a later file that covers a day already imported but lists only a second, new, equal purchase and not the first — it is skipped. Exports by period list whole days, so it was not seen. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: duplicates are compared **by count** — of *m* equal rows in a file, min(*m*, *n*) are skipped and *m − n* added, where *n* is what the account already holds. This replaces the working assumption for open point 5 (assumption A5 applied literally: any row equal to an earlier transaction skipped, however many there were), under which a real second purchase could be dropped without notice; the "Blocked by open requirement point 5" note is withdrawn. Behavior 4 rewritten; criterion S-002/AC-11 added (the spec now carries S-002/AC-4, 5, 6, 7, 10, 11); unit and business tests extended; the residual case stated under "Depends on real files". No contract or schema change. Why: the PO decided open point 5 against the literal reading ([[prd]] assumption A5 revised). Design: [[architecture]] revision 4 (glossary "Duplicate", Import invariant). Tasks updated: T-020, T-021. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: S-002/AC-12, TC-2 and TC-3 added; the remembered mapping finds the header by its names instead of its line number; a changed layout comes with a new proposal; it is stated that the row balance is neither used nor stored, with the reason. The rule by count is unchanged. Why: checked against real overlapping exports and a real card export. Design: [[0012-duplicates-by-count-without-the-row-balance]]. Tasks updated: T-020, T-021. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence, from 7 to 8, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.
