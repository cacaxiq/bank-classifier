# Review — cycle 05

Scope: SP-006 version 5 (T-052, T-018, T-019, T-053, T-054) and SP-015 version 3 (T-044, T-045, T-046). Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full verification was not repeated (`verify.md`: PASSED). Experiments ran on a copy of the staged files in a temporary folder, with invented data only.

## Blocking

None.

## Suggestions

1. **`backend/core/src/categorization/rule_text.rs:56` (architect; SP-006 Behavior 1a, before SP-009 uses it): the proposed text can name the operation instead of the place, or be a short word found inside others.** The code follows Behavior 1a to the letter; the gap is in the rule, which was checked on real rows for the movements it misses, not for the unrelated ones it catches. "The longest piece" is often the operation when the number after it has not exactly four digits.
   - Confirmed with the function: "PAGAMENTO DE SERVICOS 21234 EDP COMERCIAL" gives "PAGAMENTO DE SERVICOS"; "PAG SERV 20151 / 123456789 VODAFONE" gives "PAG SERV"; "TRF MB WAY 912345678 ANA" gives "TRF MB WAY"; "DEBITO DIRETO 0012345 NOS" gives "DEBITO DIRETO". The unit test has the same case ("TRANSFERENCIA 48211 LOJA" gives "TRANSFERENCIA").
   - Confirmed on the API: "COMPRA 4821 BAR 12" gives "BAR"; accepted as it comes, the rule took "BARBEARIA DO ZE" and "CALCADO BARCELOS".
   - Not blocking: it is what the spec asks, the text is editable, and the number of movements is shown before she confirms. But the dialog shows only a number, not which movements, and before SP-010 a rule cannot be changed or deleted. Worth deciding: leave out pieces that are only a known operation (as editable data, not code), prefer the piece after the number, and show a few of the matching descriptions in the preview.
   - The other end, a text that catches nothing else: "COMPRA 4821 BP 123" and "COMPRA 4821 CP" are proposed whole, because the name has fewer than three letters. Rare, and she can shorten it.
2. **`web/src/screens/TransactionsScreen.tsx:165` (dev-frontend): with two corrections waiting, the second dialog shows numbers from before the first rule.** The proposal is kept with the preview it came with, and the dialog asks for nothing when it opens.
   - Confirmed on the screen: two corrections sent together, the first rule created; the second dialog still says "2 passam para a categoria…" and asks for no preview. Confirmed on the API with four equal movements: the second proposal says 2, creating it changes 0 and 2 are held back.
   - Needs a second correction before the answer to the first arrives, milliseconds on this computer, and the message after creating is right. Asking for the preview again when a dialog had to wait closes it.
3. **`backend/app/src/platform/migrations.rs:175` (dev-database): the copy of the earlier update is removed before the new one is whole.**
   - Confirmed: with an earlier copy in place and no room for the new one, the start is refused with `migration_copy_failed`, the store is untouched, and the earlier copy is gone. By reading: a process killed while copying leaves a partial file under the good name until the next start of the newer version, and `infra.md` tells her to restore from that name.
   - The store itself is never at risk. Writing to another name and renaming at the end closes both.

## Checked, no finding

- **Precedence, preview, creation, next import.** A model test over HTTP, with the expected result calculated by the test: 40 random histories, 60 movements each in both directions, starting rules included, 240 corrections and 240 rules of the three directions. Every time: the preview changed nothing; `match_count`, `applies_count` and `held_back` (rules, order, counts) were those of the model; creation returned the same `held_back`, and `decided_count` equal to `applies_count`; `changed_count` was the number of rows whose category differed. The same descriptions imported afterwards got the same categories, and importing the first file again changed nothing. About 300 movements taken and 960 held back.
- **Set by hand.** In the same histories no rule and no import changed a corrected movement. Assignments are written in two ways: the import only fills what has none, and the re-evaluation leaves out `manual` before it evaluates. A correction with the category it already had also becomes `manual`.
- **One matcher.** The import, the preview and the creation use `RuleMatcher::deciding`; the search in SQL uses the same normalized text. Rule, sequence and re-evaluation are one unit of work on the only connection.
- **Proposed text.** In the 240 corrections it was always contained in its description, and its preview equalled the one of `/rules/preview`. Limits of TC-4 hold.
- **Update of the store.** The order is that of Behavior 1. Foreign keys are off before the transaction, checked after each migration, on again and read back on both ways out. My experiment: a store cut in the middle of a large change, half written and with its journal, then started with a migration pending: every row was there, and the copy held exactly the rows from before the cut. The tests compare every row of the tables that are not rebuilt, the counts of all, and the bytes after a failure. `cache_spill` off goes beyond the spec, is justified and is in architecture 4.2.
- **The corrected test, `sp015_store.rs` TC-5: not weakened.** Only the coverage profile of the limited process goes to `/dev/null`. It still requires exit code 2, an empty error output, one log line with that exact content, the same bytes, no partial copy, and a start that works afterwards. Comparing the error output as text only makes a failure readable. With the removal of the partial copy taken out, it fails.
- **Refusals.** The match has no `_`; texts equal the table; the path is in the terminal only. `clean_name` has every range of Behavior 4 and runs before the other rules. Nine digits replace twelve in the one place that reads amounts.
- **Screens, by reading.** Late previews are dropped; a failed correction goes back and opens nothing; a failed rule keeps the text; the uncategorized line is found by kind; one request for the list. Texts of a file or a rule are rendered as text.
- **Tests fail when the code is wrong.** Faults put in one at a time and all caught: re-evaluation touches what was set by hand; preview counts it; held-back order reversed; every written assignment counted as changed; last of equal pieces; minimum of one letter; no cut at 100; partial copy kept; failure to copy ignored; failure to copy given another cause.
- **Security, at a glance.** Values reach SQL only as parameters; every query has the owner or follows one that has; the three routes need the token; rule text travels in bodies only; the log has identifiers and counts.
- **Design and scope.** The policy and the breakdown are pure functions of `core`. No new dependency, no migration, nothing of one person or bank in the code. What goes beyond the specs is declared in the delivery notes. `flows.md` has the select that waits for Enter; the "Rolling back" text is in `infra.md`.

## Not verified

- Firefox and WebKit (not installed): the "three engines" are proved in one. macOS, Windows, a real screen reader, a real power cut.
- The interface was not driven by me: I read its code and tests, and ran one experiment on the screen in jsdom. Of the evidence I looked at one image. The style sheet was only skimmed.
- The real files: not opened. How often suggestion 1 happens in them is not known.
- The times of TC-5 of SP-006 and the 160 kills of T-044 were not repeated; they are those of the delivery notes.
- `.develop/board` and the generated and lock files, as instructed.

## Skipped or deviated

- The full suites and the linter were not run, as instructed.

## Only the user can do

- None.

## Second look

Only the fixes made after the first verdict, compared with the tree reviewed above; SP-006 is now version 6 and SP-015 version 4. `verify.md` was rerun by the orchestrator and passes. Same method: a copy, invented data.

**Blocking:** none. Suggestions 1, 2 and 3 above are closed, with what is left of 1 below.

**New suggestion**

4. **`backend/core/src/categorization/rule_text.rs:94` (dev-backend, or the architect if the code is what is wanted): step 1 of Behavior 1a is not followed when a short number comes before the long one.** The spec says that the first number *with four or more digits* ends the operation. The code looks at the first number only and, when it has fewer than four, considers the whole description.
   - Confirmed on the API: "COMPRA 3D SECURE 4821 ZARA PORTO" proposes "COMPRA", and the preview says that three unrelated purchases would change. By the spec it is "ZARA PORTO", which is also what the code gave before this fix. In the same way "PAGAMENTO 2A VIA 20151 EDP COMERCIAL" gives "PAGAMENTO" and "DEBITO 1X 0012345 OPERADORA" gives "DEBITO".
   - Not blocking: every example and criterion of the spec is met, the harm is the one the spec accepts for "PAG SERV 12 VODAFONE", and the dialog now names the movements before she confirms. But such a rule cannot be undone before SP-010, so it is worth closing soon: look for the first number that has four digits, with a test for this case.

5. **`.develop/architecture.md:442` (architect): the contract there does not have the additions of version 6** (`examples`, the optional `category_id` of the preview, `rule_proposal` absent for "Por categorizar"). `contracts/openapi.yaml` and the code have them.

**Checked, no finding**

- **Proposed text.** Every example of version 6 gives the stated text. 400 000 odd descriptions (accents apart from their letter, ligatures, other digits, invisible characters, emoji, control characters, up to 150 pieces): no panic, never empty for a description that is not, at most 100 characters, always contained in the description, also when normalized.
- **Examples and counts.** The model test again, on the new code: 240 rules, 230 proposals. `examples` were always the descriptions, with the counts and in the order, of the movements whose category then changed; 15 previews had more than five to choose from. `applies_count` was always equal to `changed_count`. Set by hand, precedence and the next import hold as before.
- **"Por categorizar".** Refused by the creation and by the preview, 240 times each, with nothing changed; a correction to it is saved as `manual` and brings no proposal. Found by kind, not by name. A text of signs only is refused in both places and in the dialog, with its own sentence.
- **Safety copy.** It takes its name only when whole and on the disk. The earlier copy survives a copy cut short and a place that cannot be written. A leftover `.partial` is removed at the next start, with or without something to update; one that cannot be removed stops only an update, never an ordinary start. Three faults put in and caught: leftover not removed, failed partial kept, written straight to the final name.
- **Character ranges.** U+1BCA0 to U+1BCA3 and U+1D173 to U+1D17A are removed, both ends tested.
- **Screens.** An offer that waited loses its old numbers, shows that it is reading, and asks at once; with that taken out, its test fails. "E mais M." is what changes less what is shown. The new sentences are those of Behavior 6 and of S-003/AC-10 as revised. The 95 tests of the screens pass in the copy.

**Not verified:** the counts on the owner's real files in Behavior 1a (files not opened); the new dialog in a real browser and its styles; a power cut between the rename and the update.

**Skipped or deviated:** the full suites were not rerun, as instructed; the tests of the parts changed were.

**Only the user can do:** none.

VERDICT: APPROVED
