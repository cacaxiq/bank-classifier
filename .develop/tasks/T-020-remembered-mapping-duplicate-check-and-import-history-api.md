---
id: T-020
title: Remembered mapping
spec: SP-007
story: S-002
owner: dev-backend
status: done
depends_on: [T-055]
date: 2026-12-26
---

# T-020 Remembered mapping

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Store the mapping with a successful import; preview and import without a mapping use the remembered one; the header found by its names; `layout_changed` with a new proposal (SP-007 Behavior 1 to 3).
- Skipping duplicates and the money-in confirmation exist since SP-004 (T-048): both must hold with a remembered mapping (Behavior 4).
- The contract is in T-055; the history is T-059, of SP-016.

## Contracts and boundaries

- Fills `remembered_mapping` and `layout_changed`; answers `409 layout_changed` and `422 mapping_required`.
- Writes `column_mappings`. In `importing/store.rs`, not what deletes an import: T-070 does, at the same time.
- Before T-028, which works in the same files.

## Acceptance criteria covered

S-002/AC-4, AC-5 (API side); SP-007/TC-1, TC-2.

## Required tests

- Unit: layout check.
- Business: one per criterion with synthetic files; TC-1 with two accounts; TC-2; the money-in confirmation with a remembered mapping.

## Delivery notes
**Done (2026-12-27).**

- An import that carried a mapping stores it in the unit of work of the import, replacing the earlier one; one that fails stores none. An import that used the remembered mapping stores nothing: the header line in the store stays the one last sent.
- The header is the first candidate line with every mapped column (`fit_mapping`, `core/importing/table.rs`). `remembered_mapping` comes with the line of this file, also when another mapping is sent (Behavior 5a).
- Import without a mapping: `422 mapping_required`, `409 layout_changed`. A file that has no table at all keeps its own refusal (`file_not_readable`...), in the preview and in the import.
- A header line that is chosen, or remembered, no longer needs the next line to have as many fields: only one found by its shape does.
- Duplicates by count and the money-in confirmation hold with a remembered mapping.

### Files
- `core/src/importing/`: `mapping.rs`, `table.rs`, `statement_file.rs`, `import.rs`, `use_cases.rs`, `mod.rs`. `app/src/importing/`: `store.rs`, `imports_http.rs`. No migration.

### Tests
- `sp007_remembered.rs` (9): AC-4, AC-5 (2), TC-1, TC-2, the choice of the person over the known names, the confirmation, an import that fails, a file without a table. All 9 failed before the code. Unit: the layout check and the chosen header (`table.rs`). The log test has a changed layout.
- Seen to fail in a copy with the code changed: one mapped column enough; the mapping stored when none was sent.
- **Changed tests.** From the second file of an account on, nothing is proposed, so the helpers that imported "as proposed" take the mapping the preview shows (`mapping_shown`): `sp003_import.rs`, `process.rs`, `sp003_private.rs`, `sp016_imports.rs`, `sp016_private.rs`, `sp003_real_samples.rs`. `s001_ac3` said that nothing is remembered yet; now it says the contrary.
- Commands and results: in T-028.

### For the architect
- Security C10 (a line of account data with three fields shown as the header) is planned for SP-005. If a person chose such a line and rows below it could be read, its texts would now be stored as names of columns. The files seen do not have that form.

### Not verified
- Windows and macOS.

### Skipped or deviated
- None.

### Only the user can do
- None.

### Changed after review and security (cycle 07)

- **Blocking finding 2 and C16, one rule.** A mapping is remembered, and fits a file, only when each mapped column has a text of its own in the header (compared without case and accents) and none of the three names has a digit. A digit alone covers dates, amounts, account numbers and the names the product makes up ("Coluna 3", "Valor (2)"). The price: a bank with a real name such as "Descrição 1" is mapped every time.
- When it is not remembered, the import goes on, the reason is in `mapping_not_remembered`, and the mapping remembered before is forgotten: it is not what she chose now.
- One already in the store against the rule is ignored: `has_mapping` false, no `layout_changed`.
- **Forgotten with its last import.** No migration: `updated_at` is the instant of the import that brought the mapping and stays while the same choice is sent again, so every import from then on used it. When a deletion leaves none, the mapping goes. Instants are whole seconds: an import of the same second with another mapping would keep it.
- Tests: `sp007_rule.rs` (8), the unit tests of `table.rs` and `mapping.rs`. All 8 failed before the code. The three files of the review are in them, and the store is searched for the names. Changed: `s008_ac1` of SP-016 (the mapping goes with the only import of an account).
- C10 stays open for SP-005: the line of account data can still be **shown** as the header. It is no longer stored as a mapping.
- **For the architect:** SP-007 Behavior 1 and 2, architecture 1.3. Results of the suite: T-028.
- Not verified: Windows and macOS. Skipped or deviated: none. Only the user can do: none.
