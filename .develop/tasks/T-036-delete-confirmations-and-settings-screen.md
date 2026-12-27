---
id: T-036
title: Delete confirmations and settings screen
spec: SP-014
story: S-008
owner: dev-frontend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-035, T-083]
date: 2026-12-26
---

# T-036 Delete confirmations and settings screen

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

As SP-014 Behavior 5: "Eliminar conta" with its confirmation in "Contas"; the screen "Definições" with the storage location, the advice and warning, and "Eliminar todos os dados" guarded by typing `ELIMINAR`; the first-run screen afterwards. Everything is fetched again after a deletion.

## Contracts and boundaries

- Consumes: the operations of T-035; starts when its contract is ready.
- Works in `screens/accounts`, a new `screens/settings`, and its own lines of `messages.accounts`, a new `messages.settings`, `navigation.ts` and `App.tsx`.
- Adds the navigation entry "Definições".

## Acceptance criteria covered

S-008/AC-4, AC-5, AC-7, AC-8 (as seen).

## Required tests

- UI: dialog content and cancel; disabled button until the word is typed; first-run afterwards — three engines.
- Accessibility: axe on "Definições" and each dialog; focus returned; button state announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-frontend.** SP-014 Behavior 5.

- **"Contas"**: "Eliminar conta" in each row and `accounts/AccountDeletion.tsx`. The number is read when the question opens; until then only "Cancelar" can be pressed. Afterwards the row goes, the accounts are read again, and the focus is on the main region with the message on top. An account already deleted in another window is said to be gone. The last account leads to the first run, with the message there.
- **"Definições"**: `SettingsScreen.tsx`, `settings/LocationPanel.tsx`, `settings/DeletionPanel.tsx`; entry in `navigation.ts` and `App.tsx`. The word has to be exact, the button is really disabled until then, and it is announced when it can be used. It is not a form: Enter in the field deletes nothing.
- **Afterwards**: the first run, with "Todos os dados foram eliminados." (`screens/deleted.ts`: it goes with the visit, not in the address). If she went to another screen while it was deleting she is taken there too, and the start reads everything again.
- `api/client.ts`: the three functions, which were not there, and `result` accepts a `204`. `schema.gen.ts` generated again.

**Texts that the spec does not give** (the others are its own): in the question, "As regras ficam. As categorias que escolheu à mão nesses movimentos perdem-se." and "Não é possível desfazer a eliminação."; for an account without movements, "Não tem movimentos. As importações e o mapeamento guardado, se existirem, também são removidos." and "Conta eliminada. Não tinha movimentos."; "Esta conta já não existe."; in "Definições", "Pasta dos dados", "O que é removido", "O que fica", "Os ficheiros do seu banco e as cópias que tenha guardado", "Não é possível desfazer a eliminação. Se quiser guardar uma cópia, faça-a primeiro: feche a aplicação e copie a pasta indicada em cima.", "Em maiúsculas, sem espaços."; the failures "Não foi possível eliminar a conta. Tente de novo." and "Não foi possível eliminar todos os dados. Tente de novo."

**Tests:** `AccountsScreen.test.tsx` (5 new), `SettingsScreen.test.tsx` (6), `client.test.ts` (1); `e2e/deletion.spec.ts` (2: AC-8; AC-4, AC-5 and AC-7), with axe in both themes at 1280 and 320 px on the screen, the question and the first run, by keyboard, and the same file imported again afterwards. Changed because "Contas" has one more cell and the navigation one more entry: `HomeScreen.test.tsx`, `accounts.spec.ts`, `first-account.spec.ts`, `gallery.spec.ts`.

**Results** (own copy of the tree as it was at 14:04 UTC, release program built there, Chromium only, with a load of 20 to 30 on 4 processors):
- `pnpm --dir web test`: 656 passed at 13:42 in the shared tree. In two later runs, 2 and 3 tests of `TransactionsScreen.test.tsx` went over their limit of 5 s; the file alone passes, 79 of 79. The same was seen in cycle 08 (T-034).
- `pnpm --dir web e2e`: 100 passed, 1 failed: `first-account.spec.ts`, the order of the keyboard, because "Categorias" (T-023) is in the navigation and not yet in that list. With that line added in the copy the file passes. The line is of T-023.
- An earlier whole run also had `card-month.spec.ts` (focus lost on "Conta" of "Movimentos", also seen once in cycle 08, cause not found) and `import.spec.ts` (the 10 MB file, over 5 s); each passed 3 of 3 when repeated and in the last run.
- `pnpm --dir web gallery:test`: 41 passed, 1 over its 30 s, `report.spec.ts` SP-013/TC-1, which now opens 36 pages. Its limit is 90 s now and it passes, in 59 s under this load; the whole gallery was not run again after that.
- `lint`, `typecheck` with `api:check`, and `sh scripts/secret-scan` pass.

**Evidence** in `.develop/cycles/09/evidence/`, from the gallery with invented data: `settings-delete-all-1280-light.png`, `account-deletion-320-light.png`.

- **Not verified:** Firefox and WebKit (not installed here), Windows and macOS; a real screen reader; T-035 was still in progress when these tests ran on it; the warning about a folder that others can read was seen only with an invented answer.
- **Skipped or deviated:** the texts above; "O que fica" also says that the files of the bank and her own copies are not touched.
- **Only the user can do:** none.

### After the first delivery (2026-12-27)

- **The focus lost on "Conta" (`card-month.spec.ts`) was a defect of the product.** The router showed a new address as a transition. Until it was drawn, a list whose choice is in the address went back to the old one, so each letter typed chose again and made one more visit; the later visit was taken for a link followed, and the focus went to the heading of the list. Provoked in Chromium with the processor 12 times slower: "Car" made 3 visits, and the focus was lost in 5 of 20 tries. `App.tsx` now has `useTransitions={false}`: 1 visit, and 0 of 20. It holds for every list of that kind: month, "De", "Até", account, category. `App.test.tsx` fails without it.
- **`TransactionsScreen.test.tsx`:** no change of this cycle made it grow; the file takes the same at the last commit, and there it also goes over 5 s when it shares one processor. Eight more tests draw the rows plain, and the walks find a movement by its identifier. On one processor the slowest went from about 1.0 s to 0.6 s and the whole file from 14.6 s to 12.2 s. No limit raised, no case dropped. With six workers on one processor some tests still go over 5 s, there and in `HomeScreen`, `ReportScreen` and `CategoriesScreen`.
- **Keyboard journeys:** `tabTo` waits until the control is there and can be used, which covers every journey that uses it. Proved with each reading held back 400 ms: "both screens with the keyboard only" failed and passes. The same trial found two more tests that looked too early: `expectAccessible` now waits for what is being read again, and `correction.spec.ts` for the limited list before "Seguinte".
- **Final runs**, own copy of the final shared tree with its back end, Chromium only: browser suite 102 passed, with both deletion journeys; gallery 42 passed; unit 659 passed (shared tree, with coverage: 98.6% of lines); lint, typecheck and secret-scan pass. Firefox, WebKit, Windows and macOS not verified.

### After the review of cycle 09 (suggestions 3 and 4)

- The last account deleted from "/" leaves the focus on the main region; so does one already gone there, which lost it too. While the question is open nothing outside it can take the focus, so it is given once the question has gone.
- "Todos os dados foram eliminados." is said once: the visit is cleared as soon as it is told, and a reload shows only the first run.
- Both tests failed first (`deletion.spec.ts`, `HomeScreen.test.tsx`). Run: `deletion.spec.ts` 3 passed and `first-account.spec.ts` 6 passed (Chromium, release build); the four unit files concerned, 42 passed; lint, typecheck and secret-scan pass. The whole suites were **not** run again, as asked, while security and QA read.

### After QA and security of cycle 09

- **Joining categories (4):** `rules=move` by default into any category but "Por categorizar", with the choice to delete them; also for a category that has only rules.
- **Card payments (5):** a warning that the purchases and the bill would both count; "Não é possível desfazer a eliminação." is right after what goes.
- **Lows:** 6, a category gone in another window is told as such and is no longer offered; 7, the message of a new category leads back to the movements without one (its first page: those already corrected have left it); 9, an account gone during an import; 10, the singular. 8 is out of scope.
- **Other windows after "delete everything":** a `404`, an empty list or an empty answer about the accounts leads that window to the first run (`onEmptied` in `api/client.ts`, `LeadToFirstRun` in `App.tsx`). Until its next request it still shows what it had.
- **Final runs** (own copy of the final tree with the finished back end, Chromium): unit 670, browser 106, gallery 42, all passed; lint, typecheck, `api:check` and secret-scan pass. Not verified: Firefox, WebKit, Windows, macOS.
