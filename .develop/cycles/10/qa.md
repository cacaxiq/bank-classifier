# QA — cycle 10

## Scope

SP-021 version 1, SP-009 version 9 and SP-005 version 11, with S-002 and S-006. SP-022 is the last gate and comes after the commit. The guide and the workflow were being edited and were left out.

**What was tested.** A copy of the working folder made at 19:00 UTC, built in release with its own target folder. At 19:18 `spreadsheet_reader.rs`, `settings.rs` and one web test changed; they were copied at 19:27, built again, and what depends on them was repeated (marked "both" below). At 19:27 the product files of the copy were equal to those of the project. Temporary data folders only, all removed.

**Independence.** `security.md` was not read. The notes of the devs were read at the end; finding 2 was then tried because of the notes of T-024.

**Scope check.** Every item of the three specs was found in the product or in a passing test, except the guide (part of SP-005/TC-11).

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 144 passed, both builds |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | second build: 126 + 426 + 146 passed, 0 failed, 2 ignored (they write the fixtures) |
| unit, web | `pnpm --dir web test` | first copy: 713 passed, 1 expected failure |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | first copy: 42 passed |
| WebKit | `node web/e2e/webkit/check.mjs`, all three parts | first build: passed |
| exploration | throw-away scripts driving the product | below |

One end-to-end run and one run of the files, meant for the second build, used the first by an error of QA (the program was in use and was not replaced). Both were repeated with the right one, whose checksum was compared. Lint, types, audit and coverage were not repeated.

## Acceptance criteria

"By hand" is by script on the running product, with invented data and expected values written apart. "Suite" is a test that passed in the runs above.

| Criterion | Result | Evidence |
|---|---|---|
| SP-021/TC-1 | met | by hand, API and screen: August marked, card, 27/07 and 05/08 named; "Relatório" in August and not in July |
| SP-021/TC-2 | met | by hand: 16/08 told, 17/08 not; last purchase on 18/08 with every bill matched, nothing told |
| SP-021/TC-3 | met | by hand: same file again, still told; the new file ends it. The detail no longer advises to import it again |
| SP-021/TC-4 | met | by hand: into the other category and into one of her own, without and with one unmatched bill (1 before, 1 after), renamed too |
| SP-021/TC-5 | met | by hand: 5 and 5 marked; 4 before or 4 after, not; savings only, not |
| SP-021/TC-6 | met | by hand: 12 kills through a link in each build, 3 and 2 left a journal, 0 wrong contents; permissions kept; after "delete everything" nothing beside the real file |
| SP-021/TC-7 | met | suite |
| S-006/AC-1 | met | suite; the same rule in the model below |
| S-006/AC-2 to AC-6 | met | by hand: 6 invented stores of 780 movements, some 3 600 comparisons each |
| S-006/AC-7 | **met, with an exception: finding 1** | by hand, also by keyboard only |
| SP-009/TC-1 | met | suite; the addresses seen have only ids, months and fixed values |
| SP-009/TC-2 | met | suite; the grouping also in the model by hand |
| SP-009/TC-3 | met | by hand, 20 000 movements: money out 0.10 to 0.19 s, money in 0.01 s (target 2 s) |
| S-002/AC-1 | met | by hand, `.xlsx` and `.xls` with a title, merged cells, empty rows and a total: same 6 movements in both |
| S-002/AC-2 | met | by hand: header on line 6, text above not shown; another line chosen, suite |
| S-002/AC-3 | met | by hand, also debits already negative and zeros in the empty side |
| S-002/AC-8 | met | by hand: `,` and tab, `aaaa-mm-dd`, both decimals. See finding 6 |
| S-002/AC-9 | met | by hand for a formula without a stored value; macro and link, suite |
| SP-005/TC-1 | met | by hand: 150 MB inside a small file, a cell in the last row and column; answers after it. The rest, suite |
| SP-005/TC-2 | met | suite |
| SP-005/TC-3 | met | by hand for the moved row, no movement of 12,00 €; the extra `;`, suite |
| SP-005/TC-4 | met | by hand without a header; with it, suite |
| SP-005/TC-5, TC-6, TC-9, TC-10 | met | suite |
| SP-005/TC-7 | met | suite |
| SP-005/TC-8 | met | by hand for amounts, on the screen; for dates, suite |
| SP-005/TC-11 | **met in the product; the guide not verified** | by hand and suite |
| SP-005/TC-12 | met | by hand: 5 000 movements beside 20 000 in 0.2 s; 49 999 rows previewed in 0.7 to 1.0 s; dates from 1904 right |

## 1. Files

Some 50 invented files. **No wrong amount, sign or date was stored in silence.** What cannot be read is left out with a reason: numbers with three decimals, a day that does not exist, a minus at the end, parentheses, `5/3/2026` as text. Hidden first sheets are skipped, a time of day is dropped, equal rows both stay.

**The owner's own kind of file:** as easy as before. None of the five asks anything.

**Can a person get out of every refusal?** Yes without a header, with unreadable dates, with a web page called `.xls`. **No** with a password or with the table on another sheet (finding 3).

**Is what is left out said before storing?** Only when it is among the first ten rows (finding 4).

## 2. Groups

Every group equals "Movimentos"; all of them together equal "Relatório" and "Evolução", for everything, single months, a range and each account. In 56 rules made from groups (first build, 4 stores) and 28 more (second, 2 stores): what changed is exactly the number shown, nothing set by hand or by an older rule moved, and each of those undone brought back every movement as it was.

- **A place in two groups.** She is not told, but not misled either: the screen says "Os movimentos com a mesma descrição, juntos". To the question "how much do I spend here?" the answer can be low without her knowing. Out of the scope of S-006. One sentence would do: "O mesmo sítio pode aparecer em mais de um grupo, se o banco o escrever de maneiras diferentes."
- **A rule that leaves some of the group out.** Here she **is** misled: finding 1.

## 3. Corrections

No false alarm and no silence in some 25 invented calendars, beyond what SP-021 accepts. One accepted case deserves to be known: a card whose files never show the payment received, with the last purchase just before a bill, is told "O pagamento de {data} mostra que falta um extrato do cartão" when nothing is missing, and importing the same file does not end it. The next purchases do. The real card shows the payments, and nothing is told there.

Accepted by the spec too: transfers joined **into** "Pagamento do cartão de crédito" count as bills (7 told).

## 4. Going back, keyboard, accessibility

- The ten screens and a group, 1280 and 320 px, light and dark: axe reports nothing, no sideways scroll.
- Going back: same place in the ten screens at 1280; in a group, the same row at 1280 and 320. At 320 the first script gave differences, caused by the script, which opened the menu after measuring; measured again, the place is kept in the six screens tried. The suite and WebKit cover all of them at both widths.
- Keyboard only: choose the category of a group, leave with Escape (the focus returns to the list), create the rule, undo it. The focus is never lost.
- WebKit: place, screens and narrower windows passed.

## 5. The owner's update

| Data made by | Closed | Opened with this version |
|---|---|---|
| `120b005` | normally, by force | 32 answers compared (accounts, categories, rules, imports, movements, figures of each month and account): all equal |
| `7c70b3b` | normally, by force | the same, with a category created and one renamed |

The columns are remembered, the next month enters without questions, a file already imported adds 0, and the older version still opens the folder. Closed by force in the middle of an import, 40 times, 8 with a journal: always the state before or after, never another. **Nothing to do by hand.**

## 6. The five real files

By script, no text shown or kept; the folders were deleted and checked. All three with the first build; the one made with `120b005` again with the second, with the same result.

| Check | Now | Made with `120b005` | Made with `7c70b3b` |
|---|---|---|---|
| Rows 45, 114, 120, 197, 67; left out | 0 | 0 | 0 |
| Movements, expected 465 | 465, each once | 465, each once | 465, each once |
| Groups, 164 out and 20 in, equal to a separate reading of the files, to the cent | yes | yes | yes |
| Groups, lists, reports and evolution | 3 295 comparisons, all equal | the same | the same |
| Accounts told as behind; months without the checking account | 0; 0 | 0; 0 | 0; 0 |
| All imported again | 0 added | 0 added | 0 added |

The rule of a group leaves something out in 6 of 184; the screen offers it for 1, where it takes 1 of 2. Of the 111 groups offered, 110 are taken whole. In 8 the rule also takes other places, 2 to 5 in all. All 111 undone without a trace. After deleting everything, 0 of 233 descriptions are left in the folder.

## Findings

None is high.

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | defect | **medium** | dev-frontend (text), po | **The group promises more than the rule does.** The page says "Com uma regra, estes e os próximos iguais ficam **todos** com a que escolher". The dialog then says "1 passa para a categoria", without saying that the group has 4, and the message after it does not say that 3 stayed. She finds out by "várias". The rest has to be corrected one by one, because the group no longer offers a category. In invented data up to 38 of 48 stayed out (`BAR`). Expected: the dialog says "3 movimentos deste grupo ficam de fora", and the page does not say "todos" | "COMPRA 1234 LOJA AZUL", "COMPRA 9876 LOJA AZUL", "COMPRA 5521 LOJA AZUL" and, as the newest, "COMPRA LOJA AZUL"; give the group a category. `qa-group-rule-takes-one-of-four-light-1280.png` |
| 2 | requirement | **medium** | po, architect | **A group can propose a rule that takes nearly everything.** For "COMPRA 77 LOJA AZUL" the text is "COMPRA". The preview shows it honestly (14 movements, 10 change, other places named), and it can be undone; but it is the program's proposal, and as an older rule it wins over every later one. It is the rule text of SP-006 with fewer than four digits. Not that wide in the real files. Proposal: when the text takes other groups, say so, or propose the name after the number | "COMPRA 77 LOJA AZUL", "COMPRA 78 LOJA AZUL" and other purchases "COMPRA 1214 OFICINA"; give the first a category |
| 3 | usability | **medium** | dev-frontend, po | **Two refusals without a way out.** (a) `.xlsx` with a password: "use «Guardar como», escolha «Livro do Excel (.xlsx)»". Excel keeps the password when it saves so, and the same refusal comes back; the word password is never said. `.xls` with a password: only "exporte em CSV ou Excel", which she did. (b) The table on the second sheet: the same sentence. Expected: "Se o ficheiro tem senha, retire-a no Excel" and "Só é lida a primeira folha: ponha os movimentos na primeira" | `qa-import-password-dead-end-dark-320.png`; a workbook with "Resumo" first and "Movimentos" second |
| 4 | usability | **medium** | dev-frontend | **Rows left out after the tenth are not told before importing.** 28 rows, 13 with an unreadable date from row 17 on: the screen shows ten good rows and "Importar". The result then lists the 13 with their reason, so nothing is lost in silence. The answer already has `readable_row_count` (15). Expected: "13 linhas não vão ser importadas" | CSV with days 16 to 28 as `16-3-2026` |
| 5 | usability | **medium** | dev-backend, dev-frontend | **Other sheets are ignored without a word.** A workbook with one month per sheet imports the first and says "4 movimentos importados". Nothing on the screen says that there was another sheet | Sheets "Março" and "Abril", four rows each |
| 6 | defect | low | dev-backend, po | One amount as `-1,234.56` makes every row unreadable, those with `-2.00` too. Nothing wrong is stored and the message gives the formats, but she cannot change them easily | Three rows, one with `-1,234.56` |
| 7 | usability | low | po | A closing line with a date ("Saldo final", 31/03, 269,70) enters as money in. It cannot be told from a movement; it is seen in the preview only if it is among the first ten rows | Total with a date at the end |

**Why none blocks.** No figure is wrong, nothing is lost in silence after an import, and all can be undone. Findings 1, 3 and 4 are mostly sentences: they are worth correcting before the commit, since this is the last cycle. S-006/AC-7 says that the rule matches the transactions of the group: that holds in 110 of the 111 real groups offered; the PO has to accept the exception or have finding 1 corrected.

## Tests proposed

- UI: a group whose rule takes part of it: the dialog says how many stay out (1).
- UI: `.xlsx` and `.xls` with a password; the table on the second sheet; two sheets with movements (3, 5).
- UI: unreadable rows only after the tenth (4).

## Screenshots

Two, with invented data only, looked at afterwards: `qa-group-rule-takes-one-of-four-light-1280.png` and `qa-import-password-dead-end-dark-320.png`. The cycle has 9 files, 932 kB.

## Not verified

- The guide, with its part of SP-005/TC-11, and the workflow: being edited.
- Firefox; Safari itself; Windows and macOS, where the owner has the program. The specs ask for three engines: the tests ran in Chromium, and WebKit only with `check.mjs`.
- Files written by Excel or by another bank: these were written by openpyxl, XlsxWriter and LibreOffice. That Excel keeps the password in "Guardar como" is known, not tried here.
- A real screen reader, a real phone, a person who is not technical: the opinion is of QA.
- The gallery, the web unit tests and WebKit on the second build: only the reader of spreadsheets had changed.
- Changes made in the project after 19:27 UTC.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- The commit `7c70b3b` is not in this repository; it was read from `/home/user/bank-classifier-fix`.

## Only the user can do

- Nothing for this verdict. Before updating: close the program normally and copy the data folder.

## Verdict of the first look

Approved, for the copies of 19:00 and 19:27 UTC, with the seven findings above. The final verdict is at the end of "Second look".

## Second look

Copies of 20:19, 20:45, 21:04 and, for everything said here unless another is named, **21:06 UTC**, with the product code declared final. After the last run the product files of the copy were still equal to those of the project. The scripts were written again. Chromium and invented data, except where said. End-to-end suite: **148 passed**, once, none failed. The suites of Rust, of the web units and of the gallery were not repeated (the full verification of the orchestrator ran at the same time), and neither was `check.mjs` in WebKit.

**A correction of the first look.** It said that no wrong amount was stored in silence. One kind of file was not tried: a CSV with commas, decimals with a comma, no quotes and a spare last column, where `-1,20` entered as -1,00. The team found it; QA reproduced it on the copy of 20:45 in five variations. It is corrected (below).

### 1. The findings

| # | Result | What was seen |
|---|---|---|
| 1 | **closed** | The page asks her to see what changes before creating. The dialog says "3 dos 5 movimentos deste grupo ficam de fora e não mudam" and "12 dos que mudam não são deste grupo", and follows a text edited by hand. The message afterwards says how many stayed out, with the way to them. In a group with movements without a category, the rest can still be given one |
| 2 | **closed** | "COMPRA 77 LOJA AZUL" gives "LOJA AZUL" |
| 3 | **closed** | Real files with a password, `.xlsx` and `.xls`: remove the password first, and "Guardar como" keeps it. Table on the second sheet: only the first visible sheet is read |
| 4 | **closed** | "13 linhas não vão ser importadas", with "Ver quais e porquê"; also with remembered columns, and with 130 rows (the first 100) |
| 5 | **closed** | "Só foi lida a folha «Março»… mais 2 folhas com conteúdo", and what to do. Empty and hidden sheets say nothing |
| 6 | **closed** | `-1,234.56` is read when the column proves it |
| 7 | accepted | Written in the plan |

**The proposed text, in later months.** 24 invented stores, a rule made from every group, then another month with new shops: 325 rules, 1 196 later movements, **0 taken by the rule of another place**. In the copy of 20:45 there were 30, all because of names of three letters ("BAR" took "BARBEARIA"): reported and corrected. The price is that "BAR 12" does not take "BAR 14" next month, and the dialog says that it stays out: too little can be followed by another rule, too much cannot. A city or a payment method after the name is not proposed any more. Two proposals can still surprise, both in sight in the dialog and both can be edited:
- "TASCA 05/03 COMPRA CARTAO" gives "COMPRA CARTAO", because the date is taken for a reference;
- "PORTO 12 TASCA AZUL" gives "PORTO", because the city comes first.

**The real group of 3 that takes others.** In the final version its rule takes 6 movements, 3 of them of 2 other places. A group of 4 takes 12, 8 of them of 1 other place. The preview makes this plain: the number of others has its own line, with a warning sign, and the descriptions follow (`qa-group-rule-said-in-full-light-1280.png`).

**A movement that is already right, counted in "ficam de fora".** Before the rule it is counted, which is true, and the sentence right after says "3 movimentos deste grupo já estão nesta categoria": it does not frighten. After the rule it is not counted.

### 2. Amounts

1 500 random files, one column and two, 1 to 6 rows, both conventions mixed, whole thousands: 4 081 values read, each equal to its only possible reading of two decimals; 1 250 refused; **0 wrong**. In a spreadsheet, numbers and texts in the same column: right.

CSV with commas and without quotes: `-1,20` with a spare column, with or without a name, in one row or in all, thousands, debit and credit, amount in the middle: all refused with a reason. A description with a separator (`LOJA; 12;-5,00`) is refused in the four kinds of file tried. `-1.20,`, `"-1,20",` and `-1.20,20` with a real balance are still read.

| # | Type | Severity | Destination | Description |
|---|---|---|---|---|
| 8 | requirement | low | po | Three doubts are still settled without a word. (a) In a CSV with commas and whole euros, where other rows show an amount and a balance, `-1,234` is read as -1,00 with a balance of 234, and can also be 1 234 without a balance: a limit of the rule of SP-005 4c. (b) `1.500` is read as 1 500,00 when the only comma of the column is in `1,234`, although that value is refused. (c) `-2,500` is read as 2 500,00 when another row proves commas for the thousands, also if a third one says the contrary in a form that is not read (`1.234,56-`). None was seen in a real file, and all are in the preview |
| 9 | usability | low | po | The other side of the correction: a real CSV with commas, whole euros and a balance with cents (`-10,500.10`) is refused whole. The message gives the way out |

### 3. Rows left out, sheets, the owner's files

Preview and result have the same rows with the same reasons, in every file tried. The five real files: nothing is asked and nothing new appears.

### 4. Real files and update

Counts only; the folders were deleted and checked. The same with this version, with data made by `120b005` and by `7c70b3b`.

| Check | Result |
|---|---|
| Rows 45, 114, 120, 197, 67; left out | 0 |
| Movements, expected 465 | 465, each once; the same before and after the update |
| Groups, 164 out and 20 in, against the files to the cent | equal |
| Groups, lists, reports and evolution | 3 295 comparisons, all equal |
| Groups whose text leaves something out | **0 of 184** (6 before) |
| Groups whose text also takes others | 18 of 184; 8 of the 111 offered |
| Rules created and undone | 111: always the number shown, always back as before |
| Accounts behind; months without the checking account | 0; 0 |
| Imported again | 0 added |
| "Delete everything" | 0 left |

Invented data made by both versions, closed normally and by force: 32 answers compared, all equal; the next month enters without questions; the older version still opens the folder. 30 kills during an import, 7 with a journal: always the state before or after. **Nothing to do by hand.**

### 5. The guide (SP-005/TC-11)

**Met.** It says how to save as `.xlsx`, that a password has to be removed, that the movements must be on the first visible sheet, and that CSV is the format tried with real files. Every name of a button, list or message that it quotes exists in the program (compared with the texts of the product); section 4 was followed on the screen, from the first account to joining categories. The names that belong to Windows, to macOS and to GitHub were not verified.

### Tests proposed

- Business: the three doubts of finding 8, once decided.

### Not verified

- Firefox, Safari, Windows and macOS; in WebKit, what changed since the first look.
- Whether Excel itself writes such files and names its menus as the message does: the files with a password were made by LibreOffice.
- A real screen reader; a person who is not technical.

### Skipped or deviated

- A message was sent to the orchestrator during the work, with the names of three letters and the variations of the CSV, because the code was about to be closed.
- The two screenshots of the first look show what was corrected since.

### Only the user can do

- Before updating: close the program normally and copy the data folder.

VERDICT: APPROVED
