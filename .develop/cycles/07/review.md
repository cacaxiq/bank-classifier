# Review — cycle 07

Scope: SP-007 version 8 (T-055, T-020, T-021), SP-011 version 7 (T-028, T-029, T-057, T-072), SP-018 version 1 (T-070, T-071) and SP-017 version 1 without T-068 and T-069, which are not started. Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full verification was not repeated (`verify.md`: PASSED). Experiments ran on a copy of the staged files in `/tmp/tmp.FvIVp5bhHL`, with invented data only.

| Spec | Result |
|---|---|
| SP-007 Remembered mapping | **Sent back**: finding 2 |
| SP-011 Credit card | No blocking finding of its own. Its version 7 says that it goes back when SP-007 does |
| SP-018 Corrections before daily use | **Sent back**: finding 1. Behavior 4 and 5 (T-070) are right |
| SP-017 A program to open | Approved for T-065, T-066 and T-067. The spec stays open until T-068 and T-069 |

## Blocking

1. **`web/src/screens/transactions/walk.ts:214` (`goOn`, with `readLongAgain` at 173) (dev-frontend): in a list of more than 1 000 movements, "Seguinte" after a change skips movements in silence when the page was not read again.** SP-018 Behavior 1 says that such a list goes to the first page, with the reason, when something could be missed. It is finding 1b of cycle 06 again, for long lists.
   - Why: `goOn` reads the place shown again and takes `now.offset + 50` as the next one. The rows that moved up into the page just read were never on the screen (`asNow` rightly does not count them as met), and the next page begins after them. `missed` looks only at the first row.
   - **Confirmed on the screen** (jsdom, 1 200 uncategorized, "Mais recentes primeiro"), with the new reading late and with it failed. One correction: the next page begins at movement 52, and 51 was never shown. A rule that takes 30 more: it begins at 82, and 52 to 81 were never shown. No message says so. With the reading done, nothing is missed.
   - **Confirmed with the module**, 400 random walks in each case, lists of more than 1 000 from beginning to end:

     | Order | Never late | 1 reading in 6 late | 1 in 3 late |
     |---|---|---|---|
     | Newest first: walks that missed something | 0 | 222 | 321 |
     | Most repeated first | 0 | 43 | 81 |

   - The test of the team passes over it: `walk.test.ts`, "by date: a correction goes on" (`late`), expects `offset: 150`, which is the place that skips one. It compares the offset, not the movements. TC-2 has late readings, but its lists have at most 720 movements.
   - No data is lost, and up to 1 000 movements the walk is right.
   - What would close it: after a change, in a long list, go on only from rows that were shown (for example, begin at the first row of the page just read that she has not met), or start again with the reason. Extend the walks of TC-2 to more than 1 000.

2. **`backend/core/src/importing/table.rs:92` (`fit_mapping`) (the rule, architect; the code, dev-backend): a remembered mapping is applied to a file whose columns moved, when a mapped name is not unique text of the header.** The fit compares the names the product gives to columns. `Coluna 3` is a position, `Valor (2)` is an order, and `Valor` is the first of several. After a change of layout they name another column, `layout_changed` is false, and the short flow is offered.
   - **Confirmed on the API**, a card with positive amounts as spending, second file imported as remembered. All answered `201`, with `layout_changed` and `mostly_money_in` false:

     | Remembered from | Next file | Stored |
     |---|---|---|
     | `Data;Descrição;;Saldo`, amount `Coluna 3` | `Data;Descrição;;Tipo;`, amount now in the last column (12,00) | -988,00, the balance |
     | `Data;Descrição;Valor` | `Data;Descrição;Valor;Moeda;Valor`, a foreign amount first (1 000,00; 6,10 €) | -1 000,00 |
     | `Data;Descrição;Valor;Valor`, amount `Valor (2)` | one more `Valor` before it (999,00; 6,10 €) | -999,00 |

   - The code follows the letter of SP-003 ("a mapping names a column by this text") and SP-007 Behavior 2, and its unit test asks for it (`["a (2)", "Coluna 3", "b"]`). It fails the goal of SP-007, "a file whose layout changed is noticed". On a card the confirmation does not help, because a balance or a foreign amount is positive too. The only defence is that she notices the figures in "Como vai ser lido".
   - It is blocking because wrong amounts are stored with nothing asked. **How likely:** the names in the owner's real exports are described as distinct, so those files are not affected; it needs a bank with an empty or repeated header text.
   - What would close it, without a migration: the mapping fits only when each mapped name is the text of exactly one column of that header; otherwise the columns are asked for. A file that always has such names is then mapped each time. The message "O formato do ficheiro mudou" would not be true for it, so the architect decides the text.

## Suggestions

3. **`backend/core/src/importing/statement_file.rs:209` (`propose`) (architect, then dev-backend and dev-frontend): when the layout of a card changes, the sign she had chosen is dropped without a word.** Confirmed: remembered "positive is spending"; the next file has another column name, one purchase of 12,00 and one payment of -45,10. A tie proposes false, as SP-011 says: the purchase is shown as money in, and `mostly_money_in` is false, so nothing is asked. A first card file with as many payments and refunds as purchases does the same. She sees "Entrada" beside it, and no sentence. Worth doing: on a tie keep the remembered sign, and say so when the proposal differs from it.
4. **`backend/app/src/platform/window.rs:128` (`opened_again`) (dev-backend): opened again while the first is still stopping, the program leads to an address that no longer answers.** Confirmed in a terminal, with a request half sent when the window closed: for up to 5 seconds (3 on Windows) the port is closed but the session files are there, and the second start shows the address of the first. On Windows and macOS, by reading, it would open a dead page and say "já está aberto". Without a request in progress the stop is immediate and the second start is a normal one. Removing `session.address` as the stop begins would give the text without an address.
5. **`web/src/messages/pt-PT.ts`, `errors.unexpected` (architect, dev-frontend):** it still ends in "abra o novo endereço", as T-067 noticed. It no longer fits what Behavior 11 tells her on the other two screens.

## Checked, no finding

- **Sign.** The choice is applied in one place, for the preview and the import, and the confirmation is judged after it. The interface sends the mapping whose reading is on the screen, and "Importar" waits for the reading of the current choice. A bank that turns its signs round is stopped by the confirmation, unless the file is balanced. The sentence of the proposal goes away when the box is cleared.
- **The mapping sent in the short flow** (deviation of T-021): right, because she imports what she saw.
- **Counting once.** 60 random histories against totals calculated by the test: purchases, 181 refunds put in a spending category, salaries, bills booked a month apart on the other side; 34 with one side only. Income, spending and internal transfers were equal for each account, for all, and for each of three months. Each file sent a second time, as remembered, added nothing.
- **The cut of the store.** I wrote every smaller number of pages into the header of a store of 1 697 pages, and of one of the earlier kind with free pages (1 678), some with bytes after the end: 3 373 headers, and no file was ever cut below its last page. By reading: the size is asked for after the journal is undone and again under the write lock; the file is opened without truncating; a store that is not longer is not written.
- **The copy before a migration** goes before the import, and an import that does not exist does not touch it.
- **Paging up to 1 000.** Going on starts at the first movement not met, and what was read but not shown is not counted as met. Another account, category or order starts the list.
- **The program in a window**, in a real terminal on Linux: a second start leaves every file as it was and ends with code 2; another version is told apart; closing the window ends it at once, without session files, with `app_stopped` in the log. Twelve windows closed 0 to 130 ms after the start left no session file. The address with the token is in no argument.
- **Dependencies and contract.** No new dependency and no migration. Nothing of the owner or of a bank is in the code.

## Not verified, skipped, only the user

**Not verified:** Windows and macOS (closing the window, Explorer, `open`, the cut with the store open); Firefox and WebKit; a power cut; real files, which this review must not open; finding 1 in a real browser (jsdom only).

**Skipped or deviated:** the full suites were not rerun, as asked. T-068 and T-069 are out of scope. Of the end-to-end tests, `card-month` and `mapping` were read, none was run. The gallery, the styles and the other end-to-end files were not reviewed. The tests of the copy ran with the `node_modules` of the repository, so the cache of vitest inside it (`web/node_modules/.vitest-cache`, ignored by git) got new entries; no other file of the repository changed but this report.

**Only the user can do:** none.

Verdict of the first look: rejected. The final one is at the end.

# Second look

Reviewed: only what changed since the first look, with SP-007 version 9 and SP-011 version 8. Experiments ran on a new copy of the staged files, in `/tmp/tmp.pF6Tw3e8uG`, with invented data. The full suites were not rerun (`verify.md`: PASSED).

| Spec | Result |
|---|---|
| SP-007 Remembered mapping | Approved. Finding 2 is closed |
| SP-011 Credit card | Approved. Finding 3 is closed; suggestions 6 to 8 are new |
| SP-018 Corrections before daily use | Approved. Finding 1 is closed |
| SP-017 A program to open | T-065, T-066 and T-067 approved. **The spec is not accepted in this commit**: T-068 and T-069 wait for the owner |

No blocking finding.

## Suggestions

6. **`web/src/screens/import/ColumnsStep.tsx`, `choose` (dev-frontend): in a checking account, another amount column clears "os valores positivos são despesas" and nothing says so.** Confirmed in jsdom, with the box ticked by the remembered mapping and by hand: after the change it is clear, and there is no sentence. In a card a sentence appears, or she is asked. It is not blocking: she has just changed the column, the box and "Saída"/"Entrada" are in sight, and a file that becomes mostly money in asks for the confirmation. Keep her choice, or say that it changed.
7. **`backend/core/src/reporting/card_payments.rs:43` (`only_card`) (architect, dev-backend): the bills of a card that was never registered are told as those of the one that is.** Confirmed: one card account, three older bills of it, and a second card paid from the same checking account. The answer is 6 payments and 510,06 €, where the right one is 3. The purchases are missing all the same, but the sentence names the wrong card and an older statement of it will not make it go away. There is a sign of the doubt: bills after the first day of the card that nothing on it answers. Being silent then would follow the rule of the spec.
8. **`backend/core/src/importing/elsewhere.rs:81` (`count_there`), for the architect to know:** two false alarms, both answered with one tick. A file of one row that is the same fee on the same day in two accounts; and a short file in which most rows are transfers between own accounts, in both directions and with the same text. The miss is the one the rule accepts: a file with 4 of 10 rows in the other account is not noticed, one with 6 of 10 is.

## Checked

- **1, paging.** 7 196 walks that ended, in lists of more than 1 000, both orders, with corrections, rules, undone rules, readings late from never to always, turns that fail and are pressed again, and up to one turn in three "Anterior" while there were changes to make: no movement was missed. The same kind of walk missed some in up to 321 of 400 before.
- **2, mapping.** 1 500 random pairs of headers, with repeated, empty, generated, almost equal and invisible-character names, columns put in and moved: 816 mappings remembered, 399 reused. Every reuse read the only column with exactly the text chosen, and the amount stored was the one of that column. The others answered `layout_changed` or `mapping_required`. A header whose names are distinct but whose meaning changed cannot be told by names; the first rows show it.
  - Forgetting: with the last import that used it, the mapping goes. One exception, harmless: two imports of the same second with different mappings, the later one deleted, keep the later mapping until the other import is deleted too.
- **3, sign.** Proposed with 5 amounts and 3 in 4 on one side; otherwise nothing is chosen, nothing is read and the import is refused (`sign_required`). A proposal contrary to the remembered sign is said when the layout changed. Except suggestion 6.
- **5, `older_card_payments`.** 300 random cases with nine monthly bills, different amounts and always the same amount, the card booked 2 to 13 days before: number and sum were those of the model in all. By reading, and by the tests of the team: silent with two cards and with a card without movements.
- **6, second start and log.** With a request half sent when the window closed, the session files go at once, the second start says "Aguarde um momento…" and then starts on its own port. One that is running is still told apart, and so is another version. 1.5 million refused requests in a minute: no file of the log passed 5 MB, there are two, and both are owner-only.
- **7, kill tests.** They prove what they proved, and now at a fixed place. With the journal off, and with it in memory, all four fail; with the settings of C13 undone, the three that kill fail. What they no longer meet by chance, a kill after the journal is gone, is built by `sp018_tc6`.

## Not verified, skipped, only the user

**Not verified:** Windows and macOS, Firefox and WebKit, a power cut, real files, and the changed screens in a real browser (jsdom only).

**Skipped or deviated:** the full suites and the end-to-end tests were not run. The changes in `e2e/`, the gallery and the styles were not reviewed.

**Only the user can do:** for SP-017, the yes to the first push, which T-068 and T-069 wait for.

VERDICT: APPROVED
