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

VERDICT: REJECTED
