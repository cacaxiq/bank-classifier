---
id: T-021
title: Import with remembered mapping
spec: SP-007
story: S-002
owner: dev-frontend
status: done
depends_on: [T-020]
date: 2026-12-26
---

# T-021 Import with remembered mapping

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

As SP-007 Behavior 6: the shortened import flow when a remembered mapping applies ("Mapear de novo" available), the layout-changed path with the new proposal already chosen, the money-in confirmation in the shortened flow; the warning for another date column (Behavior 5a); the failure told on another screen (5b), beside the signal that an import ended, in `api/client.ts` and `Shell`. The history screen is T-056, of SP-016.

## Contracts and boundaries

- Consumes: the preview's `remembered_mapping` and `layout_changed`.
- Works in `ImportScreen`, `screens/import`, `api/client.ts`, `Shell` and `import` of the catalogue. Before T-057, which works in the same step.

## Acceptance criteria covered

S-002/AC-4, AC-5 (as seen); SP-007/TC-3, TC-4.

## Required tests

- UI: second import with no mapping asked; layout changed; TC-3; TC-4, holding the answer until she is in another screen — three engines.
- Accessibility: axe on the changed steps; the warning and the failure are announced.

## Delivery notes
- "A usar o mapeamento guardado para esta conta" (`RememberedStep`) with the mapping in words, "Mapear de novo", the layout that changed, the warning of another date column, the money-in confirmation in the short flow. `useImport`, `ReadingTable` and `MoneyInWarning` are shared by both steps.
- An import that fails after she left: `tellImportFailed` / `onImportFailed` in `api/client.ts`, shown by `Shell` on any screen until closed.
- Files: `screens/import/`, `ImportScreen.tsx`, `api/client.ts`, `Shell.tsx`, `messages/pt-PT.ts`, styles, gallery, `e2e/mapping.spec.ts`; types generated again.

### Tests
Real program (release build of the tree with T-020, T-028, T-065 and T-066 in review, own `CARGO_TARGET_DIR`), Chromium only.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 70 passed, 71 s for the whole suite (61 tests before the new files).
- `pnpm --dir web test --coverage`: 434 passed, 99% of lines. `gallery:test`: 36 passed, every new view in both themes, 1280 and 320 px.
- `pnpm --dir web typecheck`, `lint`, `api:check` and `sh scripts/secret-scan`: pass.
- UI: `mapping.spec.ts`: AC-4, AC-5, TC-3, TC-4 with the answer held until she is in another screen.

### Not verified
- Firefox and WebKit (not installed here), Windows, macOS, a real screen reader. T-068 runs the three engines.

### Skipped or deviated
- **The short flow sends the mapping it shows** instead of leaving it out. Another window can replace the remembered one between the preview and "Importar", and the file would then be read differently from what she saw, sign included. Importing without a mapping stays proved by the tests of T-020.

### Only the user can do
- None.

### After review, security and QA (cycle 07)
- **QA 1.** The warning of a file that is in another account, with its own confirmation, in both steps; a refusal of the application shows it too.
- **Review 2.** Why the columns are not remembered, before and after importing.
- **QA 4.** In the short flow the money-in warning sends her to "Mapear de novo" and names no hidden box.
- Each new test was seen to fail: on the code before the fix, or with its rule taken out.
- Results: end to end 75 passed in 47 s (Chromium only, real program with the back end in review); unit 453 passed; gallery 36 passed; typecheck, lint, `api:check` and secret scan pass. Not verified: as above.
