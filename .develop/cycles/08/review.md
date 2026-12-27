# Review — cycle 08

Scope: SP-019 version 2 (T-073, T-074, T-075, T-076), SP-012 version 6 (T-030, T-031, T-032, T-077) and SP-013 version 7 (T-033, T-034, T-080). Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full suites were not repeated (`verify.md`: PASSED). Experiments ran on a copy, with its own release program and invented data only, in `/tmp/claude-0/s/005623384351/scratchpad/review08.mOpn` (scripts in `exp/`).

| Spec | Result |
|---|---|
| SP-019 Corrections after the card | Approved. Suggestion 1 is a gap of the spec that she can meet |
| SP-012 Monthly report | Approved. Suggestions 2 and 3 |
| SP-013 Evolution over time | Approved. Suggestions 4 and 5 |

No blocking finding.

## Suggestions

1. **`web/src/screens/import/Confirmation.tsx`, `OtherAccountNote`, with `mostRows` in `messages/pt-PT.ts` (architect for the text of SP-019 Behavior 3, then dev-frontend): "A maior parte delas entrou com o ficheiro…" is said when it is not true.** The import named is the one with most rows, which is not always more than half.
   - **Confirmed in the browser:** twelve monthly files imported into «Poupança», then the file of the whole year sent to «Ordem». The warning says "A maior parte delas entrou com o ficheiro «mes-12.csv»": it brought 6 of the 72 rows. The number of rows found is not said, nor that there are other imports, and "elimine-a primeiro" speaks of one. She deletes it, comes back, and meets the same sentence with «mes-11.csv».
   - Not blocking: the code follows the spec to the letter, the import named is a right one to delete, each return names the next, and nothing is stored without her tick.
   - Worth doing before daily use. The answer already has the numbers: "{k} das {n} linhas entraram com «…»; as outras vieram de outras importações desta conta", and say that each is to be deleted.
2. **`web/src/format/index.ts`, `formatShares` (dev-backend and dev-frontend, the architect decides where): a very small share reads "0%" and not "<1%".** SP-012 Behavior 5 says "a share above zero that gets 0 is written <1%". The rule looks at the basis points, which are already 0 below 0,005%. **Confirmed in the browser:** 25 000,00 € and 1,00 € in one month give "100%" and "0%", beside a total of 1,00 €. The sum is still 100. It needs a side 20 000 times the line, so it is rare in a month and less so in "Resumo", which has every year. `categoryLines` has the total and could tell.
3. **`backend/core/src/reporting/groups.rs:31` (`group_key`) (po and architect, before SP-009): when only the operation is left without the digits, different places become one.** **Confirmed on the API:** "MBWAY 912000001" and "MBWAY 912000002" are one group, "MBWAY"; two "PAG SERV entity/reference" of different entities are "PAG SERV /". The other way, "COMPRA 05/03 ZARA" and "COMPRA ZARA" are two, because the bar stays. This is the rule of S-006 and SP-012 as written, and the figure still equals its list; but "Onde gastou mais" can show as one place what is several people or companies. How often it happens depends on the real descriptions, which this review must not open.
4. **`web/src/screens/EvolutionScreen.tsx:36` (`tooMany`) (dev-frontend): an address with only `from`, more than 60 months before the last month with data, ends in a failure that "Tentar de novo" cannot solve.** **Confirmed in jsdom** with `?from=2010-01`, the `422` being the answer the real program gave to that range: the general error and no controls. With both ends the address is ignored, as the notes of T-034 say. No link of the product makes such an address.
5. **`web/src/screens/evolution/range.ts:12` (`monthOf`) (dev-frontend): a year before 1000 loses its zeros.** A row dated 01-02-0202 is imported; "De" and "Até" then have 21 889 options, the last with the value `202-02`, which is no month. It needs a wrong date in a bank file. Padding the year is one word; whether such a date should be imported at all is for the architect.

## Checked, no finding

- **Every figure against its list and against an independent model** (Python, over the HTTP API, files imported as she does, categories then changed by hand): 12 random histories of two checking accounts and a card, with refunds, internal transfers, uncategorized on both sides, months without data, first and last days, and 29 February. For all the accounts and each one, for each month, a range and everything: income, spending, difference, fixed and other, each category, uncategorized, the ten groups, with sum and number of movements. 23 318 comparisons, none different. Order and ties of the groups included.
- **Shares.** Basis points add up to 10 000 in every side of those histories, with lines below zero. 20 000 random sides through `formatShares`: always 100, with "<1%" as 0.
- **Evolution.** In the same histories each point equals the summary of its month; range, gaps at zero, dates covered, category, change and basis points as calculated apart. Ranges: 60 months accepted and 61 refused; the first and the last year that can be written; one end outside the data. The last day of the month, leap years included, is right by reading and by the unit test.
- **Card payments.** 100 random cases, 500 questions: one to three cards, one empty, one never registered, two checking accounts, with a month, a range and an account asked. With different amounts, number, sum and whether the card is named are those of the model in all; the evolution tells the same as the summary; silent without a card that has movements. With all bills of one amount, one case in about forty told 23 where the best matching gives 22: it is the matching that existed, which the spec keeps.
- **A file in another account.** The limits of Behavior 1, by reading and by the tests of the team. The import named has the most rows and is the newest on a tie. The confirmation is kept by the identifier of the import, is not sent when the last reading found another one, and goes to "Mapear de novo" only when it was given.
- **Chart.** 50 000 random scales: zero always there, lines equally apart, whole cents, three or four when nothing is below zero. In the browser, the heights of twelve known months are in proportion to their amounts, in the columns (the outline is drawn inside) and in the strip, with one scale for both.
- **What was accepted before.** `walk.ts` changes only in the type of its key. 300 random walks in lists of a figure without a category, of 400 and 1 300 movements, whose rows leave by corrections: nothing missed. The sorting that was made faster in `walk.test.ts` gives the same order, by reading. The matching of card payments did not change. The tests replaced (`sp011_other_account`, `sp011_older_bills`, "QA 1") are those whose rule SP-019 changed; the two split into cases keep them.
- **Design.** Reporting receives identifiers from Categorization through a port and reads no rule. The group key never leaves the server. The evolution uses the calculation of the summary. No new dependency, no migration, no free text in an address. Nothing of the owner or of a bank in the code.
- **Outside the spec, told in the notes and accepted:** the dashed line where the card begins, the sentence about refunds, "Voltar ao relatório" when a group is gone.

## Not verified, skipped, only the user

**Not verified:** Firefox and WebKit; a real screen reader; print; real files, which this review must not open; how often suggestion 3 happens in them.

**Skipped or deviated:** the full suites, the end-to-end tests and the gallery were not run, as asked. Of the end-to-end files, `mapping` and `behind-figure` were read, `reports` and `year` were not reviewed line by line, nor were the gallery and the styles; three of the pictures of the evidence were looked at. Suggestions 4 and 5 were not tried in a real browser.

**Only the user can do:** none.

Verdict of the first look: approved. The final one is at the end.

# Second look

Reviewed: only what changed since the first look, with SP-019 version 3 and SP-013 version 8. A new copy with its own release program, in `/tmp/claude-0/s/005623384351/scratchpad/review08.mOpn` (`repo2`, `target2`, scripts in `exp/`), invented data only. The full suites were not rerun (`verify.md`: PASSED).

| Spec | Result |
|---|---|
| SP-019 Corrections after the card | Approved. Suggestion 1 is closed |
| SP-012 Monthly report | Approved. Suggestion 2 is closed; 3 stays for SP-009 |
| SP-013 Evolution over time | Approved as version 8 is written. Suggestions 4 and 5 are closed; **6 is a gap of the spec, to be decided before daily use** |

No blocking finding.

## Suggestions

6. **`web/src/screens/evolution/partial.ts` (`cutEnds`, `partialMonths`) (architect, then dev-frontend): months without everything are still shown as whole in three cases.** Version 8 asks only for the months before a card that begins inside the range and for the month that is not over, and those are right. But once some months are marked, the others are taken for complete.
   - **The card ends before the checking account.** Confirmed in the browser: checking from January to 31 August, card from 20 March to 30 May. January and February are marked; June, July and August are drawn full, with no word beside them and no note above. It is what she gets each time she imports the checking account and forgets the card, and spending seems to fall. `Account.last_movement_date` was added to the contract and nothing uses it. An account of any kind that begins later or ends earlier than another is the same case.
   - **The range ends before the card begins.** Confirmed: January to February, of the same data, is not marked, and the default range marks the same two months.
   - **The month in which the card begins** has "cartão desde 20/03" beside it, and is drawn as whole, though 19 days are missing. For one account, a first movement on the 20th draws the month as incomplete.
   - The other way round, the last month is called "Mês incompleto" whenever its last movement is not on its last day, also when the month is long over ("até 28/03"). The sentence above says "pode não estar completo"; the legend should say the same.
7. **`web/src/screens/evolution/range.ts` (`monthsToChoose`) (dev-frontend): with a gap of more than 60 months, "De" shows a month that is not the one in use.** Confirmed in jsdom, one movement in January 1990 and the last four months with data: the table goes from April 2025 to March 2026, and "De" says "março de 2026", because April 2025 is not among its five options. It needs a wrong date that is still accepted, or more than five years without a file. Adding the ends of the range shown to the options closes it.

## Checked

- **1, incomplete months.** Right as version 8 says: one card and several, a card that begins in the first month or outside the range, first and last month only at the ends of the data, the last day of February in leap years, no card, and the filter: the checking account alone is not marked for the card, the card alone has only its own ends. With an income category followed, only missing days count. Except suggestion 6.
- **2, dates of an account, `import_count`, absurd dates.** By reading and by the tests of the team: 1989-12-31 and one year and a day are refused, 1990-01-01 and one year are accepted, and from 29 February the limit is 1 March. The preview and the import use the same rule and the same clock. `import_count` counts only imports that hold a row found, and the text agrees with it.
- **2, the instant of an import.** 540 steps at the speed of the machine, two accounts, three layouts, imports with and without a mapping and deletions in any order, against a model: the mapping was there exactly when an import since the one that brought it was, and the history of each account was always in the order of the imports. It is not "always later than the last one": only an import that brings another mapping is, by one second. With two accounts the common history can be out of order by those seconds (up to 12 ahead of the clock in this test, with several imports in a second); by hand it is a second or two, and nothing is undone wrongly. A clock set back by more than a minute behaves as before.
- **3, second clicks.** In Chromium, with real mouse events 120 ms apart: "Mês anterior" three times goes three months back; "Mês anterior" and then "Mês seguinte" both count; a second click on a list reaches it; "Seguinte" three times ends on page 2, **the same as in the program before this change**, because the list goes to its top and the button is no longer under the mouse. What was pressed there by accident before is now ignored. The keyboard is never ignored. By reading: a click is lost only at the same place, inside the time of a double click, when the control or its name changed. In choosing categories a dialog comes between, so a row that takes the place of another is not lost in normal use.
- **4, tests for Safari and Firefox.** None lost what it proves. `slowImport` holds the request instead of the answer and still counts one. `row.firstChild` in `year.spec.ts` leaves out the notes, which `reports.spec.ts` compares in full. The favicon is the only visit left out of the planted worker. Two are a little looser: in `correction.spec.ts` the letters after Escape are typed again until they work, in every engine, so a first key lost would not be seen (keep the retry to the Mac branch); and the choice with the list open is not made with keys on a Mac or in WebKit, which the test says. The 60 seconds to start are for the machine and prove nothing about the product.
- **5, `ulimit`.** The probe gives 512 in `dash` and 1024 in `bash`, and both cut a file at exactly the bytes asked, for the two sizes in use. Any other unit stops the test and says so. `sp015_tc11` is stricter than before: the store has to be cut at or before the place.
- **Also changed:** shares are not shown when more was given back than spent; "Voltar à evolução" keeps range, account and category; the amount uncategorized beside a category is that of its side and leads to its list.

## Not verified, skipped, only the user

**Not verified:** Firefox, WebKit, Windows and macOS, so neither the focus in Safari nor the clicks there; `sh` of macOS; a real screen reader; real files.

**Skipped or deviated:** the suites, the end-to-end tests and the gallery were not run, as asked; the new styles and samples of the gallery were not reviewed.

**Only the user can do:** none.

VERDICT: APPROVED
