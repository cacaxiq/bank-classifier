---
id: T-056
title: Import history screen with deletion
spec: SP-016
story: S-008
owner: dev-frontend
status: done
depends_on: [T-059]
date: 2026-12-27
---

# T-056 Import history screen with deletion

Spec: [[SP-016-import-history-and-delete-an-import]] · Story: [[S-008-delete-my-data]]

## What to do

The screen "Histórico de importações" at `/historico`, with its empty state, its pages, "Eliminar" and its confirmation (SP-016 Behavior 4), and the new sentence of the import screen (Behavior 6; `journey.spec.ts` expects the old one).

## Contracts and boundaries

- Consumes: `listImports`, `deleteImport`. One line in `App.tsx` and one in `navigation.ts`; its own functions in `api/client.ts`. Does not touch "Movimentos".
- In `messages/pt-PT.ts`: a new block `history`, and one sentence of the block `import`.

## Acceptance criteria covered

S-002/AC-10, S-008/AC-1, AC-3 (as seen), proved on the real program by T-063.

## Required tests

- Unit: table, pages, empty state, failure; local date and time; content of the dialog for none, one and several movements; cancel sends nothing; deleting the last row of the last page; an import that is gone; the focus.
- Accessibility: axe in the gallery on the screen and the dialog; pages and deletion by keyboard; the result announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done
- `HistoryScreen`, `screens/history/ImportsPanel`, `formatDateTime`, `screens/pages.ts` (the last page when the one asked for is gone, shared with "Movimentos"), block `history` of the catalogue, the sentence of the import screen.
- The confirmation shows `transaction_count`.

### Tests run

| Command | Result |
|---|---|
| `pnpm --dir web lint`, `typecheck` (with `api:check`) | clean |
| `pnpm --dir web test --coverage` | 381 passed, 99% of lines |
| `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 55 passed, Chromium only, on the release program built from a copy of the tree in a folder of its own |
| `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 15 passed, Chromium only; axe in both themes at 1280 and 320 px |
| `sh scripts/secret-scan` | passed |

Screenshots, with invented data: `.develop/cycles/06/evidence/`.

### Not verified
- Firefox and WebKit: not installed here. macOS, Windows, a real phone, a real screen reader.

### Skipped or deviated
- A word under "Adicionados", "Ignorados" and "Rejeitados" ("Novos", "Já existiam", "Ilegíveis") and a sentence under the title: not in the spec.
- After deleting an import without movements: "Importação eliminada. Não tinha movimentos." in place of "0 movimentos removidos."
- For the PO: with no movement to remove, the dialog still says that the categories chosen by hand are lost, as the spec asks; it would read better without it.

### Only the user can do
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

### After the review of cycle 06
- With no movements to remove, the question says only "Não há movimentos para remover.", by decision of the coordinator; this replaces the open point above.
- A test with 9 added and 7 existing now tells `transaction_count` from `added_count`. It passed at once: the number shown was already the right one.

Now: 396 unit tests, 60 end to end and 36 of the gallery pass, Chromium only; lint, typecheck and secret scan clean.
