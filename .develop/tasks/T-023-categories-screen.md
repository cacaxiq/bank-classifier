---
id: T-023
title: Categories screen
spec: SP-008
story: S-004
owner: dev-frontend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-26
---

# T-023 Categories screen

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

Screen "Categorias" as SP-008 Behavior 4: tables per kind, the fixed-commitment checkbox on spending rows only, create, rename, change of kind with its confirmation (number of transactions that count differently, and the lost mark when there is one), delete with the counts, the receiving category and the list of rules to be deleted, the protected row with its explanation. The kind of "Por categorizar" reads as the spec gives it (open point 4 resolved).

## Contracts and boundaries

- Consumes: the category operations and `listRules` by category; refreshes every category select in the product.
- Adds the navigation entry "Categorias" (`navigation.ts` and `App.tsx`: its own lines).
- The three functions of `api/client.ts` are there since T-081.
- Works in the new `screens/categories`, `messages.categories`, its own lines of `components.css` and of the gallery. `CategorySelect` and the rest of "Movimentos" are not changed.
- Starts on the contract (T-081); the end-to-end tests need T-022. The same dev-frontend goes on to T-079.

## Acceptance criteria covered

S-004/AC-1, AC-2, AC-3, AC-4, AC-5, AC-6, AC-11 (as seen).

## Required tests

- UI: a new and a renamed category in "Movimentos" and in "Regras"; create, rename, mark, change of kind (confirm and cancel), delete with move (counts; confirm and cancel), protected category — three engines.
- Accessibility: axe on the screen and both dialogs; keyboard only; errors linked to fields.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — done.** "Categorias" at `/categorias`, as SP-008 Behavior 4.

- `screens/CategoriesScreen.tsx`, `screens/categories/` (`CategoriesPanel`, `RenameForm`, `CategoryDialog`, `KindDialog`, `CategoryDeletion`, `useCurrent`, `name`); its lines in `App.tsx`, `navigation.ts`, `messages.categories`, `components.css`, the gallery (`category-samples.tsx`) and [[design-system]].
- `api/client.ts`: the three functions were not there (T-081 left them to the front end). Added, with `listRules(categoryId?)` and the query of `remove`. `schema.gen.ts` generated again.
- The kind is chosen in the same dialog that asks: once chosen, its title and text are those of the spec; "Mudar tipo" waits for the choice and for the number.
- With no movement to move, the select "Mover os movimentos para" is not shown; "Por categorizar" is sent.
- Said besides the spec, before a deletion: what changes in the totals when the receiving category is of another kind; that the rules are lost for the next movements and how to keep one; that the warning about missing card purchases ends (asked for by the orchestrator). That last one is shown for an internal transfer that a **starting** rule points at: the contract does not say which category has the card payments. It is not shown if she had already deleted those rules.
- The number of movements is a link to them.

**Tests**: `CategoriesScreen.test.tsx`, `e2e/categories.spec.ts` (six, on the real program: AC-1 to AC-6, AC-11, keyboard only, axe in light, dark, 1280 and 320 px); the line "Categorias" in the keyboard order of `first-account.spec.ts` and of the gallery. The tests were written after the first version of the code, not before.

**Run on a copy of the shared tree, with the others' work in it, and a release program built there with T-022 and T-078:** `vitest run --coverage` 658 passed, 98.56 % of lines; `playwright test` 102 passed in 2.0 min; gallery 42 passed in 3.2 min; Chromium only. Typecheck, lint and `sh scripts/secret-scan` passed.

**Seen, not of this task:** `e2e/reports.spec.ts`, "both screens with the keyboard only", failed 4 times in 5 on a busy machine and passed in the last full run. It presses Tab from the main region right after going to "Relatório"; the likely cause is that "Mês anterior" is not there yet. Not changed, and the cause not confirmed.

Screenshots: `.develop/cycles/09/evidence/categories-1280-light.png`, `categories-320-dark.png`, `category-deletion-1280-light.png`.

**Not verified:** Firefox and WebKit, Windows and macOS (GitHub runs them); a real screen reader. · **Skipped or deviated:** tests not written first; the select hidden when there is nothing to move. "Movimentos" has no way to create a category in the select: she goes to "Categorias", and the message leads back to "Movimentos", not to the same movement (T-023 leaves that screen as it is). · **Only the user can do:** none.
