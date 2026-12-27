# QA — cycle 09

## Scope

SP-020 version 2 (T-081, T-082, T-083), SP-008 version 9 (T-022, T-078, T-023, T-079) and SP-014 version 10 (T-064, T-035, T-036). T-084, the guide, comes later. Built in a copy of the working folder made at 15:01 UTC, with its own target folder, and used in Chromium on temporary data folders. The default data folder and other programs were not touched.

**What changed while testing.** At 15:14 UTC the focus and the message after a deletion were corrected in `AccountsScreen.tsx`, `FirstRunScreen.tsx` and `HomeScreen.tsx`. A second copy, of 15:17 UTC, has that correction; what was run again on it is said below. The changes in `backend/app/src/platform/` from 15:18 UTC on **were not tested**.

**Independence.** `review.md` was read at the end, after the exploration. Finding 1 was then looked for because of it, and reproduced here with a script of QA. The other findings were made before.

**Scope check.** Every item of the three specs was found in the product or in a passing test, except the guide (SP-014 Behavior 8).

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | first copy 102 passed; second copy 103 passed |
| unit, web | `pnpm --dir web test` | first copy 659 passed; second copy 660 passed |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | first copy 42 passed |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | 94 + 350 + 115 passed, 1 ignored on purpose, no failure |
| times, release, 20 000 movements | `cargo test --offline --release … --test business tc10` and `sp014_store` | summary 227 ms, evolution of 60 months 159 ms (target 2 s); check of the store 25 ms, whole start 41 ms (target 1 s) |
| exploration | throw-away scripts driving the product | below |

One run of the end-to-end suite on the second copy had 2 failures in `deletion.spec.ts`. It was an error of QA: the program had not been built again and was the earlier one, without the correction. Built again, 103 passed. Lint, types, audit, coverage and secret scan were not repeated (`verify.md`).

## Acceptance criteria

"By hand" means by script on the running product, through the interface unless said otherwise, with invented data. The other evidence is a test that passed in the runs above.

| Criterion | Status | Evidence |
|---|---|---|
| SP-020/TC-1 | met | by hand; axe and width in both themes, 1280 and 320 px |
| SP-020/TC-2 | met | by hand, API: 89 and 90 days; payment at 50 and 51 days, also at 80 |
| SP-020/TC-3 | met | by hand: 6 and 7 days by API; card until 20/05 on the screen |
| SP-020/TC-4 | met | by hand: only account at 100, 7 and 6 days; one of two at 100 and 30 days |
| SP-020/TC-5 | met | by hand; "Movimentos" says nothing |
| SP-020/TC-6 | met | by hand |
| SP-020/TC-7 | met | by hand: card from 20, 8 and 7 March |
| SP-020/TC-8 | met | by hand |
| SP-020/TC-9 | met | by hand: 14 and 3 of 28 told without coincidence, 2 of 3 with it, 2 of 28 not told |
| SP-020/TC-10 | met | times above |
| S-004/AC-1 | met | by hand; the 27 categories are those of the PRD |
| S-004/AC-2 | met | by hand; names with other case, accents and spaces refused |
| S-004/AC-3 | met | by hand in "Movimentos", "Regras", "Relatório", "Evolução" |
| S-004/AC-4 | met | by hand, to the cent; five quick presses end the same on the screen and in the store |
| S-004/AC-5 | met | by hand, cancelled and done |
| S-004/AC-6 | met | by hand; the refusal of the API in `sp008_categories.rs` |
| S-004/AC-11 | met | by hand, through the three kinds and back |
| SP-008/TC-1 | met | by hand: "7 deixam", 15 → 8 decided |
| SP-008/TC-2 | met | by hand for a change of category and of text; the deletion in `left-by-hand.spec.ts` |
| SP-008/TC-3 | met | by hand, same number and sum |
| S-008/AC-4 | met | by hand; five words that are almost right are refused, Enter deletes nothing |
| S-008/AC-5 | met | by hand, also after closing and opening; newer list in `sp014_deletion.rs` |
| S-008/AC-6 | met | by hand with a marker, and with the real files |
| S-008/AC-7 | met | by hand |
| S-008/AC-8 | met | by hand, with an account that shares 20 movements with another |
| SP-014/TC-1 | met | by hand for the account name; descriptions in `sp014_deletion.rs` |
| SP-014/TC-3 | met as written | by hand: damaged in the middle, cut to half, empty, not a store; each refused and unchanged. With a migration pending: `sp014_store.rs`. **Behavior 6 fails after it: finding 1** |
| SP-014/TC-4 | met on Linux | by hand: `755` and `777` become `700`, a chosen folder and a link stay. The program never opens a page by itself on Linux: that part is in `sp014_folder.rs` and was not seen on a Mac |
| SP-014/TC-5 | **not verified** | the guide is T-084 |

**SP-020: 10 of 10. SP-008: 10 of 10. SP-014: 8 of 9, with a defect in Behavior 6.** Chromium only: the specs ask for three engines.

## The owner's real files

Four checking files and one of the card, by script through the API and through the interface without screenshots. The files were read by a separate reader; the movements were compared with the files, and every figure was added up apart from the movements and the kinds of their categories. The comparison was seen to fail with one cent changed. Counts only. All the data folders were removed and checked.

| Step | Movements | Reports, by API | On the screen |
|---|---|---|---|
| Five files imported, 0 warnings | 465, pass | pass | 24 of 24 |
| Categories renamed, two joined | 465, pass | pass | 24 of 24 |
| One changed to internal transfer and back; own category with corrections and rules | 465, pass | pass | API only |
| One checking import deleted | 378, pass | pass | 21 of 21 |
| Brought back | 465, pass | pass | 24 of 24 |
| All five again: 0 added | 465, pass | pass | API only |
| Card account deleted (67) | 398, pass | pass | 24 of 24 |
| Card made again | 465, pass | pass | 24 of 24 |
| Category of the card payments deleted | 465, pass | pass | API only |
| Everything deleted | 0, pass | pass | first run |
| Started again with the five files, by API | 465, pass | pass | — |

By API another checking import was deleted: 351 movements, pass. About 1 400 comparisons in each full step, some 600 of them a figure against its own list.

**Months marked without reason: none.** 0 accounts behind. The marks are the months before the card begins (8), the month where it begins and the two ends of the data.

**What is left after deleting everything:** of 291 descriptions and file names, 0. Three are also texts of the starting rules, and are in a new folder too. The account data and the balances above the tables were searched as well: nothing that a new folder does not have. The amounts are kept as numbers and cannot be searched as text: the tables of accounts, imports and movements have 0 rows, the store has no free page, no date of a movement is in it, and it has as many pages, categories and rules as a new one.

## Exploration

| Tried | Result |
|---|---|
| Every report after each rename, join, change of kind and deletion | Always equal to the movements |
| Category deleted in another window while followed, renamed or deleted here | Told, nothing lost. While correcting: finding 6 |
| Letters typed quickly in 9 lists of the screens, processor 6 times slower | Right choice and focus kept in all |
| The same in a movement, in the form of a rule, in "Mover os movimentos para" | Nothing saved before Enter |
| Account that shares movements with another file | The other one stays whole; the same name can be used again |
| Card deleted and made again | Spending goes down and comes back to the cent |
| Everything deleted, closed, opened, started over | First run both times; the same file enters whole |
| Focus and message after the last account and after everything (second copy) | Focus on the main region; not said again after loading the page |
| Another window open meanwhile | Shows the empty state and leads to the first run |
| Copy of the folder put back | 52 movements and 3 accounts, as before |
| Damaged store, then the good file in its place, after a normal close | Refused, unchanged; then everything is there |
| The same after the program was killed while deleting | **Finding 1** |
| Keyboard only: delete an account, delete everything | Possible; "Cancelar" has the focus first |
| 320 px, light and dark: "Evolução", "Relatório", "Categorias", "Regras", "Definições", first run | No sideways scroll, axe reports nothing |

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | defect | **high** | dev-database | **A backup put in the place of the store can open changed, without a word.** When the program was killed while deleting, a journal stays beside the store. The text of the refusal says to put a backup in the place of the file; the journal of the later store is then written over it. Expected: the backup as it was. Result: a backup with 2 500 movements without a category opened with all of them in "Compras", given by a rule that is not there. The same as finding 1 of `review.md`, where it happened much more often | 2 500 movements; close; copy the store; open, make a rule that takes them all; `SIGKILL` during the deletion of the account or of everything; put the copy in place of `bank-classifier.sqlite` only; open. 40 kills, 11 left a journal, 1 opened different |
| 2 | requirement | medium | po, architect | **"Faltam as compras daí em diante" is said when nothing is missing, and cannot be cleared.** Both files exported on 31/08, last purchase with the card on 18/08: the month is striped and the card named. Importing the card again gives "Nenhum movimento novo." and the sentence stays. The same with a savings account that has one movement each quarter: income and spending are marked. As the spec asks (7 days). Proposal: count the end of the period that the file itself declares ("Data até"), or the day of its import; meanwhile say "podem faltar", as "Relatório" does | `qa-evolution-card-little-used-dark-320.png` |
| 3 | requirement | medium | po | **A card replaced by another marks all the earlier months.** Old card until June, new one from July, everything imported: January to June are striped, "falta outro cartão", as long as they are in the range. Nothing is missing. As Behavior 4 asks. Proposal: not to mark the months before a card when another one has movements there and no payment is without its other side | `qa-evolution-replaced-card-light-1280.png` |
| 4 | requirement | medium | po | **Joining two categories undoes the rules of one.** The screen says that to join two she eliminates one. "Supermercado" into another: 17 rules go, and in the next month "CONTINENTE" and "PINGO DOCE" come without a category. The dialog says so, but the only way out is to change 17 rules one by one before. As S-004/AC-5 asks. Proposal: offer to pass the rules to the receiving category | Join "Supermercado" with "Compras", import the next month |
| 5 | usability | medium | dev-ux, po | **Deleting "Pagamento do cartão de crédito" counts the card twice, and the question does not say it.** It says "Passam a contar nos totais". In the test spending and income went up 426,00 € each. Also, at 1280 × 800 "Não é possível desfazer a eliminação." is below what is seen of the dialog. Proposal: "As compras do cartão e o pagamento delas passam a contar as duas." | `qa-card-category-deletion-light-1280.png` |
| 6 | defect | low | dev-frontend | Choosing a category that was deleted in another window says "Este movimento já foi eliminado.", which is false and frightens. The movement is there. The list goes on offering that category, and it repeats | Two windows: "Movimentos" in one, delete "Viagens" in the other, choose it in the first |
| 7 | usability | low | po, dev-ux | A category is missing in the middle of correcting: she goes to "Categorias" and the message leads back to page 1 of all the movements. She was on page 3 of those without a category | Page 3 of "Por categorizar", create a category, "Movimentos" |
| 8 | requirement | low | po | A month of the checking account forgotten in the middle shows 0,00 € of income and full columns, with no mark. Out of the scope of SP-020; the 0 is a sign by itself. A month of the card forgotten is told by its payment | Checking without May, card with May |
| 9 | usability | low | dev-frontend | Import in a window whose account was deleted in another: "Não foi possível concluir a operação. Tente de novo", which never helps | Two windows |
| 10 | usability | low | dev-ux | "Serão removidos 1 movimento, as suas importações…" | Account with one movement |

Finding 1 blocks: she loses what she had saved, by doing what the program tells her. No criterion fails in 2 to 5, and no figure is wrong, but 2 and 3 will meet the owner within the year.

## Judged as the owner, one year in

**What would confuse me.** Being told that purchases are missing when I have just imported everything (2), and half a year in stripes because the bank sent me a new card (3). After two or three such months I would stop believing the stripes, also when they are right. For the forgotten file they are exactly what I needed: the sentence names the card and the button brings me to the right place.

**What would make me lose something.** The backup (1). Then the rules of a category that I only wanted to join (4). Everything else asks first, with the right number, and does what it said.

**Categories** feel like mine: rename and change of kind are clear and the reports follow at once. **Starting again** is the best part: it says what goes and what stays, cannot happen by accident, and leaves nothing behind.

**Too many warnings?** No. In an ordinary year each screen has at most one, and seven of the nine have none. The limit is "Evolução" with a category followed and two accounts behind: three sentences, and at 320 px the chart begins at 776 px, on the second screen. I would add no other. The problem is not how many, but that one of them can be false.

## Tests proposed

- Business, real process: a backup of the **same** store, taken before rules and movements were added, put in place after a kill during the deletion of an account, of an import and of everything; the content equal to the backup (finding 1).
- Business and UI: both files until the same day, last purchase 13 days before; a savings account with one movement each quarter (finding 2, once decided).
- UI: a card replaced by another (finding 3, once decided).
- Business: two categories joined, then an import with the texts of the rules that went (finding 4, once decided).
- UI: a category deleted elsewhere and chosen in a movement (finding 6).

## Screenshots

Three, in `.develop/cycles/09/evidence/`: `qa-evolution-replaced-card-light-1280.png`, `qa-evolution-card-little-used-dark-320.png`, `qa-card-category-deletion-light-1280.png`. **Each holds invented data only:** they were taken by one script that creates its own accounts and movements ("Cartão novo inventado", "LOJA INVENTADA", round amounts) on new folders and never opens the real files; the scripts for the real files take none. Each was looked at afterwards.

## Not verified

- The correction of finding 1 and of the others in `backend/app/src/platform/`, still being written. The tests of Rust, the gallery and the exploration of SP-020 and SP-008 ran on the first copy only; the end-to-end and unit tests of the web, the deletions, finding 1 and the real files ran on the second.
- SP-014/TC-5, the guide (T-084).
- Firefox and WebKit: not installed here. Windows and macOS, with the page that opens by itself after a copy comes back.
- A real screen reader; a real phone; a person who is not technical: the opinion is of QA.
- A store damaged while the program runs: tried once, the pages already in memory went on being shown, so it proves nothing.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- `review.md` was read before the end (above).
- The parts of criteria that rest on the tests of the suite are named in the table.

## Only the user can do

- Nothing for this verdict. If wanted: install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified, and try the program on their own Mac once the guide is ready.

VERDICT: REJECTED
