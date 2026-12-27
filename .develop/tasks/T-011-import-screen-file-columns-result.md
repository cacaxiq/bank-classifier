---
id: T-011
title: Import screen — file, columns, result
spec: SP-003
story: S-001
owner: dev-frontend
status: done
depends_on: [T-041, T-042]
date: 2026-12-26
---

# T-011 Import screen — file, columns, result

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

Screen "Importar" in three steps exactly as SP-003 Behavior 9: account and file; the preview table with the three column selects — already chosen when the preview proposes a mapping, and always changeable — the sentence with the number of ignored lines, and "Como vai ser lido"; the result with the rejected rows and their reasons. A file over the limit is refused without sending it. The file stays in memory and is sent again at each step. Messages by error code from the catalogue. Texts from the file rendered as text only, inside `<bdi>`. Copy, plurals and focus: [[flows]], "Import". The file field is new in `web/src/components`, as described there.

## Contracts and boundaries

- Works from the generated types of T-041 with an API replaced by the test; the real one is met in T-043.
- Consumes: `POST /api/imports/preview`, `POST /api/imports`, `GET /api/accounts`.
- Sets `ready` on the navigation entry "Importar" and adds the main action "Importar ficheiro" to the home screen "Contas".

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-9, AC-12, AC-13, AC-14 (as seen by the person); SP-003/TC-6 (interface).

## Required tests

- Unit: step state; mapping proposed and not proposed; an answer to an earlier choice dropped; one request on a double press; message for each code; file over the limit not sent; singular and plural.
- Accessibility: the three steps in the gallery, with axe in both themes; table captions; errors announced and linked.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `web/src/screens/ImportScreen.tsx` and `screens/import/`: the three steps of Behavior 9. `screens/accounts.tsx`: reading the accounts, now shared with the home screen. Route `/importar`, navigation entry ready, "Importar ficheiro" on the home screen.
- `FileField` (new); `Table` with marked columns, a row with a note and *refreshing*; `Panel` with a heading that takes the focus; plural, text with values and file size in `src/format`. All in the gallery (`?view=import-file`, `import-columns`, `import-unknown`, `import-result`) and in [[design-system]].
- The columns in use are marked in the raw table with what they are for, and "Importar" stays in reach at the bottom of the window.

### Tests

- `pnpm --dir web lint`, `typecheck`: clean. `pnpm --dir web test`: **276 passed**; coverage 100% of lines, 96.23% of branches.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: **25 passed**, and again with each test three times (75). It ran in a copy of the working folder with a release build of its own, so as not to replace the files the back-end dev was using. `gallery:test`: **8 passed**.
- `src/screens/ImportScreen.test.tsx`: 24 tests. Shown to fail with a fault put in: late answer not dropped (both steps), size not checked.

### Not verified
- Firefox and WebKit, a real screen reader, a real phone.

### Skipped or deviated
- Texts that no spec gives: hint and error of the account ("A conta a que este extrato pertence.", "Escolha uma conta."), "Escolha a conta", "Escolha a coluna", "Nenhum ficheiro escolhido", "Escolher ficheiro", "Trocar ficheiro", "Sem coluna", "Mostrar todas as linhas", "O ficheiro foi alterado ou já não está no mesmo sítio. Escolha-o de novo.", and the reason in the reading as "Data ilegível: a linha 21 não vai ser importada."
- What is wrong with the file is an error of the file field, linked to it; [[flows]] speaks of a *danger* message, kept for the other failures.
- Over 100 rows left out, the first 100 are shown and a button shows all.
- A failed reading has "Tentar de novo". The empty cells of a row left out are not shown.
- A long cell of the raw table is cut at two lines on the screen; "Como vai ser lido" has the whole description.
- The first run now has the navigation with "Importar", because the entry is ready; it leads back to the first run while there is no account. The keyboard order in [[flows]] ("First run") needs that link added: not my file.

### Only the user can do
- None.
