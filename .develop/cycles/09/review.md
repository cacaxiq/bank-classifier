# Review — cycle 09

Scope: SP-020 version 2 (T-081, T-082, T-083), SP-008 version 9 (T-022, T-078, T-023, T-079) and SP-014 version 10 (T-064, T-035, T-036), with ADR 0020. T-084, the guide, comes later: SP-014 Behavior 8 and TC-5 are not judged here. Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full suites were not repeated (`verify.md`: PASSED). Experiments ran on a copy, with its own release program and invented data only, in `/tmp/claude-0/s/005623384351/scratchpad/review09.tgkN` (scripts in `exp/`).

| Spec | Result |
|---|---|
| SP-020 Months that look complete and are not | Approved |
| SP-008 Manage categories | Approved |
| SP-014 Delete an account or all data | **Rejected**: findings 1 and 2, both about the journal beside the store. Deleting an account and deleting everything are right |

## Blocking

1. **`backend/app/src/platform/store.rs:185` (`check_with_its_journal`) (dev-database): a backup put in the place of a damaged store, as the text of the refusal says, is changed by the journal of the damaged one, and the product starts without a word.** The journal is taken as belonging to the store when `quick_check` passes after it was undone. A backup of the same store often passes: its pages have the same places. SQLite then writes the pages of the later store over the backup.
   - **Confirmed with the real program** (`exp/chain2.py`), 3 of 3: 3 000 movements, a backup, two rules made afterwards, the program killed while it commits the deletion of the account, one page of the store damaged. The start is refused with `store_damaged`, rightly. The backup is put in its place: the product starts, and all 3 000 categories are those of the later store, given by two rules that do not exist (3 000 broken references). `integrity_check` says "ok".
   - **Without damage too** (`exp/real3.py`: the program is killed and then a backup is put back). 24 of 45 kills gave a mixed store: all 18 while an account or everything was being deleted, and 6 of 9 while an import was; none of 18 while a rule was changed or deleted. Movements added after the backup came back in it. Once, killed while the store was being rewritten after "delete everything", the backup put back had **0 movements**.
   - It is against "a damaged store is never changed by being opened", and it spoils what she has left. If she moved the backup and did not copy it, nothing is left.
   - Why the test passes: `sp014_store.rs`, "A backup of another time", uses a backup of **another store, of another size**. It needs one of the same store, taken earlier, with rules and movements added after it.
   - A way that fits what was measured: the first page in the journal has the change counter of the store it belongs to (bytes 24 to 27). In the 24 mixed cases it was never that of the backup, and it was that of the store before the cut in the 23 that were not cut during the rewriting. The store on the disk can be one ahead, when its first page was already written (how SQLite works, not measured). When it is not of this store, the journal goes, as it already does in the other case. A kill during the rewriting (`VACUUM`) needs its own test.
2. **`backend/app/src/platform/store.rs:158`, `create` (dev-database): with a journal left and the store taken away, the product never starts again.** The new store has its first page before it takes its name, so SQLite no longer throws the old journal away: it undoes it in the new store. `check_with_its_journal` is not called, because the store did not exist.
   - **Confirmed with the real program** (`exp/real.py`): killed while it deletes an import, store damaged and refused, the file moved away because she has no backup. Every start is refused with `store_damaged` and "Nada foi alterado", with a store that the program itself has just made and spoiled. The text gives no way out: only somebody who deletes `bank-classifier.sqlite-journal` by hand can start.
   - It is new: the program of cycle 08 starts in the same folder.
   - Where there is no store, the journal belongs to nothing: it has to go before the new store takes its name. A test with the real process, for both findings.

## Suggestions

3. **`web/src/screens/AccountsScreen.tsx:78`, `finish` (dev-frontend): the last account deleted from the start (`/`) loses the focus.** Confirmed in Chromium: from "Contas" it ends on the main region; from "/", where the address does not change, on the body of the page. The notes of T-036 say that it is on the main region. The same with and without `useTransitions={false}`. One call to `focusMain`.
4. **`web/src/screens/FirstRunScreen.tsx:15` (dev-frontend, small): "Todos os dados foram eliminados." is said again each time the page is loaded again,** until there is an account, because the browser keeps the state of the visit. Confirmed. It is true, only repeated.

## Checked, no finding

**SP-020**
- **The rule of ADR 0020** against an independent model over the HTTP API: 150 random sets of one to three checking accounts and none to two cards, stopped 0, 1, 6, 7, 8, 29, 49 to 51, 88 to 91, 120 and 200 days before, with bills 49 to 52 days after the card, some with their other side. The summary and the evolution, without a range and with four: 1 500 answers, 662 of them with an account behind, none different. With an account asked it is empty.
- No date of today is used anywhere in the rule: only the dates of the movements. What an unused card leaves goes at 90 days.
- One reading of the payments serves both notes, and the matching of SP-019 is the same. By reading, no figure is touched.
- **In the browser**, TC-1: June to August are cut, May is not, January to March are; income is whole. January to February alone are marked. With one account chosen there is no sentence. "Relatório" says it in July and not in April. TC-8: the ends of the table are those of "De" and "Até".
- The change of TC-9 (2 of 3 in place of 2 of 28) is right: the program never tells 2 of 28.

**SP-008**
- **Nothing lost.** Apart from the model of the team, which is a good one, 20 random histories of 150 movements with 12 changes of kind and name or deletions each: every movement, category and source as Behavior 2 and 3 say, income and spending added up apart, and the counts of the answer. None different.
- A deletion moves everything first and evaluates nothing; by hand stays by hand, except in "Por categorizar". A name is compared without its own category. The mark goes with the kind, in one place.
- `released_count` uses the same test as the change itself; `left_by_hand` looks at the rule as it was and as it is, by reading and by the tests.
- The numbers in both dialogs are read when they open, and nothing can be confirmed before.

**SP-014**
- **Delete everything:** one commit for the purge, the starting data and the mark that asks for the rewriting. 14 other bodies, an unknown member and a repeated one included, are `422`; another content type `415`; without the token `401`; another origin `403`. All kept the data. The word has to be exact, and Enter does nothing. Gone to another screen while it deletes, she is taken to the first run.
- **Delete an account:** 25 random histories of three accounts with overlapping files, payments between them, a category and a rule of her own and choices by hand. The other accounts, their imports, movements and summaries, the categories and the rules were equal before and after, and the number told was right.
- **Damaged store** without a journal, or put to the test before a backup comes: refused and byte for byte the same, by reading and by the tests.
- **The data folder:** only the default one, only a real folder, before the lock.

**`useTransitions={false}`**
- Compared with a program built without it. With it, "Mês anterior" pressed three times by keyboard goes three months back; without it, two (one try of each). After a link the focus is on the main region at once; without it, a moment later. Back, forward, a quick walk through the screens and the visits after a deletion are the same. No error in the console. The product has no other transition, no `Suspense` and no deferred value that counted on it.

**Design.** `datacontrol` owns no data and asks each context through a port. No migration, no new dependency, no name in the log by reading. Nothing of the owner or of a bank in the code. The tests changed (`sp018_store`, `migrations.rs`, those of SP-013 and SP-019) are those whose rule changed.

## Not verified, skipped, only the user

**Not verified:** Firefox, WebKit, Windows and macOS; a real screen reader; real files, which this review must not open; the times of the notes; the way proposed in finding 1, which was compared with the measured cases and not built.

**Skipped or deviated:** the full suites, the end-to-end tests and the gallery were not run, as asked. The gallery, the styles and the end-to-end files were not reviewed line by line, and the pictures of the evidence were not looked at. The guide is not there yet.

**Only the user can do:** none.

Verdict of the first look: rejected. The final one is at the end.

# Second look

Reviewed: only what changed since the first look, with SP-014 version 11, SP-008 version 10, SP-020 version 3, S-004 version 3 and ADR 0020. A new copy with its own release program, and one of version 120b005, in `/tmp/claude-0/s/005623384351/scratchpad/review09.tgkN` (`repo2`, `old`, scripts in `exp/`), invented data only. The full suites were not rerun (`verify.md`: PASSED). The guide (T-084) is not judged.

| Spec | Result |
|---|---|
| SP-020 Months that look complete and are not | Approved |
| SP-008 Manage categories | Approved. **Suggestion 5 is worth doing before she joins categories** |
| SP-014 Delete an account or all data | Approved. Findings 1 and 2 are closed |

No blocking finding. Suggestions 3 and 4 are closed, seen in Chromium: after the last account is deleted, from "/" too, the focus is on the main region, and the message is not said again when the page is loaded again.

## Suggestions

5. **`web/src/screens/categories/CategoryDeletion.tsx` and `backend/core/src/categorization/card_payments.rs` (architect, then dev-backend or dev-frontend): joining "Pagamento do cartão de crédito" into "Transferência entre contas próprias" makes every transfer a card payment.** The rules now go too, and the category of the card payments is the one the starting rules point at. So all that she sends to a savings account is told as a bill without purchases.
   - **Confirmed on the API** (`exp/join.py`): seven bills, all with their other side, and seven transfers of 500,00 €. Before: no note. After: "7 pagamentos do cartão (3 500,00 €)" whose purchases may be missing. In the program of the first look, where the rules were deleted, no note.
   - By reading, the same transfers can also keep a card "behind" after 90 days, and undo the rule of the replaced card, because they count as bills that no card matches.
   - Not blocking: no total changes, nothing is lost, and the rule of SP-019 Behavior 7 is followed to the letter. But these are the only two starting categories of that kind, so it is a natural pair to join, it is now what happens by default, and the dialog says nothing.
   - The least: say it in the dialog when the receiving category is an internal transfer. Better: with such a receiving category, count as card payments only the movements that those rules match.

## Checked

**1, the journal**
- **My experiments again, with the real program** (`exp/kill2.py`): 60 cuts at several moments, while an account, everything, an import, a rule or a category was being deleted, or two categories joined. Each cut was followed by five things, 300 starts: nothing touched, a backup from before other changes, the backup of the last stop, a damaged page, and no store. None wrong: the backup opened equal to itself 120 of 120; without a store it was a first start 60 of 60; the store alone came back as it was before the cut, whole. With a damaged page, 40 opened with the page mended by its own journal and 20 were refused, byte for byte the same.
- **Trying to break the rule** (`exp/tamper.py`), on a journal of 79 parts and a store half written. Refused with nothing changed: without page 1, page 1 with another number, a kept page changed, the last record or half of the journal missing, a master journal, text in its place, run 0 in both; and the store cut in half, to one page, to 50 bytes and to nothing. Another run, or a counter two ahead or one behind: the journal goes, and the store stays as it was. A byte changed where SQLite's own sum does not look is not seen, here or in SQLite.
- What the rule cannot tell, by reading: two copies used apart **by an older version** keep the same run number, and can reach the same count. It needs going back to the old version, on both, and a cut. Accepted.
- **A store of version 120b005**, the one the owner has (`exp/oldv.py`, `oldv2.py`):
  - Closed normally, without a journal: every table is the same, and so are the accounts, categories, rules, imports, movements and reports as the API tells them. Six bytes of the file change.
  - Cut before the store was written: 25 of 25 opened, with everything.
  - Cut with the store half written: 11 of 11 refused with `journal_uncertain`, byte for byte the same. Opened once with the old version and then with this one, as the text says: 11 of 11 whole. **Nothing is lost, but that person needs the old program:** it should not be thrown away before the new one has opened once. For the guide (infra, T-084).
- **The bytes written at each start do no harm.** They are the field that SQLite keeps for the application (68 to 71) and its own change counters, written by a normal commit with its journal, so a cut there is undone or ignored like any other. Version 120b005 opens the marked store, gives the same answers, writes in it and keeps the number; this version opens it again afterwards. What changes for her: the file has a new date at every start, also when nothing was done.
- Permissions are not changed through a link, by reading.

**2, `rules=move|delete`** (`exp/catmove.py`): 200 deletions in 25 random histories, with rules of three directions and choices by hand. Each movement, its category and source, each rule with its text, direction and age, and the three counts were as S-004/AC-5 says. None different. Without the parameter it is `move`; into "Por categorizar" the rules are deleted whatever is asked; four other values are `422`. In the dialog, the numbers, the list and the sentence follow the choice.

**3, `accounts_behind` and `months_before_card`** (`exp/behind2.py`): an independent model of version 3 over the HTTP API, 370 random sets of accounts, imports on one of three days, cards that begin 34 to 36 days before or after another stops, and parallel ones. 3 700 answers, 1 850 of them with `months_before_card`: none different. In the browser, a card replaced by another ten days later marks nothing.

**4, the screens.** The warning that a bill would count twice is there when the card payments go to a spending category. Everything deleted in one window: the other one goes to the first run when it opens "Relatório". "Regras" there shows the starting rules, which is what exists. By reading: the question that asks if everything is gone cannot call itself again, and a category or an account deleted elsewhere is said to be so. No error in the console.

## Not verified, skipped, only the user

**Not verified:** Firefox, WebKit, Windows and macOS; a real screen reader; real files; a cut of the power, only processes killed; a start with a full disk.

**Skipped or deviated:** the suites, the end-to-end tests and the gallery were not run, as asked, and their new cases were not reviewed line by line. The messages for a category or an account deleted in another window were read and not tried.

**Only the user can do:** none.

Verdict of the second look: approved. The final one is at the end.

# Third look: the place on the page

Reviewed: commit `3cab093` of the branch `fix-program`, only what it changes in `web/`. Two release programs, with the page of `25c5b09` and with that of the fix, were driven through the same steps with real clicks and keys, invented data only, in Chromium and in **the real WebKit for Linux** (WebKitGTK 2.52.6). Everything is in `/tmp/claude-0/s/005623384351/scratchpad/review09.tgkN` (`repo3b`, `repo3`; `exp/place.mjs`, `back2.mjs`, `imp2.mjs`, `rs.mjs`). The full suites were not rerun.

No blocking finding. **Approved.**

## Suggestions

6. **`web/src/components/focus.ts:16` (dev-frontend, one line, before the next version if it can be): `focusInSight` does not know what is hidden at the bottom.** It reads `scroll-padding-top` and not `scroll-padding-bottom`, which the style sheet has for the bar with "Importar" (6rem). The browser respected it; now what is under that bar is taken as in sight.
   - **Confirmed in Chromium, 1280 × 720:** the same rows are imported into another account after the file was read; she goes up almost to the top of the page and presses "Importar". The import is refused, and the focus goes to "Confirmo…", which stays wholly under the bar. In the program before, the page moved and the box was seen. WebKit shows it in both.
   - Rare: it needs that import from another window and a band of some 50 px. At 320 px it was not met in 22 positions, because there the warning pushes the page and the box is brought to the middle. But it is WCAG 2.4.11 (AA), and the reason for this function.
   - Compare `bottom` with the height less that padding, and one more line in the table of `focus.test.ts`.
7. **`web/src/components/Shell.tsx:48` (architect, dev-frontend, not urgent): "Going back, the browser gives her the place where she was" is not true of "Evolução".** The place is asked for before the figures have come, when the page is still short. In a window 1000 px wide or more it goes to the top, before and after this change, in both engines. **In a narrow one it is now worse:** at 320 × 640, left at 1740, it comes back to 336; before, to 1740. That was mostly luck, because the page stayed where the list was: left at 870, it came back to 1255. "Relatório" comes back lower down in Chromium, near where she was, and to 599 in WebKit when she was at 1400; the same before and after. To keep it for real, the place has to be kept with the visit and given back once the answer is there.

## What was asked

- **Correcting many in a row:** 14 corrections by keyboard, with the question about the rule closed each time, at 1280 and 320 px in Chromium and at 1280 in WebKit. The focus stays on the row, and it is at the same height of the window with the fix as without it.
- **Closing dialogs:** two rules and a deletion cancelled in the middle of the list, a category renamed twice, once from under the message, and one that changes table and comes back. The focus is on its button, whole and in sight, in every case. The defect of the category that was not followed did not appear in this WebKit without the fix either, so that part is proved by the test that takes the scrolling away, not by the engine.
- **"Seguinte":** three pages, always from the heading of the list, 24 px from the top.
- **Another screen** starts at its top. Before, in Chromium, "Categorias" opened at 1562 when "Regras" was at 3000, and the list behind "Evolução" at 779.
- **A window made narrower and wider:** in the real WebKit, before the fix, 8733 became 0 at the first change. With it, 8733 stays at 1000, 800 and 1280 px. The defect and its correction are both confirmed.
- **The frame as a grid** changes no measure: bar, main region, page and first panel are the same at 320, 639, 800, 1023, 1024 and 1280 px in three screens, and nothing overflows.
- **Keyboard and screen reader:** the focus goes to the same elements as before in every step: the main region in another screen, the heading of a list, the button of the row. Only the scrolling changed. What was heard was not tried.
- **Hidden at 320 px:** nothing was, among the things that took the focus in these steps, neither under the message at the top nor under the bar at the bottom.

## Tests

- None is weaker. Pasting in place of typing proves the same limit; 40 emoji and 40 accented letters still tell characters from units, and the name sent is now compared. `place.spec.ts` looks at the place itself, and not only at the focus.
- `test-setup.mjs` works: with it, the two tests of `ended-test.test.tsx` end as they should, and so do the 96 of the files run with them; without it, the second one runs out of time, taken by the first. It stops a test at its next event. One that only waits or asks goes on, which the comment says. No code of the product is touched.

## Not verified, skipped, only the user

**Not verified:** Safari on a Mac and Firefox; WebKit below 700 px, because its window could not be made to measure; a real screen reader.

**Skipped or deviated:** the suites, the end-to-end tests and the gallery were not run.

**Only the user can do:** none.

VERDICT: APPROVED
