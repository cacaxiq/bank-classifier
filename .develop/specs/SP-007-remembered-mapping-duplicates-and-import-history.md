---
id: SP-007
title: Remembered mapping, duplicates skipped and import history
type: feature
status: pending          # pending | in progress | accepted
order: 7
wave: 6
depends_on: [SP-005]
story: S-002
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 1
external:
date: 2026-12-26
---

# SP-007 Remembered mapping, duplicates skipped and import history

## Goal

The monthly import takes a minute: the account remembers how its files are read, a file whose layout changed is noticed, transactions already present are not added twice, and Marta can see the history of what she imported.

## Scope

Included: storing the column mapping per account; importing without a mapping; `layout_changed`; duplicate recognition against earlier imports; `GET /imports`; the shortened import flow and the screen "Histórico de importações".

Not included: editing a remembered mapping without uploading a file; ready-made mappings per bank; deleting an import (SP-014).

**Blocked by open requirement point 5** (see [[plan]]): assumption A5 applied literally. The working assumption below is the design's; the spec does not start until the PO answers.

## Behavior

Read [[architecture]] sections 1.3 (Account, Import), 3.2 (`ImportPreview`, `ImportResult`, `ImportPage`) and [[prd]] assumption A5.

**1. Remembering.** Every successful `POST /imports` that carried a `mapping` stores it as the account's column mapping, replacing the previous one as a whole (header row, columns, amount mode, `positive_is_spending`), in the import's unit of work. `Account.has_mapping` becomes true. An import that fails stores no mapping.

**2. Preview with a remembered mapping.** When the account has a mapping and the request sends none, the preview uses the remembered one: it reads the header at the remembered `header_row` and
- if every mapped column name is present there (exact text after trimming): returns `remembered_mapping`, `layout_changed: false` and `interpreted_rows`;
- if a mapped column is missing: returns `layout_changed: true`, `remembered_mapping`, and `columns`/`sample_rows` for the default header row, without `interpreted_rows`.

**3. Import without a mapping.** `POST /imports` with no `mapping` uses the remembered one. No remembered mapping: `422 mapping_required`. A mapped column missing: `409 layout_changed`, nothing imported, the remembered mapping untouched. A `mapping` sent with the request always wins and replaces the remembered one (this is how a changed layout is mapped again).

**4. Duplicates.** While importing, a row is a duplicate when a transaction **of an earlier import of the same account** exists with the same movement date, the same amount in cents and the same description (the stored text, compared exactly). Duplicates are not stored and are counted in `skipped_count`. Rows equal to each other inside the file being imported are all kept, on the first import and on any other. **Working assumption for open point 5 (A5 applied literally):** a row equal to an earlier transaction is skipped however many equal rows the earlier import had and however many the new file has — if March had two identical coffees and the next file shows the same day with three, none of the three is added. `added + skipped + rejected` equals the data rows read. A file whose readable rows are all duplicates is a valid import with `added_count: 0`.

**5. History** — `GET /api/imports` (paginated, newest first): for each import the time, file name, account id and name, `added_count`, `skipped_count`, `rejected_count` and `transaction_count` (those that exist now).

**6. Interface.**
- "Importar", after choosing account and file: when the preview says a remembered mapping applies, the *Colunas* step is replaced by "A usar o mapeamento guardado para esta conta" with the mapping in words (Linha de cabeçalho, Data, Descrição, Montante or Débito/Crédito) and "Como vai ser lido" for the first rows; buttons "Importar" and "Mapear de novo" (opens the *Colunas* step; the new mapping replaces the old one on import).
- When `layout_changed`: the message "O formato do ficheiro mudou em relação ao último que importou nesta conta. Indique de novo as colunas." and the *Colunas* step; nothing has been imported.
- *Resultado*: "N movimentos adicionados, M ignorados por já existirem, K linhas rejeitadas."
- New screen "Histórico de importações" (navigation "Histórico"): table with Data e hora (`dd/mm/aaaa hh:mm`, local time), Ficheiro, Conta, Adicionados, Ignorados, Rejeitados; newest first; paginated. Empty state: "Ainda não importou nenhum ficheiro."

## Acceptance criteria

- **S-002/AC-4** — Given Marta has imported a file into the account "Conta à ordem CGD", When she later uploads another file with the same columns to the same account, Then no mapping is asked, she is shown which mapping is being used and the import proceeds.
- **S-002/AC-5** — Given a remembered mapping, When Marta uploads to that account a file whose columns no longer fit it (a mapped column is missing), Then nothing is imported, she is told the layout changed and she is asked to map again; the new mapping replaces the old one.
- **S-002/AC-6** — Given the file for 1–31 March was imported, When Marta imports a file for 15 March–15 April into the same account, Then the transactions of 15–31 March already present (same date, amount and description) are not added again, and she is told how many were added and how many were skipped as already present.
- **S-002/AC-7** — Given one file contains two rows with the same date, amount and description (two coffees on the same day), When it is imported for the first time, Then both are kept.
- **S-002/AC-10** — Given several imports were made, When Marta opens the import history, Then she sees for each one the date and time, the file name, the account, and the number of transactions added, skipped and rejected.
- **SP-007/TC-1** — Given two accounts, Then each keeps its own mapping, and a transaction of one account is never a duplicate for the other.

## Contracts and data

- Adds `listImports`, `ImportPage`; `ImportPreview.remembered_mapping` and `layout_changed`; error codes `layout_changed`, `mapping_required` (import without mapping).
- Writes `column_mappings`; reads `transactions` of earlier imports for the duplicate check.

## Tasks

- [[T-020-remembered-mapping-duplicate-check-and-import-history-api]] — dev-backend
- [[T-021-import-with-remembered-mapping-and-history-screen]] — dev-frontend

## Tests

- Unit: duplicate judgement (earlier import only; equal rows inside the file kept); layout check.
- Business: AC-4, AC-5, AC-6 (two synthetic files with overlapping periods; counts asserted), AC-7, AC-10, TC-1.
- UI: second import with no mapping asked; the layout-changed path; the history screen — three engines.
- Accessibility: axe on the changed steps and on the history screen.

## Depends on

- SP-005: the full column mapping (header row, debit/credit) that is remembered here, and all file formats.

**Depends on real files (assumption A1).** Whether a bank's header texts are stable from month to month, and whether its exports of overlapping periods repeat rows identically (same description text, same date), is unknown until real files arrive. Fixtures are synthetic and labelled so; the duplicate rule is revisited with the real files.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
