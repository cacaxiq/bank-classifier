# QA — cycle 07

## Scope

SP-007 version 8 (T-055, T-020, T-021), SP-011 version 7 (T-028, T-029, T-057, T-072), SP-018 version 1 (T-070, T-071) and SP-017 version 1 (T-065, T-066, T-067). T-068 and T-069 are not started and out of scope. The product was built in a copy of the working folder made at 09:20 UTC, with its own target folder, and used in Chromium on temporary data folders. The default data folder and other programs were not touched. `security.md` of this cycle was not read; there was no `review.md` yet.

At 09:39 UTC every file of `backend/`, `web/src`, `web/e2e` and `contracts/` in the working folder was still equal to the copy.

**Scope check.** Every item of the four specs, apart from T-068 and T-069, was found in the product or in a passing test. The additions of the front-end dev are judged below.

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 70 passed, Chromium only |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 36 passed |
| unit, web | `pnpm --dir web test` | 434 passed |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | 88 + 239 + 87 passed, 1 ignored on purpose, no failure |
| exploration | throw-away scripts driving the interface | below |

Lint, types, audit, coverage and secret scan were not repeated (`verify.md`).

## Acceptance criteria

"By hand" means by script on the running product, through the interface unless said otherwise, with invented data. The other evidence is a test that passed in the runs above.

| Criterion | Status | Evidence |
|---|---|---|
| S-002/AC-4 | met | by hand; real files |
| S-002/AC-5 | met | by hand: a renamed column is asked again and replaces the old mapping |
| SP-007/TC-1 | met | by hand: checking and card, each with its own |
| SP-007/TC-2 | met | by hand, header from line 13 to 11 and the columns in another order: read right |
| SP-007/TC-3 | met | `mapping.spec.ts` |
| SP-007/TC-4 | met | `mapping.spec.ts` |
| S-005/AC-1 | met | by hand, two of each type |
| S-005/AC-2 | met | by hand; see finding 2 for a tie |
| S-005/AC-3 | met | by hand |
| S-005/AC-4 | met | `sp011_counting.rs` with the figures of the story; same arithmetic by hand and on the real files |
| S-005/AC-5 | met | by hand |
| S-005/AC-6 | met | by hand, 500,00 between two accounts |
| S-005/AC-7 | met | by hand |
| S-005/AC-8 | met | by hand, once put in a spending category (finding 6) |
| S-005/AC-9 | met | by hand |
| SP-011/TC-1 | met | `sp011_counting.rs`; real files, bills in different months |
| SP-011/TC-2 | met | by hand for the card; the rest in `sp011_card.rs` |
| SP-011/TC-3 | met | by hand |
| SP-011/TC-4 | met | by hand |
| SP-011/TC-5 | met | `accounts.spec.ts`; the link and the account kept, by hand with the keyboard |
| SP-018/TC-1 | met | `rules.spec.ts`, both orders |
| SP-018/TC-2 | met | 3 000 walks in each order in the unit tests; 84 more by hand |
| SP-018/TC-3 | met | unit tests of the walk; walks by hand |
| SP-018/TC-4 | met | by hand: late, failed, and also a change of account |
| SP-018/TC-5 | met | by hand for an import deleted elsewhere; the rule in the unit tests |
| SP-018/TC-6 | met | by hand without a journal; with one in `sp018_store.rs` |
| SP-018/TC-7 | met | by hand, both halves |
| SP-017/TC-1 | met | `start.spec.ts` in Chromium; the command in `window.rs` |
| SP-017/TC-2 | met | by hand on Linux, which opens no page; the page in `sp017_window.rs` with the system simulated |
| SP-017/TC-3 | met | by hand on Linux; the wait for Enter with Windows simulated |
| SP-017/TC-4 | met for `SIGHUP` only | by hand; `ctrl_close` needs Windows |
| SP-017/TC-5 | met | by hand, captured and under `nohup`; the pipeline as published was not run here |
| SP-017/TC-6 | met | by hand, 20 starts; ports taken in the unit tests |
| SP-017/TC-7 to TC-12 | not verified | T-068 and T-069, not started, out of scope |

**SP-007: 6 of 6. SP-011: 14 of 14. SP-018: 7 of 7. SP-017: 6 of 12, one of them (TC-4) only for its Linux part; the other 6 are out of scope, so the spec cannot be accepted yet.** In Chromium only: the specs ask for three engines.

## The owner's real files

Four checking files and one of the card, once by script through the API and once through the interface without screenshots. Expected values were calculated from the files by a separate reader. Counts only. Both data folders were removed and checked.

| Check | Script | Interface |
|---|---|---|
| Rows in the files | 45, 114, 120, 197; card 67 | the same |
| Movements: checking, card | 398, 67 | 398, 67 |
| Each movement equal to the files, once | pass | pass |
| What is not counted is exactly the 18 bill lines (13 and 5) | pass | pass |
| Income, spending, balance and transfers: total and 12 months, for all, checking and card | 39 of 39 | 39 of 39 |
| Categories add up to the totals | pass | pass |
| Totals on the screen | — | pass |
| All five again | 0 added | not tried |
| What is asked | — | columns on the first file of each account; nothing on the others; sign proposed for the card; no confirmation |

**No failure.** Spending is the purchases of both sides, counted once. Of the 13 bills in the checking account, 5 have their pair on the card and 8 are from before the card file begins: the sentence about older payments is right for these files.

Sent to the wrong account, with these same files: the card in the checking account is stopped; a checking file in the card account is only told that "o formato mudou", and "Importar" is available (finding 1).

## Exploration

| Tried | Result |
|---|---|
| Card file in the card account | Sign proposed, "Saída" and "Entrada" right, nothing more asked |
| Card file in the checking account | Stopped, and the message says where it belongs |
| Checking file in the card account | **Not stopped**; every amount counted twice if it is in the checking account too (finding 1) |
| Sign box taken off | Stopped until confirmed. Confirmed on purpose, the wrong sign is remembered; the next file is stopped again (finding 4). Mapped again with the right sign, the movements enter a second time, because the amounts differ; nothing says so |
| Card file with as many credits as purchases | **Read the wrong way, nothing asked** (finding 2) |
| Refund | "Entrada"; goes to "Reembolsos" by a starting rule, so it is income until she puts it in the category of the purchase (finding 6) |
| Two cards, two bills | Totals right; the sentence about older payments is wrong for the second (finding 3) |
| Bill put by hand in a spending category | Counted, as the spec says |
| 84 random walks, both orders, all accounts and one, with rules, undoing, "Seguinte" and "Anterior" | No movement missed, never back to a page already seen. Three misses in the first 36 came from the script, which did not look at the screen before undoing a rule; corrected and run again with the same seed, none |
| Rule on page 1, undone on page 3 | "Seguinte" goes back to what was not seen, with the reason; "Anterior" right |
| Account changed on page 2; browser "back" | Starts at page 1; the account comes back |
| Start in a terminal | The texts of the spec; files `600`; no token in the log |
| Second start, in a terminal and captured | Code 2, the address, no file of the first changed. Another version: its own text |
| Terminal closed under the program | Ended in 1.1 s, session files gone, account still there at the next start; the open tab says that it stopped |
| `nohup` and `SIGHUP` | Stays alive |
| Whole journey by keyboard: two accounts, two files, filter, category | Possible; focus goes to each step |
| 320 and 1280 px, light and dark: "Movimentos", "Contas", "Histórico", "Importar" | No sideways scroll, axe reports nothing |

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | requirement, usability | medium | po, dev-backend, dev-frontend | A checking file imported into a card account is not noticed. SP-011 Behavior 2a says that a file sent to the wrong account is caught by the money-in confirmation; that is true only in the other direction. With the file already in the checking account, income and spending double (1 500 → 3 000 and 700 → 1 400 in the test). It is undone in "Histórico". With a remembered mapping she reads that the format changed, which does not make her think of the account. Proposal: say "Confirme se escolheu a conta certa" with that message; and, better, tell her when most rows of the file already exist in another account | Card account, file of the checking account, "Continuar", "Importar" (`qa-checking-file-in-card-account-light-1280`) |
| 2 | requirement | medium | po, dev-backend | In a card account, when purchases are not more than half of the rows (one purchase and the payment; or two purchases, the payment and a refund), the sign is not proposed and no confirmation is asked: purchases enter as income, total spending can be negative, and the wrong sign is remembered. "Saída" and "Entrada" are shown, but nothing draws attention. As the spec asks ("more than half"), so no criterion fails. Not the case of the owner's file. Proposal: in a card account with no clear majority, make her choose; or let the bill line, which the starting rules know, tell the sign | New card account, a file with one purchase and one payment (`qa-card-tie-read-as-income-light-1280`) |
| 3 | usability | medium | po, dev-frontend | The sentence about older payments states as a fact what was not checked: see "The sentence about older payments" | `qa-older-bills-nothing-missing-light-1280` |
| 4 | usability | low | dev-ux, dev-frontend | With a remembered mapping, the money-in message tells her to have "Neste ficheiro, os valores positivos são despesas" chosen, and that box is not on the screen: it is behind "Mapear de novo", which nothing says | Import a card file with the wrong sign, then another (`qa-warning-names-a-box-not-there-light-1280`) |
| 5 | usability | low | dev-frontend | After "Conta «Cartão» criada. Importe agora o extrato deste cartão", "Importar ficheiro" opens with "Escolha a conta". Bringing the new account already chosen saves a step and makes finding 1 less likely | Two accounts; create a card; "Importar ficheiro" |
| 6 | requirement | low | po | The refund of a purchase goes to "Reembolsos", which is income, by a starting rule: spending stays higher than what was spent until she corrects it, and nothing suggests it | Card file with "DEVOLUCAO …" negative |
| 7 | documentation | low | dev-ux | `ux/flows.md` still has the type of account as text in the first run and lacks "Contas" (noted by T-029). `errors.unexpected` still ends in "abra o novo endereço" (noted by T-067) | Read both |

None blocks: no criterion fails, what is shown before importing is right in each case, and 1 and 2 are undone by deleting the import.

## Judged as the owner

- **What was spent:** clear. One figure, with the purchases of both accounts.
- **Why the bill does not count:** clear. "Contar também o pagamento seria contá-las duas vezes" is the best sentence of the block, and "Não contabilizado" is on each row.
- **What is missing from the card:** half clear. She learns from which date the card has movements, not how many bills nor how much money is behind them. In real use that is the important part: 8 of 13 bills have no purchases in the totals, so spending of the older months is lower than what was spent.
- **What to do:** clear, "importe um extrato do cartão desse período". It does not say that the older months are incomplete.

### The sentence about older payments

**It misleads, in both directions.**

| Case | What it says | Truth |
|---|---|---|
| Card newer than the checking account, no older bill | "Os pagamentos mais antigos são de compras que ainda não importou" | There are none. The sentence never goes away |
| Two cards | One sentence for each, also when only the other card is chosen in the filter | The older bills were of the first card, whose purchases are all there |
| First bill in the card file, for purchases from before it | Nothing | The purchases are missing (480,00 paid, 57,90 of earlier purchases there) |

For the owner's files, with one card, it is true and useful, so it should stay and not be removed. Proposal: show it only when the checking account has a bill before the card begins, with the number and the sum ("8 pagamentos, no total de X, são anteriores…"); one sentence for all the cards, saying "podem ser" when there is more than one; and say that spending of those months is incomplete.

### The new texts that no spec gives

| Text | Judgement |
|---|---|
| "É dinheiro entre as suas contas, ou o pagamento do cartão…" | Keep |
| "As compras do cartão já contam, uma a uma…" | Keep. Not quite true while older bills have no purchases: the sentence that follows has to correct it |
| "Os movimentos de «…» começam em…" | Change, above |
| "Conta «…» criada." and what to do next | Keep; bring the account chosen (finding 5) |
| Hint of the type of account, and the sentence at the top of "Contas" | Keep: they prevent the most likely mistake |
| "Nestas linhas: N saídas e M entradas." | Keep |
| The sentence of the sign going away when the box is cleared (T-057) | Right |
| The short flow sending the mapping it shows (T-021) | Right: what she saw is what is imported |

The PO still has to confirm them.

## Would I tell the owner to load the card too?

**Yes.** With the real files every figure is right, on both sides, in every month. What to tell the owner:
1. Create an account "Cartão de crédito" and import the card file there. Before "Importar", check the account chosen: a checking file in the card account is not stopped.
2. In "Como vai ser lido", purchases must say "Saída".
3. The months before the card file begins show less spending than there was. Export older months of the card from the bank, if it gives them.
4. A mistake is undone in "Histórico". The files of the bank and a copy of the data folder should be kept.

I would fix findings 1 and 3 first: they are met in the first session. Until T-068 and T-069 are done the owner still has no file to download.

## Tests proposed

- Business and UI: a checking file in a card account, with and without a remembered mapping (after finding 1 is decided).
- Business: a card file with a tie, with only a payment, and with more credits than purchases (finding 2).
- UI: the sentence about older payments with no older bill, with two cards, and with the filter on one card (finding 3).
- UI: a remembered wrong sign, stopped and corrected; the same file does not end up there twice.
- UI: the refund of a purchase, from "Reembolsos" to the category of the purchase.
- UI: the account just created is chosen in "Importar".

## Not verified

- Firefox and WebKit: not installed here.
- Windows and macOS: the page opening by itself, the window closing, the wait for Enter, the permissions; a real phone; a real screen reader.
- SP-017/TC-7 to TC-12.
- A real refund, a real card file with negative purchases, a card of another bank.
- A person who is not technical: the opinion is of QA.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- `scripts/pipeline` was not run: it publishes to the default data folder.
- SP-007/TC-3 and TC-4 rest on the tests of the suite and were not repeated by hand.

## Only the user can do

- Export older months of the card from the bank and import them, to complete the older months.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.
- The PO's decisions on findings 1, 2, 3 and 6 can be left to the team.

## Verdict of the first look

Approved, for the copy made at 09:20 UTC. The final verdict is at the end of "Second look".

## Second look

A fresh copy of the staged tree of 10:08 UTC, built again, in Chromium on Linux, on temporary folders with invented data. At 10:23 UTC the product files were still the ones tested. Only the six points asked for were tested; the whole suites were not run again by QA: `verify.md` has them (445 Rust and 453 web tests).

### 1. The findings of the first look

| # | Result | What was seen |
|---|---|---|
| 1 | closed for a file that is already in the other account; a new gap is finding 8 | "Este ficheiro parece ser da conta «Ordem». 6 das 6 linhas…", with a confirmation. The account changed above and "Continuar": nothing new, nothing twice. The clearest of the new texts |
| 2 | closed | Five small or balanced card files: she has to choose "Despesas" or "Dinheiro recebido", nothing is chosen for her, and the text says how to find out. After choosing, the figures are right and the next file asks nothing |
| 3 | closed for one card; limits in finding 10 | No older bill: no sentence. Two older bills: "2 pagamentos do cartão, no total de 330,00 €…", with the reason and what to do |
| 4 | closed | The message now sends her to "Mapear de novo", which is there. Deleting the only import with the wrong sign also forgets it, and the right one is proposed again |
| 5 | closed | The new account is chosen when "Importar" opens |
| 6 | open, was not worked on | A refund is still income until corrected |
| 7 | part | The general error speaks of the double click. `ux/flows.md` still shows the type of account as text in the first run |

**Too many warnings? Not when she does the right thing:** none with the right account, also with the real files. In the wrong account there can be too many (finding 9). In each case the way forward is blocked by the warning that matters, except in point 2.

### 2. A checking file never imported before, sent to the card account

One sentence, in the blue box of the sign: "Neste ficheiro a maioria dos valores é negativa, como num extrato da conta à ordem. Confirme que é mesmo o extrato de «Cartão»…". "Importar" is available.

**Enough at that moment.** The sentence is true, names the account and says what to do; the totals stay right, because each movement is there once; and the import can be deleted. A confirmation would also stop cards whose purchases are negative.

**Not enough afterwards.** The harm comes with the next, correct step (finding 8): there the program names the wrong account as the right one, or says nothing.

### 3. "Seguinte" on a slow or failing connection

37 random walks on the screen, 260 and 1 200 movements, both orders, with rules; 6 readings in 10 late by 0.9 s, failed, or both.

- **No movement missed, as far as could be told.** Two walks reported 50 not seen. In the second, with every row drawn on the screen recorded, they were the first page, and all had been shown: the script had left it too quickly to count it. The first was not examined; the same 50 suggest the same cause.
- When a reading fails the page stays, with "Não foi possível concluir a operação. Tente de novo…", and "Seguinte" works again.
- When she is taken back, the reason is there. Blocking finding 1 of the review is not reproduced.

### 4. Closing and opening again at once

| Tried in a terminal | Result |
|---|---|
| Window closed, opened again 0 to 60 ms later, 15 times | Answers in 0.06 s, 15 of 15 |
| The same with a request half sent, 3 times | "Aguarde um momento…", then the normal text; answers in 5 s. No dead address |
| Opened three times at once after closing, 5 times | One runs, the others give its address |

### 5. A store of the previous version

Made by build 7be7f93 through its interface: 85 movements, two imports, a rule, two corrections by hand.

- Movements, categories, rules, imports and totals are the same with this version.
- The columns are asked for once, on the first file, because the previous version did not keep them; then nothing. The overlapping rows are skipped.
- A card can be added. The previous version still opens the store, with the same movements.

### 6. The five real files

Through the interface, without screenshots, in two orders, each on its own folder, both deleted and checked. Counts only.

| Check | Checking first | Card first, checking reversed |
|---|---|---|
| Warnings, confirmations or choices | 0 | 0 |
| Columns asked | first file of each account | first file of each account |
| Movements equal to the files | 398 and 67 | 398 and 67 |
| Income, spending and transfers, total and 12 months, all and each account | 39 of 39 | 39 of 39 |
| Older bills: 8, number and sum | pass | pass |

**Pass, and both orders give the same totals.**

### New findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 8 | usability, requirement | medium | po, dev-frontend, dev-backend | After a checking file entered the card account by mistake, the program does not help her out of it. (a) The same file sent to the right account: "Este ficheiro parece ser da conta «Cartão»… Se se enganou na conta, troque-a". It points to the wrong account; following it changes nothing, confirming counts everything twice, and what is right, deleting the earlier import, is not said. (b) A newer file that overlaps in less than half: nothing is said, and the overlap counts twice (220,00 instead of 160,00). Proposal: add "Se o engano foi na importação anterior, elimine-a primeiro no Histórico", with a link; and tell of any rows already in another account, without asking for a confirmation when they are few | Checking file into the card, "Importar"; then the same file, or one with 6 of 14 rows repeated, into the checking account |
| 9 | usability | low | dev-ux | A checking file already imported, sent to a card that has a mapping, shows four texts before the table: the format changed, "Indique de novo as colunas", the other account, and two about the sign. The first asks for the wrong thing. Proposal: when the file seems to be of another account, show only that | Both accounts with files; the checking file into the card |
| 10 | usability | low | po | The sentence about older bills goes away as soon as a second card account exists, even empty, and nothing then says that months are incomplete. A bill inside the card file that paid for earlier purchases is not told either | One card with older bills; create another card |

None blocks: 8 needs a mistake first, made past a sentence that warns of it, and deleting the import undoes it.

### May the owner load the card?

**Yes.** With the real files, each in its account, no warning appears and every figure is right. To tell the owner:
1. Create the account "Cartão de crédito", and check the account chosen before each "Importar".
2. If a file went to the wrong account, delete that import in "Histórico" **before** importing it in the right one, whatever the message says.
3. Months before the card file begins show less spending than there was; the program says how many bills and how much.

I would fix finding 8 next, starting with its sentence.

### Tests proposed

- UI: a checking file into the card, then into the right account: the message leads to "Histórico"; after deleting, each movement once.
- Business: a file that overlaps another account in less than half.
- UI: older bills with a second, empty card.
- UI: "Seguinte" with late and failed readings on more than 1 000 movements, in the browser.

### Not verified

- Firefox and WebKit; Windows and macOS, also for closing and opening again; a real phone; a real screen reader.
- SP-017/TC-7 to TC-12 (T-068 and T-069).
- The mapping that is not remembered because of an empty or repeated column name (blocking finding 2 of the review): not among the points asked for.
- A person who is not technical: the opinion is of QA.

### Skipped or deviated

- The whole suites were not run again. No test was added to the product.
- The store of the previous version has the rule and the corrections made through its API.
- No new screenshot. Those of the first look on findings 2, 3 and 4 show the earlier version.
- The verdict line of the first look became a sentence, so that this report has only one.

### Only the user can do

- Export older months of the card from the bank, to complete the older months.
- Install Firefox and WebKit where they are to be verified.

## Verdict

VERDICT: APPROVED
