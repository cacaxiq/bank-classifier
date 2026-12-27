# QA — cycle 06

## Scope

SP-010 version 5 (T-058, T-026, T-060, T-027, T-061, T-062) and SP-016 version 1 (T-059, T-056, T-063). The product was built in a copy of the working folder, with its own target folder, and used in Chromium on temporary data folders. The default data folder and other programs were not touched. `review.md` and `security.md` of this cycle were not read.

**Scope check.** Every item of both specs was found in the product or in a passing test. What the devs added (mark "Criada por si", "Só as que criei", the message of the list that starts again) helps and does not contradict the specs; the PO still has to confirm it.

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 55 passed, Chromium only |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 15 passed |
| unit, web | `pnpm --dir web test` | 381 passed |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | 72 + 192 + 81 passed, 1 ignored on purpose, no failure |
| times, release, 20 000 movements | `cargo test --release --test business sp010_times -- --nocapture` | page by repetition 88 ms; change of a rule that decides 2 000: 71 ms; its deletion 39 ms; deletion of an import of 5 000: 50 ms |
| exploration | throw-away scripts driving the interface | below |

Lint, types, audit, coverage and secret scan were not repeated (`verify.md`).

**The tree changed after it was tested.** The copy was made before 06:40 UTC. From 06:51 UTC another role was changing `platform/store.rs`, `platform/migrations.rs` and `sp016_private.rs` (security point C13: `cache_spill`, how changes are kept in memory until they are stored). That is product code of the store. This report and its verdict are about the copy, without that change: once it is finished, the Rust suite, the times of a large import and deletion, and the program killed during a deletion have to be run again.

## Acceptance criteria

"By hand" means by script on the running product in this cycle, through the interface unless said otherwise, with invented data.

| Criterion | Status | Evidence |
|---|---|---|
| S-004/AC-7 | met | by hand, counts and place; search by text and category in `rules.spec.ts` |
| S-004/AC-8 | met | by hand: six changes in a row of text, side and category; preview, message and movements agree; the rule keeps its age |
| S-004/AC-9 | met | by hand, with a newer rule that takes over and with none |
| S-004/AC-10 | met | by hand after deleting a starting rule; validation and held-back message in `rules.spec.ts`, `sp010_rules.rs` |
| S-003/AC-12 | met | by hand: no dialog, no mark, taken by a rule changed later |
| SP-010/TC-1 | met | by hand, change and deletion |
| SP-010/TC-2 | met | by hand, same `sequence` after each change; the rest in `sp010_rules.rs` |
| SP-010/TC-3 | met | by hand; the failure in `rules.spec.ts` |
| SP-010/TC-4 | met | `rules.spec.ts`, after a reload and after declining |
| SP-010/TC-5 | met | `rules.spec.ts`, two pages; measured above |
| SP-010/TC-6 | met | by hand, by the API and an import |
| S-002/AC-10 | met | by hand; rejected rows in `sp016_imports.rs` |
| S-008/AC-1 | met | by hand, store compared with a model after each deletion |
| S-008/AC-2 | met | by hand |
| S-008/AC-3 | met | by hand for the content; cancelling in `history.spec.ts` |
| SP-016/TC-1 | met | by hand on the files: name and descriptions gone, a control name found; captured output in `sp016_private.rs` |
| SP-016/TC-2 | met | `history.spec.ts`, two windows |
| SP-016/TC-3 | met | by hand |

**SP-010: 11 of 11. SP-016: 7 of 7.** In Chromium only: the specs ask for three engines, and Firefox and WebKit stay unverified.

## The first session, from beginning to end

Invented year of movements, by the interface. After each step the store was compared with the files, movement by movement, and the totals too.

| Step | Result |
|---|---|
| Account, then four files that overlap | 102, 70, 68 and 68 added; 23, 32 and 10 skipped, and said so. Each movement once, totals equal |
| Uncategorized under 10% | from 108 to 18 of 308 with 7 rules kept |
| Mistake 1, seen at once, "Anular regra" | the 14 others go back. **The movement corrected stays in the wrong category, and leaves the list she is working in** (finding 1) |
| Mistake 2, found after other rules, changed in "Regras" | 13 change. **The movement corrected stays wrong, and nothing says so** (finding 1) |
| Program closed | the page says it stopped and what to do |
| Opened again | every category, mark and rule as before |
| Newer file | 68 added, 24 skipped, totals equal, 5% uncategorized |

## The owner's real files

Four checking files, by script through the API, on a temporary folder removed at the end and checked. Counts only. To have a "newer file", the latest export was first imported without its last days, cut in memory, and whole later. The card file was not imported.

| Step | Movements | Uncategorized | Equal to the files |
|---|---|---|---|
| Files 1 to 4 | 114, 201, 246, 388 | 52, 96, 123, 194 | pass, four times; added and skipped as calculated from the files |
| Mistake 1 made, undone | 388 | 178, then 193 | pass; only the movement corrected differs. Given back to "Por categorizar": everything exactly as before |
| Under 10% | 388 | 38 (9.8%), after 50 corrections | pass |
| Mistake 2 deleted later | 388 | 53 | pass; 15 decided, 15 changed, 1 left in the wrong category |
| Next day | 388 | 53 | pass, nothing changed |
| Newer file, then again | 398 | 54 | pass; 10 added, then 0 |
| Each of the six imports deleted, all files again | 398 each time | 54 or 55 | pass, six times |

**No failure in any step.** Compared: date, description and amount of every movement, the net total, and the categories adding up to the totals.

## Exploration

| Tried | Result |
|---|---|
| Undo at once, after other rules, with a newer rule that takes over | Right movements each time |
| "Anular regra" after correcting another movement without a rule | It undoes the earlier rule, and nothing says which (finding 2) |
| "Anular regra" after visiting another screen | No longer offered; the rule is in "Regras" |
| Starting rule that decides 122 movements deleted | The dialog says 122 and what happens; totals the same. Made again, it takes the 122 back, as the newest (finding 3) |
| Overlapping imports deleted in any order and imported again | Always equal to the model. What was chosen by hand is lost, as the dialog says |
| Deletion while another tab shows the list | Finding 4 |
| Import deleted while the rule dialog of one of its movements is open | The rule is created; nothing breaks |
| Double click on "Eliminar" of a row, four window sizes, 11 rules and 3 imports | Never deletes |
| Double click, or Enter three times, on "Eliminar importação"; double click on "Eliminar regra" and "Anular regra" | One request, one deletion |
| Program killed while deleting 30 000 movements, six moments | Always all there, never a part. `integrity_check` ok |
| Keyboard | "Anular regra" is three Shift+Tab from the row; "Regras", the deletion of an import and thirty corrections in the suite |
| 320 px, dark: dialogs, messages, "Regras", "Histórico" | No sideways scroll, axe reports nothing |

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | usability, requirement | medium | po, dev-ux | Undoing a wrong rule leaves one movement in the wrong category, set by hand. The message "O movimento que corrigiu mantém a categoria que escolheu" is true and does not say that it is still wrong, nor which one it is. In the list of what is uncategorized the movement is no longer there, and there is no search and no link from a category to its movements: in a year of invented data it was on page 4 of 8. In "Regras", changing the rule says nothing of it. As the spec asks, so no criterion fails. Proposal: name the movement in the message, with "Devolver a «Por categorizar»" beside it; and link each category of the summary to its movements, which the address already supports | "Categorizar estes movimentos", choose a wrong category, Enter, "Anular regra": the summary keeps one movement in that category (`qa-undo-leaves-the-mistake-light-1280`) |
| 2 | usability | medium | po, dev-ux | The message of a rule created stays while she goes on, and does not name the rule. After correcting another movement and declining its rule, "Anular regra" looks like the undo of that last correction, and deletes the earlier, right rule. Proposal: "Regra «texto» → Categoria criada." | Correct A, "Criar regra"; correct B, "Não criar regra"; "Anular regra" (`qa-undo-of-which-rule-light-1280`) |
| 3 | usability | low | po | Deleting a rule cannot be undone, and the dialog does not say so. A starting rule made again is the newest, no longer one of the oldest | Delete "CONTINENTE", create it again (`qa-delete-starting-rule-light-1280`) |
| 4 | defect | low | dev-frontend | Correcting a movement deleted in another tab says "Não foi possível guardar a categoria. Tente de novo." Trying again never works, and the deleted movements stay in the list. The API answers `404`: the list could be read again, as in "Regras" and "Histórico" | Two tabs; delete the import in one, correct in the other (`qa-row-deleted-elsewhere-light-1280`) |
| 5 | usability | low | po, dev-ux | The preview of a change says how many stay with the rule and not how many leave it. With a narrower text: "0 ficam na categoria…", and only afterwards "2 movimentos foram alterados" | Change the text of a rule that decides two movements to one that matches neither |

None blocks. Of cycle 05, findings 1, 2, 4, 6, 7 and 8 are closed, and 3 is answered by the examples in the dialog. 5 was not tried again.

## Would I tell the owner to go ahead?

**Yes, with the checking account files.** Nothing I did lost, repeated or changed the amount of a movement, and every total was equal to the files at every step.

**Data.** What can be lost for good is what she deletes herself: a rule, or the categories chosen by hand in an import. There is no copy of the data anywhere else, and the product does not say so. The bank's files bring back the movements, not the rules nor the corrections.

**Trust.** Finding 1 is the one that hurts: she undoes a mistake, reads "Concluído", and one movement stays wrong. Finding 2 can undo the wrong thing.

**Patience.** 50 corrections to get under 10% on the real files. At 10 to 15 seconds each, which is my assumption, that is 8 to 13 minutes. Starting by a command in a terminal, with an address that changes each day, is the hardest part for a person who is not technical.

**What to tell the owner:**
1. After "Anular regra", or after deleting or changing a wrong rule, also correct the movement you began with. It is under "Mostrar todos os movimentos", marked "Definida manualmente"; note its date before undoing, because the list goes by date.
2. Do not import the card file yet.
3. Keep the files of the bank, and copy the data folder, with the program closed, after the first session.

I would fix findings 1 and 2 next, because they are small and are met in the first ten minutes. I would not hold the owner back for them.

## Tests proposed

- UI: undo from the list of what is uncategorized, and what is said about the movement corrected (after finding 1 is decided).
- UI: a rule created, another correction declined, "Anular regra": the message names the rule.
- UI: a correction of a movement that no longer exists.
- UI: double click on "Eliminar" of a row and on each destructive button: one request at most.
- Business: the program killed during the deletion of a large import.
- UI: the whole first session, store and totals compared with the files after each step.

## Not verified

- Firefox and WebKit: not installed here.
- macOS, Windows, a real phone, a real screen reader, the native open list of the category select.
- A disk that is full; a power cut.
- A person who is not technical: the time of each decision is assumed, and the opinion is of QA.
- The real session by the interface: the real files went through the API only.
- The change to the store made after the copy (see "Test runs").

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- In the exploration the category was chosen by script in the select, since the browser's native list cannot be clicked here. The keyboard-only journeys are the ones of the suite, plus the way to "Anular regra".
- Every deletion killed half way had not been stored yet; the moment right after was not caught.

## Only the user can do

- Decide findings 1 to 3 and 5, or leave them to the team.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

## Verdict of the first look

Approved, for the copy made before 06:40 UTC. The final verdict is at the end of "Second look".

## Second look

A fresh copy of the staged tree, built again, in Chromium, on temporary folders. When this was written the product files were still the ones tested. Only the five points asked for were tested. The whole suites were not run again by QA: `verify.md` has them.

### 1. The findings of the first look

| # | Result | What was seen |
|---|---|---|
| 1 | closed where it was found; a small part is left | After "Anular regra" the message names the movement and its category, and "Devolver o movimento" puts it back in the list: nothing left wrong (`qa-second-give-back-light-1280`). A wrong rule changed later in "Regras" still says nothing of the movement it began with, and a category still has no link to its movements (low) |
| 2 | closed | "Regra criada antes: «GINASIO FITUP» → Lazer e cultura." after another correction, and the undo names it too |
| 3 | closed | The dialog says that it cannot be undone and, for a starting rule, that a new one counts as the most recent (`qa-second-delete-rule-light-1280`) |
| 4 | closed | "Este movimento já foi eliminado. A lista foi lida de novo.", and the row is gone |
| 5 | part, as decided in version 6 | A narrower text, another side or a text that matches nothing says how many leave. A different text that matches other movements does not. "0 ficam na categoria" is still there |

### 2. "Seguinte" and "Anterior" after corrections

Twelve random walks over about 230 uncategorized movements in five pages, both orders, with no rule, half and all; then four again at the pace of a person. At the end of each walk every movement still uncategorized had to have been on the screen since the last time the list started again.

**In 16 walks, no movement was missed without a word.** The message was there every time she was taken back, always with the first page.

| One correction on each page, then "Seguinte" | Pages |
|---|---|
| By date, no rule | 1, 2, 3, 4, 5: never taken back |
| By date, with rules | taken back after two to four pages |
| Most repeated first, with rules (the normal way) | 1, 2, back to 1, 2, back to 1… |
| Most repeated first, no rule | **always page 1: ten times in ten** |

**Understandable, yes:** one sentence with the reason. **Annoying, a little, in one case.** Most repeated first, for who declines the rules: "Seguinte" on page 1 brings page 1 again, and looks as if it did nothing. Pressing it a second time without correcting does go on. With rules, going back is reasonable, because what repeats most is there.

New finding **6** (usability, low, po and dev-ux): in that order, a correction without a rule on the first page always starts the list again. Proposal: go on to the next page when the only change is a movement she took from the page shown, or say "Prima «Seguinte» outra vez para continuar." (`qa-second-taken-back-light-1280`).

New finding **7** (defect, low, dev-frontend): when the rule is accepted at once, faster than a person, the message can say "A lista mudou entretanto", as if somebody else had changed it. Seen in walks with no wait, gone with 0.6 s. The list shown is right.

### 3. Times, and closing by force

Release build, 20 000 movements already there.

| | Previous build | This build |
|---|---|---|
| Import of 400, 5 000, 49 000 | 0.06, 0.19, 1.56 s | 0.06, 0.20, 1.45 s |
| Deletion of the same | not in that build | 0.02, 0.07, 0.45 s |

| Killed | Result |
|---|---|
| 21 times while importing 30 000 | 13 times nothing had entered, 8 times all; never a part. No text of an import undone was left in the folder |
| 17 times while deleting 30 000 | 8 times all still there, 9 times all gone; never a part. No text left after a deletion |

`integrity_check` and foreign keys ok at the end of both.

### 4. A store of the previous version

Made by build 73cd8cf: 800 and 40 000 movements, three imports, three rules of her own, corrections by hand, one of them to "Por categorizar".

- Every row of every table is the same after opening it with this version; movements, categories, accounts and totals are the same in the API.
- The first start rewrites the file once: 0.16 s for 40 000 movements, then 0.01 s. The file gets smaller.
- Killed 19 times during that first start, four of them in the middle of the rewriting: opened again, everything there.
- The previous build still opens it, with the same movements.

### 5. The four real checking files

By script through the API, counts only, folder removed at the end and checked. Run twice: whole with this version, and begun in the previous one and continued in this one.

| Step | Movements | Uncategorized | Equal to the files |
|---|---|---|---|
| Files 1 to 4 | 114, 201, 246, 388 | 52, 96, 123, 194 | pass |
| Mistake 1 undone, movement given back | 388 | 194 | pass, everything as before it |
| 49 corrections | 388 | 38 (9.8%) | pass |
| Mistake 2 deleted later, movement given back | 388 | 54 | pass, none left wrong |
| Next day; newer file; again | 388, 398, 398 | 54, 55, 55 | pass; 10 added, then 0 |
| Each of the six imports deleted, all files again | 398 | 55 | pass, six times |

Begun in the previous version: the same totals after opening it, and every later step passes. **No failure in either.**

### Would I tell the owner to go ahead?

**Yes, now, with the checking account files.** What hurt trust in the first look is solved at the moment it happens. Nothing was lost by closing by force, nor by opening a store of the previous version. To tell the owner:
1. If a wrong rule is found later, in "Regras", correct also the movement it began with.
2. Do not import the card file yet.
3. Keep the files of the bank, and copy the data folder, with the program closed: there is no other copy.

### Not verified

- Firefox and WebKit; macOS and Windows; a real phone; a real screen reader; a power cut.
- A full disk by hand: only by the test of the product.
- The real files through the interface; a person who is not technical.
- A store of the previous version was made through its API, not by its interface.

### Skipped or deviated

- The whole suites were not run again.
- The verdict line of the first look became a sentence, so that this report has only one.

### Only the user can do

- Install Firefox and WebKit where they are to be verified.

## Verdict

VERDICT: APPROVED
