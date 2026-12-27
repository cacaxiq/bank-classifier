---
id: SP-007
title: Remembered mapping and import history
type: feature
status: pending          # pending | in progress | accepted
order: 7
wave: 6
depends_on: [SP-004]
story: S-002
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 6
external:
date: 2026-12-26
---

# SP-007 Remembered mapping and import history

## Goal

The monthly import takes a minute: the account remembers how its files are read, a file whose layout changed is noticed, and Marta can see the history of what she imported.

## Scope

Included: storing the column mapping per account; importing without a mapping; `layout_changed`; `GET /imports`; the shortened import flow and the screen "Histórico de importações"; a warning when the date column is another one; an import that fails after she left the screen.

Not included: debit and credit columns, a header row chosen by hand and spreadsheets, which do not exist yet — SP-005 remembers them when it adds them; the sign of card files (SP-011); editing a remembered mapping without uploading a file; ready-made mappings per bank; deleting an import (SP-014). Skipping duplicates is built by SP-004.

Open requirement point 5 is **resolved** (PO, 2026-12-27 — see "Revisions" and [[plan]]): equal rows are compared **by count**. SP-004 builds it.

## Behavior

Read [[architecture]] sections 1.3 (Account, Import), 3.2 (`ImportPreview`, `ImportResult`, `ImportPage`) and [[prd]] assumption A5.

**1. Remembering.** Every successful `POST /imports` that carried a `mapping` stores it as the account's column mapping, replacing the previous one as a whole (every field of `ColumnMapping`; today `amount_mode` is always `signed` and `positive_is_spending` always false), in the import's unit of work. `Account.has_mapping` becomes true. An import that fails stores no mapping.

**2. Preview with a remembered mapping.** When the account has a mapping and the request sends none, the preview uses the remembered one, before any proposal. It looks for the header by its **names**, not by its place, because the number of lines above it can change from one export to the next: the first of the candidate lines (SP-003 Behavior 4) that contains every mapped column name, and
- if there is one (exact text after trimming): returns `remembered_mapping` with `header_row` set to that line, `layout_changed: false` and `interpreted_rows`;
- if there is none: returns `layout_changed: true`, `remembered_mapping`, and what a first preview returns — `columns`, `sample_rows` and, when the names are recognised, a new `proposed_mapping` with its `interpreted_rows`.

**3. Import without a mapping.** `POST /imports` with no `mapping` uses the remembered one, finding the header in the same way. No remembered mapping: `422 mapping_required`. A mapped column missing: `409 layout_changed`, nothing imported, the remembered mapping untouched. A `mapping` sent with the request always wins and replaces the remembered one (this is how a changed layout is mapped again).

**4. Duplicates** are skipped by count since SP-004 (Behavior 8), and a file that is mostly money in is confirmed (its Behavior 9). Both apply unchanged to an import with a remembered mapping.

**5. History** — `GET /api/imports` (paginated, newest first): for each import the time, file name, account id and name, `added_count`, `skipped_count`, `rejected_count` and `transaction_count` (those that exist now).

**5a. Another date column.** Duplicates are recognised by the movement date, so the same file read by its other date column enters again in part ([[0012-duplicates-by-count-without-the-row-balance]]). In the *Colunas* step, when the account has a remembered mapping, the file has its date column and she chose another one, a message of kind *warning* appears under "Coluna da data": "Na última importação desta conta, a data veio da coluna «X». Com outra coluna, movimentos que já importou podem entrar outra vez." It is announced, goes away when she chooses X again, and does not stop the import: the interface has what it needs in `remembered_mapping`, and the API does not change.

**5b. A failure after leaving.** When an import fails after she left the screen, a message of kind *danger* appears above the content of the screen then shown and stays until she closes it: "Não foi possível importar o ficheiro «nome». Tente de novo: os movimentos que já existirem não são repetidos." When the program has stopped, the screen for that (SP-003 Behavior 10) is shown instead. While she is on the import screen nothing changes: the message is beside the step.

**6. Interface.**
- "Importar", after choosing account and file: when the preview says a remembered mapping applies, the *Colunas* step is replaced by "A usar o mapeamento guardado para esta conta" with the mapping in words (Linha de cabeçalho, Data, Descrição, Montante) and "Como vai ser lido" for the first rows, with the confirmation of SP-004 Behavior 9 when `mostly_money_in` is true; buttons "Importar" and "Mapear de novo" (opens the *Colunas* step; the new mapping replaces the old one on import).
- When `layout_changed`: the message "O formato do ficheiro mudou em relação ao último que importou nesta conta. Indique de novo as colunas." and the *Colunas* step, with the new proposal already chosen when there is one; nothing has been imported.
- *Resultado*: as SP-004 left it.
- New screen "Histórico de importações" (navigation "Histórico"): table with Data e hora (`dd/mm/aaaa hh:mm`, local time), Ficheiro, Conta, Adicionados, Ignorados, Rejeitados; newest first; paginated. Empty state: "Ainda não importou nenhum ficheiro."

## Acceptance criteria

Copied from [[S-002-excel-import-and-remembered-mapping]]. Its AC-6, AC-7, AC-11 and AC-12 are in SP-004.

- **S-002/AC-4** — Given Marta has imported a file into the account "Conta à ordem CGD", When she later uploads another file with the same columns to the same account, Then no mapping is asked, she is shown which mapping is being used and the import proceeds.
- **S-002/AC-5** — Given a remembered mapping, When Marta uploads to that account a file whose columns no longer fit it (a mapped column is missing), Then nothing is imported, she is told the layout changed and she is asked to map again; the new mapping replaces the old one.
- **S-002/AC-10** — Given several imports were made, When Marta opens the import history, Then she sees for each one the date and time, the file name, the account, and the number of transactions added, skipped and rejected.
- **SP-007/TC-1** — Given two accounts, Then each keeps its own mapping.
- **SP-007/TC-2** — Given a remembered mapping whose header was on line 13, When a file with the same header on line 11 is uploaded, Then the mapping applies and `layout_changed` is false.
- **SP-007/TC-3** — Given a file with "Data lançamento" and "Data valor" imported by the first, When she maps the same file again and chooses the second, Then the warning of Behavior 5a names "Data lançamento" and "Importar" stays available; When she chooses the first again, or the remembered column is not in the file, Then there is no warning.
- **SP-007/TC-4** — Given an import running, When she goes to "Movimentos" and the answer is a failure, Then the message of Behavior 5b is there, names the file, and stays until closed.

## Contracts and data

- Adds `listImports`, `ImportPage`; `ImportPreview.remembered_mapping` and `layout_changed`; error codes `layout_changed`, `mapping_required` (import without mapping).
- Writes `column_mappings`. No schema change.

## Tasks

1. [[T-055-contract-of-remembered-mapping-and-import-history]] — dev-backend
2. At the same time: [[T-020-remembered-mapping-duplicate-check-and-import-history-api]] — dev-backend · [[T-056-import-history-screen]] — dev-frontend
3. [[T-021-import-with-remembered-mapping-and-history-screen]] — dev-frontend, once T-020 answers

## Tests

- Unit: layout check.
- Business: AC-4, AC-5, AC-10 (with added, skipped and rejected rows), TC-1, TC-2; a remembered mapping with a file that is mostly money in is refused without the confirmation.
- UI: second import with no mapping asked; the layout-changed path; the history screen; TC-3 and TC-4 — three engines.
- Accessibility: axe on the changed steps and on the history screen.

## Depends on

- SP-004: the import that skips duplicates, whose counts the history shows, and the confirmation of Behavior 9.

It does not need SP-005: the store already has every field of a mapping, and the header is found by its names.

**Real files (assumption A1) — checked on 2026-12-27.** Header texts are the same in the four exports of the checking account. The numbers on duplicates are in SP-004. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: duplicates are compared **by count** — of *m* equal rows in a file, min(*m*, *n*) are skipped and *m − n* added, where *n* is what the account already holds. This replaces the working assumption for open point 5 (assumption A5 applied literally: any row equal to an earlier transaction skipped, however many there were), under which a real second purchase could be dropped without notice; the "Blocked by open requirement point 5" note is withdrawn. Behavior 4 rewritten; criterion S-002/AC-11 added (the spec now carries S-002/AC-4, 5, 6, 7, 10, 11); unit and business tests extended; the residual case stated under "Depends on real files". No contract or schema change. Why: the PO decided open point 5 against the literal reading ([[prd]] assumption A5 revised). Design: [[architecture]] revision 4 (glossary "Duplicate", Import invariant). Tasks updated: T-020, T-021. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: S-002/AC-12, TC-2 and TC-3 added; the remembered mapping finds the header by its names instead of its line number; a changed layout comes with a new proposal; it is stated that the row balance is neither used nor stored, with the reason. The rule by count is unchanged. Why: checked against real overlapping exports and a real card export. Design: [[0012-duplicates-by-count-without-the-row-balance]]. Tasks updated: T-020, T-021. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence, from 7 to 8, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: skipping duplicates moved to SP-004, unchanged, with S-002/AC-6, AC-7, AC-11, AC-12, TC-3 and half of TC-1, because real, overlapping exports are loaded as soon as SP-004 is accepted. This spec now carries S-002/AC-4, AC-5 and AC-10, and depends on SP-004 too. Why: QA finding 2 of cycle 03. Tasks updated: T-020, T-021. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: comes before SP-005 (order 7, wave 6) and no longer depends on it; remembering debit and credit columns and a chosen header row is proved by SP-005. Added: the warning for another date column (Behavior 5a, TC-3; review suggestion 1 of cycle 04) and an import that fails after she left the screen (Behavior 5b, TC-4; QA finding 5 of cycle 04). No story criterion changed. Why: the card (SP-011) needs the remembered mapping and the owner's bank exports CSV, so Excel must not stand in the way. Tasks: T-055 and T-056 new; T-020, T-021 updated. Change record: to be opened by the orchestrator. The spec had not started.
