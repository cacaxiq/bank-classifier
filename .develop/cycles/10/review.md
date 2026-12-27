# Review — cycle 10

Scope: SP-021, SP-009, SP-005 and SP-022 with their twelve tasks, the guide, `README.md`, `infra.md`, the workflow and `scripts/`. The tree moved during the review, so it was read in three states: as delivered (19:00 UTC), with the corrections of QA and security (20:19), and with the correction of finding 1 below (20:28, the state this verdict is about). The suites ran on copies, on Linux, in Chromium, with invented data; the five real files only through `real_samples`.

| Spec | Result |
|---|---|
| SP-021 Last corrections | Approved |
| SP-009 Groups | Approved, after finding 1 was corrected |
| SP-005 Excel and other formats | Approved |
| SP-022 The last gate (T-090, T-091) | Approved |

## Blocking

1. **Corrected, seen.** `backend/core/src/reporting/group_text.rs`, `rule_text` (dev-backend): with texts in as few other movements, the longer one won, so a group proposed the city or the way of paying. `COMPRA 1234 FNAC 3 COIMBRA` gave `COIMBRA`, also with two such movements and other shops in the store; SP-006 gave `FNAC`. The preview had nothing to show, and the rule, older than the next ones, would have taken every later shop of that city in silence. It was not in the first delivery: it came with the correction of QA 1 and 2.
   - Now the first name after the operation is proposed, even when what follows it is in fewer others. The cases are in the unit test, and `sp009_model.rs` imports later months with other shops of the same cities and requires that no rule from a group takes them.
   - **Known limit, accepted:** without a number of four digits and with no other place in the store, nothing tells an operation from a shop, and the longer part is proposed (`CAFE 12 LISBOA` alone gives `LISBOA`). It ends with the second place, and the text can be edited.

Nothing else is blocking.

## Suggestions

2. **`.develop/specs/SP-006-…md`, Behavior 1a, and `SP-009-…md`, Behavior 2 (architect):** SP-006 still says that a group proposes the text "in the fewest others", which is the rule of finding 1 and no longer the code. The sentence also stands between "In this order:" and its list. SP-009 says that `rule_text` is the one of SP-006. Before the commit: words only.
3. **Comma file with decimals without quotes (`backend/core/src/importing/row.rs`, dev-backend; for "Next").** `Data,Descrição,Montante,Nota` with the row `05-03-2026,CAFE,-1,20` is read as -1,00 € in every row, without a warning: the cents fall in the empty last column. Seen on the program. SP-005 Behavior 4c accepts it, and only the preview shows it. Without that spare column, or with debit and credit, the rows are refused. A warning is possible when every amount is whole and the next column has one or two digits in every row.
4. **Tests that do not see a fault put in on purpose (dev-frontend, dev-backend).** The code is right in all of them.
   - `web/src/screens/groups/reading.ts`, `readMovements`: without `counted_as` nothing fails. A place with one movement in an internal transfer would list it under a total that leaves it out.
   - `web/src/screens/import/ColumnsStep.tsx`, `chooseHeader`: without `setSign(start.sign)` nothing fails. The sign chosen for the first header would be sent with another one.
   - `reading.ts`, `wholeGroup`: with the direction always `out` nothing fails; no test makes a rule from a group of "Entradas" on the screen.
   - `ColumnsStep.tsx`, `read`: without clearing `rejected_row_count` nothing fails.
   - `backend/core/src/categorization/left_out.rs`: a movement sent back by hand to "Por categorizar" is not in the test of what stays out.
5. **`backend/app/tests/business/sp009_model.rs`, last line (dev-backend):** the least number of times each case must be seen went from 15 to 5 for all the counters, only because the new one is small. A limit of its own for it keeps the others as strict as they were.
6. **`.develop/cycles/10/verify.md` (orchestrator):** it says `FAILED` (secret scan) and is older than the corrections. The scan passes now; the whole of `verify` has to run again on the final tree.

## What was checked

**Amounts, signs, dates, rows**
- Read and tried on the program: `;`, tab and `,`; quoted commas; `-1.234,56`, `-1,234.56`, `1,234` alone; signs at the end, parentheses and a typographic minus (refused); debits negative and positive; zero beside a value; two-digit years; a repeated header; a file without header; a line of opening balance above the movements. Except for suggestion 3, what is not read is refused with a reason.
- `-1,234.56`: thousands only when one value can be nothing else. When the column proves both conventions, a value with two readings is refused. No value was found that is read in a wrong way.
- Excel: 18 formats of numbers and dates, those of Portuguese accounting included, go to the right side in calamine. The same five movements in `.xlsx` and then in CSV: 5 added, then 0 added and 5 skipped.
- The rows left out in the preview are made by the function of the import. Of the sheets, only visible ones with content are counted.
- Real files, counts only: 45, 114, 120, 197 and 67 rows, 0 rejected, every pair of balances right in the four that have them.

**Groups and totals**
- Groups, summary, evolution and lists come from one filter (`counted`), and the models compare them movement by movement. On the real files every group equals its list, and the 465 movements that exist are each in one month. All 184 groups are now taken whole by their rule; 18 rules also take something of another place, and the dialog says so.
- A rule made from a group takes only what has no category: what an older rule decides or a person chose stays, and `group_left_out_count` counts it before and after.

**The warning of a missing statement:** the proof at 14, 15 and 16 days, the day of the last movement, two cards and a replaced one. A payment to a card that was never imported counts as a proof for the one that is there; the spec accepts it.

**Place and focus:** `place.ts` holds the page only after going back, until she acts or one second passes with nothing on its way; a new screen starts at the top. "Grupos" returns to the row by its link, and to the place by the browser.

**Contract:** the generated document equals the file, the types are generated from it, no parameter is free text. **Dead code:** none found; no `allow(dead_code)` is left. **Unix only:** `sp021_link.rs`, with its reason; the form of a Windows path has a unit test.

**Tests changed:** none of the older ones is weaker, except suggestion 5. `Dia;Texto;Quantia` became `Data;…` because of Behavior 5b, and "Crédito" became "Entradas" where a debit column alone is now refused. The fixture test became stricter. `planted-worker.spec.ts` may open the page again, but what it proves is the same.

**Guide and README**
- Every name of a screen, button and message was looked for in `pt-PT.ts`, in the starting data and in the texts of the window: all are there. Names of Windows and macOS were not verifiable here.
- What it says of the program is true, and it promises nothing that is missing. It says that only CSV was tried with real files. A person can follow section 4 without guessing: each thing that can look wrong has its line in the table.

**Workflow**
- 144 end-to-end tests in each engine, 432 in the three together: the split loses none. Chromium and Firefox run on the three machines and WebKit on the two Macs, as before, all on `por-testar` after its SHA-256 is compared.
- The six steps with suites were taken from the file and run with a stand-in: each fails when its suite fails; the measured one also when a target is not met or nothing was measured. A step out of time fails the job, `deliver` needs the job, and its condition has no `always()`: no failure reaches the delivery.
- The limits of the steps add up to more than the 54 minutes of the job. A slow machine would stop the delivery, not let a fault through.

## Broken on purpose

- Backend, first delivery: 28 faults, 28 found.
- Backend, corrections: 11 faults, 10 found (the other is in suggestion 4). The new text of a group was not broken again by this review after its correction.
- Interface, first delivery: 16 faults against the interface suite and the related end-to-end tests, 14 found.
- Interface, corrections: 8 faults, 5 found by the interface suite. Of the other three, two are in suggestion 4; the third, the message about other sheets with remembered columns, has an end-to-end test, not run against that fault.

## Suites

| Run | State | Result |
|---|---|---|
| Rust | first delivery | 694 passed, 0 failed, 2 ignored |
| Rust | final | 709 passed, 1 failed, 2 ignored. The one, `sp017_tc5_captured_output_is_as_before`, failed because this review had started the run under `nohup`, whose ignored signal the test is about; the 15 tests of `sp017_window`, run without it, passed three times |
| Format, clippy, types, lint | final | clean |
| `criteria-check`, `workflow-test` | 20:19 | 86 of 86; 87 passed |
| Interface | first delivery; 20:19 | 713 passed; 726 passed; in both 1 expected to fail |
| End to end, Chromium | first delivery; 20:19 | 144 passed; 148 passed |
| End to end, nine files about groups, rules, import and place | final | 78 passed |
| Measured | 20:19 | 10 passed, 17 targets met |

## Not verified, skipped, only the user

**Not verified:** Firefox, WebKit, Windows and macOS; the workflow on GitHub; a real screen reader; an Excel file of a real bank; the names of the buttons of Windows, macOS and Excel.

**Skipped or deviated:** the limits against crafted spreadsheets (C27) were read and their tests ran, but no new hostile file was made: security did that. The whole end-to-end and measured suites were not repeated after the correction of finding 1, which touches only the text proposed.

**Only the user can do:** none.

# Last difference

Reviewed at 21:06 UTC: everything that changed since the tree of 20:28. **No blocking finding.** Suggestions 3, 4 and 5 are closed, and so is what suggestion 2 said of the text; the sentences left are in 7.

**Can a wrong amount still pass?** Not in the cases of suggestion 3: `-1,20` and `-1,234.56` cut by a comma are left out with their reason, in files of one row or of many, with one amount column or two, and also when only one row is cut. What still passes, tried on the function:
- A comma file in which another row proves that the next column is one of numbers, always filled: `-7,1005` clears `-1,20`, read as -1,00 € with 20 beside it. The rows then say that these are two values; accepted.
- `LOJA;12;-5,00` among rows that all have a balance gives +12,00 €. In a true cut the balance is there too, the row is too wide and is refused, so this needs a row without its balance. Accepted.

**Is a true amount refused too easily?** Only in uncommon files, and always told before importing, with the row:
- A comma file with whole amounts and small balances: `-50,950.00` and `-100,850.00` are both left out. One row such as `-10,1005.00` clears them all. The message says how to save the file.
- **Not in the spec:** a file that leaves out its empty last cells and has the balance in a few rows only. `-5,00;95,00` is left out when the others are `-20,00` and `-7,00`, although it has its cents and the separator is `;`. With the empty cells written nothing is refused.
- The real files: 45, 114, 120, 197 and 67 rows, 0 refused, every pair of balances right in the four that have them.

**The proposed text.** `FNAC` stays; three letters are never proposed alone; all 184 real groups are taken whole by their rule. Two limits, neither blocking, both seen in the preview or editable there:
- One other place with a long number after the same beginning makes it an operation: with `LIDL 1234 PORTO` in the store, `LIDL 77 LISBOA` proposes `LISBOA`. Before this difference it gave `LIDL`. It needs a shop with numbers of both lengths; for the first of the two, SP-006 always gave the city.
- An operation in few other places is taken for a shop: `COMPRA 77 LOJA AZUL` with one `COMPRA 1 TALHO` among five other places proposes `COMPRA`. The model counts it, 2 at most in its 80 stores.

**Do the specs say what the code does?** In the main, yes. Suggestion 7, words only (architect):
- SP-005 4c still has "Not caught, and accepted: a moved row in a file whose rows leave out their empty last cells", right before the text that no longer accepts it. The rule for `LOJA; 12;-5,00` is only an example there: it looks at an amount further on in a row longer than the others, in most of which there is none, with any separator and also when the amount has its cents. The limit of the few balances, above, is missing. That a comma is the only separator of the first rule is not said.
- SP-006 1a: "or before a name" is not so. `LOJA CENTRAL 12 LISBOA` with `LOJA CENTRAL PORTO` in the store gives `LOJA CENTRAL`; what the code does is to doubt the beginning when the name after the number has three letters and another place has the same beginning. The three-letter name goes with the words around it when all the group has them (`GAP 3 COIMBRA`), and only otherwise the whole description. The operation that is in few places is not among the limits. The new block stands between "In this order:" and its list.

**The message of a group** counts apart what is already in the category, before and after, and what could not be counted does not turn the rule into a failure.

**Broken on purpose:** the four faults of the interface that were not seen before, and one new, are now each found (5 of 5). The movement sent back by hand has its test in `sp009_groups.rs`. The minimum of the model is 15 again, with a limit of its own for the new counters.

**Suites on this tree:** Rust 718 passed, 0 failed, 2 ignored; interface 731 passed, 1 expected to fail; end to end in Chromium 148 passed; `criteria-check` 86 of 86; format, clippy, types and lint clean.

**Not verified:** as above; the measured suite was not repeated here. · **Skipped or deviated:** none. · **Only the user can do:** none.

VERDICT: APPROVED
