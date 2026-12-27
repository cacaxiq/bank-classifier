# QA — cycle 04

## Scope

SP-004 version 5, tasks T-047, T-012, T-013, T-048, T-014, T-049, T-050. The product was built in a copy of the working folder and used in Chromium on temporary data folders. The default data folder and other programs were not touched. `review.md` appeared during the work and was not read.

**Scope check.** Every item of the scope and of Behavior 1 to 10 was found in the product or in a passing test. The deviations declared in the tasks were read; none removes something a criterion asks for.

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 33 passed, Chromium only |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 8 passed |
| unit, web | `pnpm --dir web test` | 297 passed |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | 233 passed (115 unit, 118 business), 1 ignored on purpose |
| exploration | throw-away scripts driving the interface | below |

Lint, types, audit, coverage and secret scan were not repeated (`verify.md`).

## Acceptance criteria

"By hand" means through the interface in this cycle, by script, with invented files unless said otherwise.

| Criterion | Status | Evidence |
|---|---|---|
| S-001/AC-4 | met | `journey.spec.ts`, `sp004_categorize.rs` with the exact descriptions; by hand, similar ones |
| S-001/AC-5 | met | same tests; by hand |
| S-001/AC-6 | met | `journey.spec.ts`, `sp004_figures.rs`; by hand, 132 movements over three pages summed from the screen; real files |
| S-001/AC-10 | met | `journey.spec.ts`, any other host blocked and failing the test |
| SP-004/TC-1 | met | `sp004_figures.rs`; the figures and every category of the real files |
| SP-004/TC-2 | met | `sp004_categorize.rs` |
| SP-004/TC-3 | met | `sp004_categorize.rs`; by hand, part of the wording |
| S-002/AC-6 | met | `sp004_safe_import.rs`, `journey.spec.ts`; by hand, four overlapping files; real files |
| S-002/AC-7 | met | `sp004_safe_import.rs`; by hand, two coffees kept |
| S-002/AC-11 | met | `sp004_safe_import.rs`; by hand, two held and three in the file: one added, two skipped |
| S-002/AC-12 | met | `sp004_safe_import.rs`, six orders; real files, one order |
| SP-004/TC-4 | met | `sp004_safe_import.rs`, `journey.spec.ts`; by hand; the real card file |
| SP-004/TC-5 | met | `sp004_safe_import.rs` |
| SP-004/TC-6 | met | `sp004_safe_import.rs`; by hand, two accounts |
| SP-004/TC-7 | met | `sp004_safe_import.rs`, `journey.spec.ts`; by hand; real files |
| SP-004/TC-8 | met | `journey.spec.ts` (4); by hand, leaving, also with page 2 of the list open |
| SP-004/TC-9 | met | `journey.spec.ts`; by hand |

17 of 17 met, in Chromium only. The spec asks for three engines: Firefox and WebKit stay unverified.

## The owner's five real files

Imported through the interface with the proposed columns. The files were read separately by a script and compared with what the screen shows, all pages of the list included. Counts and pass/fail only; no screenshot.

| Check | Result |
|---|---|
| Rows in the checking files | 45, 114, 120, 197 |
| Imported / already there, file by file | 45/0, 114/0, 87/33, 152/45 |
| Total | 398 imported, 78 skipped, as expected; no row left out |
| Movements on the screen are the 398 different ones of the files (date, description, amount) | pass |
| "Saldo" plus the internal transfers equals the sum of the 398 | pass |
| "Total de receitas", "Total de despesas", each category line, against the rows of the list | pass |
| Each file again | nothing added |
| Card file (67 rows) | stopped by the confirmation; nothing stored |
| Account numbers and original file names searched for in the data folder | none found |

202 of the 398 are in "Por categorizar": 51% of the movements and **67% of the spending**, where it is the first line. 13 movements are internal transfers. "Saldo" is not the balance of the most recent row of the files, with or without the internal transfers.

## The product, used as a person would

| Step | Result |
|---|---|
| Four overlapping files, one after another | Each result says how many came in and how many already existed; the end is right |
| Same file twice | "Nenhum movimento novo.", in blue, not green |
| Second account, same file | All added. The list does not say which account a movement is of (finding 6) |
| File with only a salary | Asks for the confirmation, with a text about cards (finding 3) |
| Leaving during an import | The new movements appear, on the page she was on. If the import fails, nothing says so (finding 5) |
| Reload during an import | Import screen empty; the import finishes; importing again adds nothing |
| Pages | Every movement once. Reload or back returns to page 1 |
| Keyboard only, from the file to the list (the file itself given by script) | Every control reached, focus visible |
| 1280 and 320 px, light and dark, "Movimentos" and the card warning | No sideways scroll; axe reports nothing |
| Card confirmed anyway | Mixed into income, "-7%" in one category; the warning said so |

## The moment of the real statements

**Loading and understanding what came in: yes.** Choose, "Continuar", "Importar", four times. What was skipped is said in plain words and a mistake of repetition costs nothing.

**Trusting the numbers: the numbers are right, the words around them are not yet enough.**

- **"Saldo" will be mistaken for the bank balance.** It is the largest figure of the screen, in the place where a bank application shows the balance. The person has just seen a column called "Saldo" in her own file, with another meaning. The first thing she can do to check the product is to compare it with the bank, and it will not match. Nothing says what it is or which dates it covers.
- **The spending is not all there.** The payments of the card are left out as internal transfers, and the card file cannot be imported yet. So what was bought with the card is in no total. The only sign is "Sem contar N transferências internas", without an amount.
- **Half uncategorized is useful, but feels unfinished.** It is honest: own line, own style, and a note that it already counts. But two thirds of the spending has no answer to "where does it go?", and the note leads nowhere: nothing can be done until SP-006.

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | usability, requirement | medium | po, dev-ux | "Saldo" reads as the bank balance and is not. The word is in the spec. Proposal: "Receitas menos despesas", with "dos movimentos importados, de dd/mm/aaaa a dd/mm/aaaa" under it | Import any statement, "Ver movimentos" (`qa-four-files-light-1280`) |
| 2 | requirement | medium | po | Card spending is in no total and the screen does not say so. Proposal, until SP-011: name the amount left out and that it is payments of the card, whose purchases are not here yet | A file with `VIS PAGAMENTO CARTAO DE CREDITO`; "Total de despesas" does not include it (`qa-negative-balance-light-1280`) |
| 3 | usability | low | po, dev-ux | For a file that is rightly only money in, the warning says "não importe este" and then asks her to confirm. Proposal: "se este é um extrato de cartão, não o importe" | A file with one salary (`qa-salary-only-light-1280`) |
| 4 | usability | low | po | "N movimentos ainda não têm categoria" offers no action and does not say that it will be possible | As finding 1 |
| 5 | usability | low | dev-frontend | An import that fails after she left the screen is told nowhere. Nothing is stored, so trying again is safe. Declared in T-050 | Hold `POST /api/imports`, press "Importar", go to "Movimentos", answer 500 |
| 6 | usability | low | SP-011 | With two accounts, list and totals mix them without naming the account. The interface cannot create the second one today | Second account by the API, same file in both |
| 7 | usability | low | dev-frontend | With the result shown, "Importar" in the navigation does nothing. Declared in T-049 | Import, press "Importar" in the menu |
| 8 | usability | low | dev-ux | The rounded percentages of a side can add up to 101% | `qa-four-files-light-1280`: 68, 14, 12, 6, 1 |

None blocks: every criterion is met and findings 1 and 2 follow what the spec asks. They change only words, and are worth doing **before the owner loads the real statements**; the data itself would be stored correctly today.

Of cycle 03: findings 1, 2, 5, 6, 9 and 10 are closed (9 because a repeated import adds nothing). 4 is now caught by the confirmation. 3, 7 and 8 belong to SP-005; 7 was seen again here, 3 and 8 were not tried.

## Tests proposed

- UI: four overlapping files, the total of the results and the count of the list (today two files).
- UI: an import that fails after leaving (after finding 5 is decided).
- UI: the list summed over all its pages equals the file.
- Unit, web: a category with a negative total and percentage.
- UI: the text that explains the balance and the period (after finding 1 is decided).

## Not verified

- Firefox and WebKit: not installed here.
- macOS, Windows, a real phone, a real screen reader.
- The publication and the instance of the owner.
- A person who is not technical: the opinion above is of QA, not of a test with users.
- The performance of Behavior 7 was not measured again; the times are those of T-013, T-048 and T-050.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- TC-2 and TC-5 rest on the automated tests, run again here, not on a walk of their own.
- The real files were imported in one order; the other orders are of T-048.
- **A mistake of mine.** A shared scratch file made my first run of the suites happen in the working folder instead of my copy. It ran the UI suite there on temporary data, then part of the web and gallery suites before I stopped it. It rewrote only ignored files (`web/test-results`, caches in `web/node_modules`). A few of my files also landed in the temporary folder of another agent; I removed exactly those. Its results are not used above: the suites were run again in the copy.

## Only the user can do

- Decide findings 1 and 2.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

## Verdict

VERDICT: APPROVED
