# Review — cycle 06

Scope: SP-010 version 5 (T-058, T-026, T-060, T-027, T-061, T-062) and SP-016 version 1 (T-059, T-056, T-063). Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full verification was not repeated (`verify.md`: PASSED). Experiments ran on a copy of the staged files in a temporary folder, with invented data only.

## Blocking

1. **`web/src/screens/TransactionsScreen.tsx:226` (dev-frontend; the rule itself, architect): in the list of what is uncategorized, going on with "Seguinte" after a change of her own can skip movements, and nothing says so.** SP-006 Behavior 7, which SP-010 keeps, says "nothing is skipped by going on to the next page". It was true of a list by date. With "Mais repetidos primeiro", which this cycle makes the first choice, it is not.
   - **a. Without any race, with one correction.** A set that loses a movement goes after the sets that are now larger, and rows of a later page pass to a page already seen. Confirmed with the API and with the screen (jsdom): three places with 60 movements each, page 2 open, the first row corrected, the rule declined. Page 2 is read again and stays page 2, as written; then "Seguinte" to the end. Ten movements (BBB 41 to 50) were on no page she saw. `total_count` is 179 on both pages, so the check of SP-016 Behavior 5 sees nothing. The same steps by date lose none; the correction on page 1 loses none.
     - When it happens: more than 50 uncategorized movements of one place and direction, and a correction from page 2 on. By reading, not tried: a rule that takes more than 50 movements from the pages before the one shown does the same in both orders.
   - **b. Before the page is read again, in any order.** Line 226 leaves the comparison out while the page shown is from before her change (`outdated`). SP-016 Behavior 5 has no such exception: the total differs from the one of the page shown, so the list starts again. Confirmed on the screen: 120 movements, one corrected and a rule taking ten more, "Seguinte" pressed before the new reading arrives, or after it failed: page 2 starts at movement 62, 51 to 61 were never shown, no message. The time to press is short when the reading succeeds (tenths of a second); after a failed one it lasts until the next.
     - No test needs the exception: with it taken out, the 138 tests of the screens pass.
   - No data is lost: the movements stay in the list and she finds them by starting again. It is blocking because the behavior is written, the loss is silent, and it is in the list she is meant to work through.
   - What would close it: for **b**, compare always. For **a**, the architect decides and writes the rule; for example, in this order, once something changed since the first page, "Seguinte" from a later page starts again from the first and says why (the message then cannot say that the list changed "entretanto" elsewhere). A test for each.

## Suggestions

2. **`web/src/screens/RulesScreen.tsx:171` (dev-frontend): "Neste momento decide N movimentos." is the number of when the list was read.** Confirmed on the screen: the count changed after the list was read, as an import or a correction in another window does, and the question still shows the old one. The sentence is an addition to the spec, and the message after deleting is right. Read the rule again when the question opens, or do not say "neste momento".
3. **`backend/app/src/categorization/store.rs:167` (dev-backend): a rule text stored by cycle 05 that is too short without its invisible characters makes a change of only the category or direction answer `500`.** Confirmed on the API with "ㅤㅤㅤ" and with "a", U+200B, "b": the `CHECK` on `normalized_text` refuses it and nothing changes. The screen always sends the text, so by reading she gets `rule_text_too_short` instead, and can delete the rule. Validating the resulting text in `ChangeRule` gives the same answer to both.
4. **`web/src/screens/HistoryScreen.test.tsx:28` and `sp016_imports.rs` (dev-frontend, dev-backend): no test tells `transaction_count` from `added_count`.** With one put in the place of the other, in the confirmation or in the query of the history, everything passes. Today they are always equal, so the number shown is right; the first spec that removes a single movement would make it wrong unnoticed. One sample with different numbers on each side is enough.

## Checked, no finding

- **Rules against a model.** Over HTTP, with the expected result calculated by the test: 12 random histories of 70 steps, with imports, deletions of imports, corrections, movements given back (26), rules created, changed (172) and deleted (125), three directions. After every step the category, source and rule of every movement were those of the model, and so were `changed_count`, `decided_count` (told and listed), `held_back` with its order, and the order of the rules. Nothing set by hand moved. A deleted rule gave each movement to the oldest that matches, or to "Por categorizar".
- **Preview of a change.** In the same histories it changed nothing, and `applies_count` and `held_back` were those of the change that followed. The form asks for it with `rule_id` when it opens; with that taken out, its test fails.
- **Deleting an import.** In the same histories: the number in the history was the number removed, the movements left were exactly those of the other imports, no assignment without its movement, `foreign_key_check` empty. The team's own test compares every row of every table. Deletion and rule changes are one unit of work on the only connection; foreign keys and `secure_delete` are on for it.
- **The number in the confirmation of an import** is right at that moment: only deleting the import changes it, and then the answer is `404` with its own message.
- **Pages of "most repeated first" while nothing changes.** Every movement once, pages of 7, at 14 points of each history. The order is total: sets by size, text and direction, and inside a set the order by date with its ties.
- **"Por categorizar".** Stored as `default`, not evaluated at that moment, taken by a later rule that matches; an older `manual` without a category is open to rules. No mark and no "Criar regra" on the screen, whatever the source.
- **Undo.** `404` counts as done, another failure keeps the rule and says so, the list and the summary are read again.
- **Invisible characters.** Removed before counting, in the text, the proposal and `normalize`; a stored text of only such characters matches nothing.
- **Tests fail when the code is wrong.** Caught, one at a time: newer rules holding a change back; the order without its base order; the owner left out of the deletion; no `rule_id` in the preview; the undo that tells nobody. Not caught: those of 1b and 4.
- **Tests changed on purpose** (`sp006_rules.rs`, `rule_text.rs`, `correction.spec.ts`, the sentence of the import): each follows a new criterion and is declared. None is weaker.
- **Security, at a glance.** Values reach SQL as parameters; the owner is in every query or follows one that has it; the new routes need the token; no text in an address; the log has identifiers and counts; names are rendered as text, isolated in direction.
- **Design and scope.** The order and the re-evaluation are pure functions of `core`. No dependency, no migration, nothing of one person in the code. Additions to the specs are declared in the delivery notes and wait for the PO.

## Not verified

- Firefox and WebKit (not installed), macOS, Windows, a real screen reader.
- Finding 1 in a real browser: the screen was run in jsdom over answers made by the test, and the API apart. How often 1a happens in the owner's files: not opened.
- Of the evidence I looked at two images. The style sheet and the gallery were only skimmed.
- The times in the delivery notes were not repeated.
- `.develop/board` and the generated and lock files, as instructed.

## Skipped or deviated

- The full suites and the linter were not run, as instructed; the tests of the parts changed were, in the copy.

## Only the user can do

- None.

First verdict: REJECTED (finding 1). The one that counts is at the end of "Second look".

## Second look

Only what changed since the tree reviewed above; SP-010 is now version 6 and SP-016 version 2. `verify.md` was rerun by the orchestrator and passes. Same method: a copy, invented data.

**Blocking:** none. Finding 1 and suggestions 2, 3 and 4 are closed.

**New suggestions**

5. **`web/src/screens/TransactionsScreen.tsx:294` (dev-frontend): "Seguinte" pressed after choosing another order, before the list arrives or after it failed, opens page 2 of the new order.** Confirmed on the screen: 180 movements, "Mais recentes primeiro" chosen, the reading late or failed, "Seguinte": "Página 2 de 4", no message, and the first page of that order was never shown. SP-010 Behavior 9 says that a change of order starts at the first page. By reading, the same with another category.
   - Not blocking: it needs a press within the time of one reading, or after a visible failure with its own "Tentar de novo"; the page number is in sight, and "Anterior" leads to page 1. While the page shown is not of the order and category asked for, "Seguinte" should read the first page.
6. **`web/src/screens/transactions/walk.ts:130` (dev-frontend): by date, after a rule is accepted from page 2 on, the list starts again almost always for nothing.** Walks calculated with the module, rules only: 1 160 of 1 270 restarts with large places, and all 1 583 with small ones, would have skipped nothing. The first half of the condition is true when movements she has *seen* pass to an earlier page. Keeping only the second half (none of those shown is on the page any more), the team's own test passes with 3 000 histories instead of 60, in both orders.
   - By the most repeated, a restart is rarely for nothing: with corrections only, 60 of 1 834 from page 1 and 490 of 3 297 in all. But where places are small, a page with a correction usually costs one more press: the rows stay in place, so the one that would fill the free line is not shown. For the architect to know, not a defect.
   - SP-010 version 6 says that this happens after any correction that changed the list. The code, rightly, does not do it for single corrections by date. The sentence should follow the code.

**Checked, no finding**

- **1, paging.** The case of 1a (three places of 60, corrected on several pages) and that of 1b start again at the first page and say why. My own walks: 6 000 histories, both orders, large and small places, with corrections, rules, undoing, changes from another window, "Seguinte" and "Anterior", readings that were late or failed: no movement still in the list was missed at the end of a walk. A change in another window after the last page was read cannot be known by the screen, and is not counted. With the restart after a change of hers taken out, a test now fails.
- **2, the store rewritten once.** On the real program, with a store of 27 MB made by the version before (50 000 movements, five imports of the same second, free pages), comparing every row of every table, the order of the imports, `integrity_check` and `foreign_key_check`:
  - 120 kills during the first start, 82 of them with a journal left: every row there after the next start, with this version or the one before.
  - No room, at six limits of file size: where the rewrite did not fit, the store was as before, the program worked, one `store_unavailable` warning was logged, and the next start with room did it.
  - Five more instances started during the rewrite: all refused with `already_running` (code 2) before touching the store.
  - The version before opens the store afterwards. A second start changes no byte. The rewrite took under 0.2 s.
  - `cache_spill` off keeps a large change in memory until the commit. The size of a file is limited, so this is bounded.
- **3, the older rule.** `422 rule_text_too_short` for the category, the direction and `{}`, nothing changed; with a new text it is changed, and it can be deleted. A text long enough loses its invisible characters.
- **4, imports of the same second.** The later one first, also after deleting the newest or one in the middle, and after the rewrite. The order rests on `rowid`; architecture 4.2 tells a future migration to keep it.
- **5, messages.** Rule and category named; "Regra criada antes" after a later correction. "Devolver o movimento" sends only that movement to the uncategorized category; a failure keeps the button and the second press works; a movement already gone is said to be gone. The number in the deletion of a rule is read when the question opens, and until then it cannot be confirmed. "Deixam de ser decididos" appears only when the numbers prove it. Faults put in for each of these are caught.
- **Rules.** The model test of the first look passes on the new code, three times.
- **6, browser tests.** The scan has the same rules; the two options only leave out frames, of which there are none, and the list of what passed. Two new tests show it failing. Every view, dialog and width of the gallery is still scanned, now in 24 groups. The text "Regra criada" became "criada" in several places; the whole sentence is required in others. Every test that changes data has its own program and folder, and the shared one is only read. In the copy, Chromium: 120 passed with every test twice at the same time, 20 passed as a part alone with one worker, gallery 36 passed.

**Not verified:** Firefox, WebKit, macOS, Windows; a real power cut (a killed process is not one); a disk really full (a limit of file size stands for it); 5 in a real browser.

**Skipped or deviated:** the full suites were not rerun as such; the tests of the parts changed were. The first verdict line was reworded so that the gate reads one only.

**Only the user can do:** none.

VERDICT: APPROVED
