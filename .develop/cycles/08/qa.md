# QA — cycle 08

## Scope

SP-019 version 2 (T-073 to T-076), SP-012 version 6 (T-030, T-031, T-032, T-077) and SP-013 version 7 (T-033, T-034, T-080). Built in a copy of the working folder made at 12:06 UTC, with its own target folder, and used in Chromium on temporary data folders. The default data folder and other programs were not touched. `review.md` of this cycle was not read; there was no `security.md` yet.

At the end of the tests every file of `backend/app`, `backend/core`, `web/src`, `web/e2e` and `contracts/` in the working folder was still equal to the copy.

**Scope check.** Every item of the three specs was found in the product or in a passing test. Nothing was dropped. The additions of the devs are judged below.

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 87 passed, Chromium only |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 42 passed |
| unit, web | `pnpm --dir web test` | 582 passed |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | 94 + 291 + 101 passed, 1 ignored on purpose, no failure |
| times, release | `cargo test --offline --release … --test business tc3 -- --nocapture` | 20 000 movements over 60 months: slowest 0.18 s (target 2 s) |
| exploration | throw-away scripts driving the interface | below |

Lint, types, audit, coverage and secret scan were not repeated (`verify.md`).

## Acceptance criteria

"By hand" means by script on the running product, through the interface unless said otherwise, with invented data. The other evidence is a test that passed in the runs above.

| Criterion | Status | Evidence |
|---|---|---|
| SP-019/TC-1 | met | by hand, whole story with the deletion |
| SP-019/TC-2 | met | by hand with 4 of 28 rows; 6 of 14 in `sp019_other_account.rs` |
| SP-019/TC-3 | met | by hand: 1 of 1 goes on, 3 of 3 stops, `409`, nothing stored; the file of two rows in `sp019_other_account.rs` |
| SP-019/TC-4 | met | `mapping.spec.ts`; the warning alone, the box and the focus also by hand |
| SP-019/TC-5 | met | `mapping.spec.ts` |
| SP-019/TC-6 | met | by hand with a second, empty card; the rest in `sp019_card_payments.rs` |
| SP-019/TC-7 | met | `sp019_card_payments.rs`; the name is changed in the store, the operation is of SP-008 |
| S-007/AC-1 | met | by hand, with a month missing, both ends, one month only |
| S-007/AC-2 | met | by hand, also negative; figures of the story in `sp012_report.rs` |
| S-007/AC-3 | met | by hand; real files |
| S-007/AC-4 | met | by hand; real files |
| S-007/AC-5 | met | by hand; real files |
| S-007/AC-6 | met | by hand; real files |
| S-007/AC-7 | met | by hand |
| S-007/AC-8 | met | by hand: 217 figures in 9 combinations of month and account clicked, and the rows of each list added up |
| SP-012/TC-1 | met | by hand, axe and width, both themes, 320 and 1280 px, and zoom 200% |
| SP-012/TC-2 | met | times above |
| SP-012/TC-3 | met | `reports.spec.ts`; real files, 28 of 28 months. See finding 4 |
| SP-012/TC-4 | met | by hand |
| SP-012/TC-5 | met | `sp012_report.rs` |
| S-007/AC-9 | met | by hand: 1, 4, 12 and 70 months of data; real files |
| S-007/AC-10 | met | by hand, also below zero; 12 of 12 totals followed |
| S-007/AC-11 | met | by hand |
| S-007/AC-12 | met | by hand; real files in the three views |
| S-007/AC-13 | met for the keyboard and for colour; **screen reader not verified** | by hand: keyboard only, shades of grey, forced colours. Names, order, row headers and announcements were read in the accessibility tree, not heard |
| SP-013/TC-1 | met | by hand with 12 and 60 months; 1 and 2 in the gallery |
| SP-013/TC-2 | met | by hand; whole months in `reports.spec.ts` |
| SP-013/TC-3 | met | times above |

**SP-019: 7 of 7. SP-012: 13 of 13. SP-013: 7 of 8, and AC-13 in part.** In Chromium only: the specs ask for three engines.

## The owner's real files

Four checking files and one of the card, by script through the API and once through the interface without screenshots. The files were read by a separate reader and the figures were added up by a separate calculation, which uses the category the product gave to each movement. That calculation was first seen to fail with one cent changed. Counts only. Both data folders were removed and checked.

| Check | All | Checking | Card |
|---|---|---|---|
| Movements, each equal to the files, once | — | 398, pass | 67, pass |
| Monthly reports: income, spending, difference, categories, fixed, uncategorized, places | 12 of 12 | 12 of 12 | 4 of 4 |
| Figure equal to its own list | 337 of 337 | 330 of 330 | 85 of 85 |
| Evolution: months | 12 of 12 | 12 of 12 | 4 of 4 |
| Evolution: every category in every month, with its change and its list | 288 of 288 | 288 of 288 | 96 of 96 |
| On the screen: figures and tables of every month | 12 of 12 | 12 of 12 | 4 of 4 |
| On the screen: every figure of the first and the last month clicked | 2 of 2 | 2 of 2 | 2 of 2 |
| On the screen: evolution | 12 of 12 | 12 of 12 | 4 of 4 |

Warnings when importing each file in its account: 0. Payments of the card older than the card file: 8, the card is named and its line is on the chart. Half of the movements (50%) are uncategorized. **No failure.**

## Exploration

| Tried | Result |
|---|---|
| A place followed, its category corrected, a rule made (11 more movements), "Voltar ao relatório" | The category moved by exactly that amount; same month |
| A movement corrected in "por categorizar" of the month | The total of the list changes at once |
| Wrong account: checking file into the card, not noticed; then a newer file and the same file into the checking account | Both are told, with the file and the date. Same file: stopped, one warning alone. "Abrir o Histórico", deletion, both files again: no warning, each movement once |
| The card after that | Finding 6 |
| Month without data, before the first, after the last, not a month | Says so, or shows the most recent; the buttons go to the nearest month |
| One month only | Both buttons off; "São precisos pelo menos dois meses…", and the table |
| Account without movements; account that does not exist; nothing imported | A sentence and "Importar ficheiro"; in an empty account opened with a month in the address, only the sentence |
| Uncategorized purchase of 25 000 € among small ones | 100%, `<1%`, `<1%`; the small bars are still seen |
| More refunded than spent in a month | Figures right; percentages misleading (finding 4) |
| Card that starts halfway | Note, and line "Cartão desde…" on the chart. Not always (finding 1) |
| 70 months, more than 60 chosen | Message, the figures stay; 60 fit at 320 px |
| 320 px, dark, zoom 200% (640 px) | No sideways scroll, axe reports nothing |
| Shades of grey, forced colours | Income, spending and the difference can be told apart |
| Keyboard only: month, place, back, evolution, category, its movements | Possible; focus visible in each step |

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | requirement | medium | po, dev-backend | With one card only, the card is not named when one bill crosses the start of its file: paid on the card just before the file begins, and booked in the checking account just after. Then "Evolução" loses the line "Cartão desde…", the only sign on the chart that the earlier months are not cheaper, and the note becomes vague and proposes to create a card that does not exist. The bank books the two sides 2 to 13 days apart, so an ordinary date of export can cause it. As SP-019 Behavior 6 asks, so no criterion fails. Proposal: with one card, stay sure for a payment up to 15 days after its first movement; and draw the line whenever a card begins inside the range | Card from 02/12, bill of 05/12 in the checking account and its other side of 03/12 not in the card file (its screenshot was replaced in the second look) |
| 2 | requirement, usability | medium | po, dev-frontend | "Evolução" never says that movements are uncategorized. Following "Restauração" with half of the movements without a category shows a total that is too low, and after categorizing a few months it seems to rise. Nothing warns of it; "Relatório" does. Proposal: with a category followed, "N movimentos deste período estão por categorizar", with the link | Import a year, choose a category in "Evolução" |
| 3 | usability | medium | po, dev-ux | The month that is not finished looks like an improvement. With data until the 14th, the last strip goes from -94,41 € to 455,52 €, and it is the month that "Relatório" opens on. The note is one grey sentence, the same almost always, because few files begin on the 1st and end on the last day, and it names both ends when only one is in doubt. Proposal: mark that month on the chart and in its row ("até 14/03"), and name only the end in doubt | A year that ends on 14/03 (`qa-evolution-unfinished-month-light-1280`) |
| 4 | usability | low | po, dev-frontend | With more refunded than spent, the percentages have the wrong sense: "Supermercado 30,00 €, -60%" and "Compras -80,00 €, 160%". They add up to 100, as asked. Proposal: "—" in place of the shares when the total is zero or less | A month with 50,00 spent and 100,00 refunded in "Compras" (`qa-refund-shares-light-1280`) |
| 5 | usability | low | dev-frontend | From a total of "Evolução" the list only offers "Voltar ao relatório". The way back to the category followed is the button of the browser. After "Voltar ao relatório" she is at the top, not at the figure she had followed | "Evolução", a category, one of its totals |
| 6 | defect | low | dev-backend | After the wrong import is deleted, the card keeps the columns of that file. The next file of the card is met with "O formato do ficheiro mudou…", and with few rows she has to choose the sign again. Nothing is read wrongly | Card file; checking file into the card; delete it; another card file |
| 7 | usability | low | dev-ux | "Se o importar aqui sem fazer nada disto, os mesmos movimentos ficam contados duas vezes" is said as a fact also for one row that may be a coincidence (the same fee on the same day), where importing is right. Also "1 das 1 linhas entrou" | File of one row that is in another account |
| 8 | usability | low | dev-frontend | The note about the card is also shown when an income category is followed, where it changes nothing | "Evolução", "Salário" |

None blocks: no criterion fails, no figure is wrong, and what 1 and 3 hide is said in a sentence above the chart.

## Judged as the owner

**In ten seconds, "Relatório": yes, with one condition.** How much came in, how much went out and what was left are clear at once. "Para onde vai o dinheiro" is answered at first by "Por categorizar 81%", which is honest but is not an answer. The answer is one block below: "Onde gastou mais" works without any category, and is the best part of the screen on the first day. When most of the spending is uncategorized I would put that block first. The button "Ver estes movimentos" is in the right place, and one rule for the rent changed the picture.

**In ten seconds, "Evolução": what happened, yes; whether it is getting better, not safely.** The shape is read at once, but with the owner's situation it says "it was going well and got worse when winter came", and that is false: the card began. The dashed line corrects it for who looks at it. For the owner's files it is there.

**What could lead to a wrong conclusion**, in order:
1. Months before the card look cheap: told by the line and the note, except in finding 1.
2. The unfinished month looks good (finding 3).
3. A category followed is too low while half is uncategorized (finding 2).
4. Money moved to the owner's own savings counts as spending until it is put in "Transferência entre contas próprias". Nothing suggests it. For the PO to consider.

**Too much text?** In "Relatório", no. In "Evolução", the note about the card is long: at 320 px it takes nine lines before the chart. "8 pagamentos do cartão (3 205,20 €) são de antes de 02/12/2025: faltam as compras desses meses." says the same. The warning of the wrong account is long and should stay: each sentence is needed, and it stands alone.

### Additions that no spec gives

| Addition | Judgement |
|---|---|
| Line "Cartão desde…" on the chart | Keep; it does more than the note |
| "O que saiu para cada sítio, sem descontar os reembolsos." | Keep: it explains why a place and its category can differ |
| "São precisos pelo menos dois meses…" also for a chosen range of one month | Keep |
| "Voltar ao relatório" when the place is gone | Keep |

The PO still has to confirm them.

## Tests proposed

- Business and UI: one card, a bill that crosses the start of its file (finding 1).
- UI: "Evolução" with a category and uncategorized movements (finding 2, once decided).
- Unit: percentages when the total of the side is zero or negative (finding 4, once decided).
- Business: the columns remembered for an account after its latest import is deleted and an earlier one stays (finding 6).
- UI: more refunded than spent in a month, on both screens.

## Not verified

- Firefox and WebKit: not installed here.
- A real screen reader, for S-007/AC-13; a real phone; print; Windows and macOS.
- Letters at twice the size set in the browser itself: the setting did not take effect in this Chromium. The gallery tests it for the chart. Zoom 200% was tested.
- A real refund that is larger than the spending, a real second card.
- A person who is not technical: the opinion is of QA.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- Clicking every figure of the real files was done for the first and the last month of each view; the other months were compared on the screen, and with their lists through the API.
- SP-019/TC-5, SP-019/TC-7 and SP-012/TC-5 rest on the tests of the suite.

## Only the user can do

- Export older months of the card from the bank and import them, so that the earlier months can be compared.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.
- Try both screens once with a screen reader, if that matters for who will use them.

## Verdict of the first look

Approved, for the copy made at 12:06 UTC. The final verdict is at the end of "Second look".

## Second look

A fresh copy of the working folder of 12:46 UTC, built again, in Chromium on Linux, on temporary folders with invented data. At the end the product files were still the ones tested. Only the four points asked for were tested; the whole suites were not run again by QA: `verify.md` has them (491 Rust and 603 web tests).

### 1. The findings of the first look

| # | Result | What was seen |
|---|---|---|
| 1 | closed | A card that starts between the two sides of a bill: the line "Cartão desde 02/12/2025" is there, and the months before it have stripes and "sem compras do cartão" |
| 2 | closed | "Há 92 movimentos por categorizar neste período (11 889,78 €). Os que forem de «Restauração» faltam neste total.", and the list it leads to has that total |
| 3 | closed | March is striped, with "até 14/03" in the table and above the chart. Whole months: nothing is said |
| 4 | closed | More refunded than spent: no percentages |
| 5 | closed for the way back | "Voltar à evolução" keeps the category. The return to the top of the report was not tested again |
| 6 | closed | The next card file is no longer met with "O formato do ficheiro mudou"; the columns are proposed again |
| 7 | closed | "Se for coincidência, como a mesma comissão no mesmo dia, continue." |
| 8 | closed | Following "Salário", its panel has no card note, line or card stripes |

**Does "Evolução" now answer safely whether things are getting better?** For the three cases asked, yes: what is full can be compared, what is striped cannot, and that is seen before reading. With 12 months of checking and 4 of card only three months are full, which is the truth. **Not yet when the card file ends before the checking file** (finding 9).

**Is it still calm?** At 1280 px, yes, light and dark. The stripes are lighter than the full columns, so the eye goes to the months that count. At 320 px the chart is dense but can be read: no sideways scroll, axe reports nothing in both themes. The marks are at their limit: I would add no other kind. What is too much is the text before the chart (finding 10).

### 2. A quick user

Pressed with the mouse, with the clicks counted by time and place as a system does.

| Tried | Result |
|---|---|
| 20 movements corrected one after the other, "Não criar regra" as soon as it appears | 20 stored, 0 clicks lost |
| "Seguinte", as soon as the page changes, through 8 pages | 7 presses, 0 lost |
| "Seguinte" four times without moving the mouse | One page only: the list goes back to its top, and the pointer is then over the category of a movement. The further clicks do nothing, which is right |
| "Mês anterior" five times, 60 and 200 ms apart | Five months back |
| Double click on "Criar regra" | One rule, nothing else pressed |
| Three messages closed without moving the mouse, 150 ms apart | Each click closes one |
| Five rules deleted, each with its question | 5 deleted, 0 clicks lost |
| A box pressed three times; "Porquê?" three times; five entries of the navigation; the link of the result right after "Importar" | Each click counted |

**No wanted click was lost.**

### 3. The wrong account

| Case | Result |
|---|---|
| One wrong import, then a newer file and the same file in the right account | Told in both; the same file is stopped. After the deletion, no warning, each movement once |
| Two wrong imports, then one file with the rows of both | "28 das 28 linhas entraram com 2 importações. A que trouxe mais, 14, foi a do ficheiro «jan.csv»…", and to delete both. After the deletion of both, each movement once |
| Only one of the two deleted | 14 of 28 rows told, not stopped (finding 11) |
| One row by chance | Clear, and she is told to go on |

### 4. The five real files

By script and once through the interface without screenshots, each on its own folder, both deleted and checked. Counts only.

| Check | All | Checking | Card |
|---|---|---|---|
| Movements equal to the files, once | — | 398, pass | 67, pass |
| Monthly reports, by script and on the screen | 12 of 12 | 12 of 12 | 4 of 4 |
| Figure equal to its own list, by script | 337 of 337 | 330 of 330 | 85 of 85 |
| Evolution, by script and on the screen | 12 of 12 | 12 of 12 | 4 of 4 |
| Evolution of every category, by script | 288 of 288 | 288 of 288 | 96 of 96 |

Warnings: 0. In the view of all accounts, 8 months are marked as without the card and 1 as not finished, with the line of the card. Both accounts end in the same month, so finding 9 does not touch these files today. **No failure.**

### New findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 9 | requirement | medium | po, dev-frontend, dev-backend | A card file that ends before the checking file makes the last months look much better, with full columns and no mark. In the test the difference goes from 129,23 € in December to 475,68 € and 417,47 €, only because the card stops in December. The dev of T-034 had noted it. It is the opposite end of finding 1, and the owner can meet it at the next import, by bringing one file and not the other. Proposal: the same stripes and "sem compras do cartão" in the months after the last movement of a card, and "cartão até 31/12" in the month where it stops | Checking until March, card until December (`qa-evolution-card-stopped-light-1280`) |
| 10 | usability | low | dev-ux | With a category at 320 px, three sentences and a button come before the chart, which starts on the second screen. The sentence of the incomplete months repeats what the chart and the table now say. Proposal: remove it, or put it after the chart | "Evolução", a category, 320 px |
| 11 | usability | low | po | When exactly half of a file is in another account, the first advice is "Se for coincidência… continue", and "Importar" counts 14 movements twice. Fourteen rows are no coincidence. Proposal: say that sentence only for one or two rows | Two wrong imports, delete only one, send the whole file |

None blocks: no criterion fails and every figure is right. Finding 9 should be corrected before the owner's next monthly import.

### Tests proposed

- UI: a card that stops one and three months before the checking account.
- UI: two wrong imports, one deleted, then the whole file.

### Screenshots

Each `qa-*.png` holds invented data only. `qa-evolution-card-stopped-light-1280.png` replaces `qa-evolution-no-card-line-light-1280.png`. `qa-evolution-unfinished-month-light-1280.png` and `qa-refund-shares-light-1280.png` show the version of the first look.

### Not verified

- Firefox and WebKit; a real screen reader; a real phone; print; Windows and macOS.
- The double click with a real mouse and with the time set by another system.
- S-007/AC-13 for the screen reader, as in the first look.

### Skipped or deviated

- The whole suites were not run again. No test was added to the product.

### Only the user can do

- Always export the card and the checking account up to the same day, until finding 9 is corrected.
- Export older months of the card; install Firefox and WebKit where they are to be verified.

## Verdict

VERDICT: APPROVED
