# Review — cycle 04

Scope: SP-004 version 5, tasks T-047, T-012, T-013, T-048, T-014, T-049 and T-050. Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full verification was not repeated (`verify.md`: PASSED). Experiments ran on a copy of the staged files in a temporary folder, with invented data only.

## Blocking

None.

## Suggestions

1. **`backend/core/src/importing/duplicates.rs:21` (architect; SP-007): the same file read with another date column is added again in part, without notice.** The code follows Behavior 8, which compares the movement date; the gap is in the rule.
   - Confirmed: a file with "Data lançamento" and "Data valor", two purchases of 1,00 € and 2,00 €, the first with different dates. Imported with "Data lançamento": 2 added, spending 3,00 €. Imported again with "Data valor": 1 added, 1 skipped, spending 4,00 €.
   - The proposal is always the same column, so she must change it by hand. The result then says "1 movimento importado", which looks normal, and nothing undoes it before SP-014. The remembered mapping of SP-007 is the natural place for a notice when the date column differs from the last import of the account.
2. **`web/src/screens/import/ColumnsStep.tsx:133` (dev-frontend): the import sends `mostlyMoneyIn` as the confirmation, not `confirmed`.** Today the two are equal whenever the button can be pressed, so nothing gets through. But the interface tells the server "confirmed" because the file needs it, not because she ticked the box: if the `disabled` of the button is ever lost, the server's refusal (ADR 0016) no longer protects her.
   - Confirmed: sending `confirmed` instead keeps the 55 tests of the screens green.
3. **`backend/app/src/reporting/store.rs:43` (dev-backend): no test guards the last key of the order.** Movements of different files can have the same date and row number; `transaction_id` then decides, and it is what makes the pages stable.
   - Confirmed: with that key removed, every selected test still passes (the SP-004 business tests and the unit tests of the three contexts). A test with two files whose rows share date and row number, comparing pages of 1 with one page of all, states the rule; it may still pass by luck without the key, so check the order by id too.
4. **`web/src/screens/TransactionsScreen.tsx:29` (architect; no work now): pages by offset move when an import ends between two pages.**
   - Confirmed on the API: page 1 is M0, M1, M2; a newer movement is imported; page 2 is M2, M3, M4. M2 is seen twice. Going forward none is lost, because imports only add.
   - In the same tab the list is read again when the import ends, so it needs a second tab. Worth a thought when SP-014 deletes imports, because then a row can be missed.

## Checked, no finding

- **Duplicates.** A model test over HTTP: 25 random histories, two accounts each, up to five overlapping files of whole days per account, rows in any order, 171 sets with equal movements, 2 820 rows skipped. Every account ended with exactly the movements of the days covered, and added + skipped + rejected was always the number of rows. The lookup is limited to owner, account and the dates of the file, both ends included, and runs in the unit of work of the import, on the only connection. The one undecidable case is the one ADR 0012 records.
- **Rules.** Order by `sequence` only, sorted by the matcher itself; both sides normalized by the same function; an older rule of the other direction does not stand in the way; the winning rule and its category are stored together. An assignment that exists is kept.
- **Totals.** In the same 25 histories each category line, income, spending and balance equal the sums made by the test from the listed rows. Internal transfers are on neither side. `CountedAs::includes` is the only definition, used by the summary and by the filter.
- **Shares.** Largest remainder in 128-bit integers; exact 10 000 also with negative lines and with a negative side; zero total gives zeros, as declared.
- **Pages.** In those histories, pages of 1, 7 and 200 gave the same rows in the same order, none repeated or missing. Pressing "Seguinte" twice before the answer does not skip a page: the next offset comes from the page shown.
- **Money-in confirmation.** The server refuses after `no_readable_rows` and before the store; only the exact `true` confirms; a repeated part is refused. In the interface the box is cleared by a change of column, the step is discarded by a change of file or account, and the button waits for the reading of the current choice.
- **Late answers.** An answer to an earlier page or reading is dropped; a page that fails leaves the rows shown.
- **Security, at a glance.** Values reach SQL only as parameters; the text of the conditions is fixed. Both routes need the token; unknown and repeated parameters are refused; descriptions are rendered as text. Causes in the log are closed codes.
- **Design.** Matching, duplicates, money in and figures are pure functions of `core`; Reporting reads the read model and writes nothing. The one column it takes from `transactions` (`row_number`) is declared in T-013 and is the architect's to close with the next migration. No new dependency, no migration, no rule of one person or bank in the code.
- **Tests fail when the code is wrong.** Faults put in one at a time and caught: row order removed; duplicates looked up in any account; last day left out of the lookup; exactly half taken as mostly money in; newest rule first; confirmation inverted; skipped count zero; button enabled without the confirmation; confirmation not cleared. Not caught: suggestion 3. The unchanged copy passed.
- **Scope.** Every item of the seven tasks is there. What goes beyond the spec is declared in the delivery notes.

## Not verified

- Firefox and WebKit (not installed): the "three engines" of AC-10 are proved in one. macOS, Windows and a real screen reader, including whether the warning that appears after a change of column is spoken.
- The interface was not driven by me: QA was doing it at the same time. I read its code and tests, and ran the tests of the screens in the copy. The style sheet and the gallery were not reviewed.
- The real files: I did not open them. Their counts are those in T-012 and T-048.
- The times of Behavior 7 were not measured again; they are those in T-013 and T-050.
- `.develop/board` and the generated and lock files, as instructed.

## Skipped or deviated

- The full suites and the linter were not run in the repository, as instructed.

## Only the user can do

- None.

VERDICT: APPROVED
