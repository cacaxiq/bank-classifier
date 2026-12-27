# QA — cycle 03

## Scope

SP-003 version 3, tasks T-041, T-042, T-009, T-037, T-010, T-011, T-043. The product was built in a copy of the working folder and used in Chromium on temporary data folders. The default data folder and other programs were not touched. `review.md` and `security.md` appeared during the work and were not used.

**Scope check.** Every item of the scope and of Behavior 1 to 10 was found in the product or in a passing test. The deviations declared in the tasks were read; none removes something a criterion asks for.

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 25 passed, Chromium only |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | 188 passed (97 unit, 91 business), 1 ignored on purpose |
| unit, web | `pnpm --dir web test` | ran; only the end of its output was kept, without the count. `verify.md` has 276 passed |
| exploration | throw-away scripts driving the interface | below |

lint, types, audit, secret scan and the gallery were not repeated (`verify.md`).

## Acceptance criteria

"By hand" means through the interface in this cycle, with invented files unless said otherwise.

| Criterion | Status | Evidence |
|---|---|---|
| S-001/AC-2 | met | `s001_ac2_*`, `import.spec.ts`; by hand, unknown names |
| S-001/AC-3 | met | `s001_ac3_*`, `import.spec.ts`; by hand; real files, below |
| S-001/AC-7 | met | `s001_ac7_*`, `import.spec.ts`; by hand, 7 bad rows of 11, each with its line and reason |
| S-001/AC-8 | met | `s001_ac8_*`, `import.spec.ts`; by hand: image, PDF, old and new Excel signatures, HTML, header only, cut UTF-16 |
| S-001/AC-9 | met | `s001_ac9_*`, `import.spec.ts` |
| S-001/AC-11 | met | `s001_ac11_*`; by hand: only the store and session files in the data folder, no invented text in the logs |
| S-001/AC-12 | met | `s001_ac12_*`, `import.spec.ts`; real files |
| S-001/AC-13 | met | `s001_ac13_*`, `import.spec.ts`; by hand, also with the columns in another order; real files |
| S-001/AC-14 | met | `s001_ac14_*`, `import.spec.ts`; real files: account numbers and row balances searched for in the data folder and the log, none found |
| SP-003/TC-1 | met | `sp003_tc1_*`; by hand: program killed at 60, 350 and 700 ms of a 49 900-row import, nothing of it stored, store intact |
| SP-003/TC-2 | met | `sp003_tc2_*` |
| SP-003/TC-3 | met | `sp003_tc3_*` |
| SP-003/TC-4 | met | `sp003_tc4_*`; the real card export |
| SP-003/TC-5 | met | `stopped-program.spec.ts` (3); by hand, killed during an import (`qa-stopped-midway`) |
| SP-003/TC-6 | met | `sp003_tc6_*`, `import.spec.ts`; by hand: exactly 10 485 760 bytes accepted, one more refused by the interface unsent and by the API with 413, health 200 after |
| SP-003/TC-7 | met | `sp003_tc7_*` |

16 of 16 met, in Chromium only. The spec asks for three engines: Firefox and WebKit stay unverified.

## The owner's five real files

Each imported through the interface with the proposed columns, then the store compared by a script with a separate reading of the file: line number, date, description and amount with its sign.

| File | Header line | Rows in file | Imported | Rejected | Equal to the file |
|---|---|---|---|---|---|
| 1 | 13 | 45 | 45 | 0 | pass |
| 2 | 13 | 114 | 114 | 0 | pass |
| 3 | 13 | 120 | 120 | 0 | pass |
| 4 | 13 | 197 | 197 | 0 | pass |
| 5 (card) | 11 | 67 | 67 | 0 | pass; see finding 1 |

543 movements and 543 category assignments. No description, balance, account number or file name in the log. The data folder and the log were deleted; no screenshot was taken.

## The product, used as a person would

| Step | Result |
|---|---|
| Double click, or Enter held, on "Importar", also with a slow answer | One request, one import. Finding 9 for the artificial case |
| Same file imported twice | Imported again, without a word. Finding 2 |
| Another account or file chosen in step 2 | Steps 2 and 3 go away |
| Browser back, forward and reload | The accounts, or an empty step 1; nothing imported by it |
| Leaving during an import | It finishes; the accounts show the old number. Finding 6 |
| File changed on disk before "Continuar" | "O ficheiro foi alterado…"; after "Continuar" the version previewed is imported |
| Select changed quickly, first answer late | The last choice is shown; "Importar" waits |
| Request that fails while the program answers | Generic message, step 2 stays |
| Ctrl-C at 60, 350 and 700 ms of a large import | The import ends, the result is shown, exit code 0, all rows there |
| 49 900 rows, 9 980 bad | Preview 1.4 s, import 1.3 s; "Mostrar todas as linhas" 1.9 s |
| Repeated or empty headers, HTML, formulas, direction characters, quotes, odd file names | Shown as plain text; nothing runs |
| Keyboard only | Every control reached in order, visible outline, none hidden under the fixed bar at 1280 px |
| 1280 and 320 px in light and dark, 640 px light | No sideways scroll; axe reports nothing |

## Would a person who is not technical manage?

With the export of this bank, yes: choose the file, "Continuar", "Importar". Nothing has to be understood, and what was left out is explained in plain words. Outside that path the screen is less safe than it looks: findings 1 to 4 all end in a green "importados" with wrong or missing data, and nothing imported can be undone yet.

The look holds: calm, consistent, dark as cared for as light, good at 320 px. Step 2 is long, and its best part, "Como vai ser lido", is the one not seen at first.

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | requirement | medium | po | The card export is recognised and can be imported with one click, with every purchase as money in. The interface creates only "Conta à ordem", and card accounts come in SP-011. Follows the spec, but the owner has such a file and SP-004 will count it as income. Proposal: until SP-011, warn when most amounts are positive, or refuse the card's structure | Import a card export (`qa-card`) |
| 2 | requirement | medium | po | Importing the same or an overlapping file again doubles the movements with no warning, and there is no way to undo it before SP-014. Duplicates are SP-007. Proposal: bring one of them forward, or say it on the screen | Import a file, "Importar outro ficheiro", the same file |
| 3 | design | medium | architect, po | In a file without a header row the first movement is taken as the header and is lost: 3 movements, "2 movimentos importados.", nothing about the third. SP-005, as written, offers another header row, not "no header" | `05-03-2026;CAFE;-1,20` and two more such lines; map by hand; import (`qa-no-header`) |
| 4 | requirement | medium | po | With separate "Débito" and "Crédito", choosing "Débito" as the amount shows spending as money in and leaves out the credits as "Montante ilegível". The preview shows it; no text says that such files are not supported before SP-005 | Header `Data;Descrição;Débito;Crédito` (`qa-debit-credit`) |
| 5 | usability | low | dev-ux | At 1280 × 800 "Importar" is always in view and "Como vai ser lido" is below the fold with nothing announcing it, so she can import without seeing the reading. Proposal: put it before the raw table | `qa-columns-light-1280` |
| 6 | usability | low | dev-frontend | Leaving during an import: the accounts show the number from before and never the result, which invites a second import | Delay `POST /api/imports` by 0.5 s, press "Importar", go to the accounts |
| 7 | usability | low | po, SP-005 | A CSV separated by commas or tabs is told that it is not a CSV and to export a CSV. Excel and PDF files get the same sentence | `Data,Descrição,Montante` |
| 8 | usability | low | po | When every date is in another format the screen says "Reconhecemos as colunas", "Importar" is enabled, and the error blames the columns, which are right | Dates `2026-03-05` |
| 9 | defect | low | dev-frontend | Three clicks fired in the same instant by a script send three imports: the guard is only the disabled button. Not reached with a real double click or a held Enter | `button.click()` three times in one script |
| 10 | usability | low | dev-ux | The result names neither the account nor the file, which matters with several accounts | `qa-result-light-1280` |

None blocks: every criterion is met and findings 1 to 4 follow what the spec asks today. Findings 1 and 2 should be decided by the owner **before real statements go into the lasting data folder**.

## Tests proposed

- UI: a double click and a held Enter on "Importar" with a slow answer send one request.
- UI: leaving during an import (after finding 6 is decided).
- Business, real process: killed during a large import, nothing of it is stored; interrupted with Ctrl-C, all of it is.
- Business: a file without a header row; a card export into a checking account (after findings 1 and 3 are decided).

## Not verified

- Firefox and WebKit: not installed here.
- macOS, Windows, a real phone, a real screen reader, a full disk.
- The publication and the instance of the owner.
- Exports of other banks: only invented ones.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- AC-9, TC-2, TC-3 and TC-7 rest on the automated tests, run again here, not on a walk of their own.
- No fault was put in on purpose in this cycle.
- 200% zoom was reproduced by a 640 px viewport, not by the browser's zoom.

## Only the user can do

- Decide findings 1 and 2.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

## Verdict

VERDICT: APPROVED
