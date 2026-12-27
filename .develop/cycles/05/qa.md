# QA — cycle 05

## Scope

SP-006 version 5 (T-052, T-018, T-019, T-053, T-054) and SP-015 version 3 (T-044, T-045, T-046). The product was built in a copy of the working folder, with its own target folder, and used in Chromium on temporary data folders. The default data folder and other programs were not touched. `review.md` and `security.md` of this cycle were not read.

**Scope check.** Every item of both scopes was found in the product or in a passing test, except the text for `.develop/infra.md`, "Rolling back", which T-045 wrote in its delivery notes because it could not change the file. Whoever owns the file still has to add it.

## Test runs

| Suite | Command (in the copy) | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 42 passed, Chromium only |
| gallery and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 12 passed |
| unit, web | `pnpm --dir web test` | 332 passed |
| unit and business, Rust | `cargo test --offline --manifest-path backend/Cargo.toml --workspace` | exit 0; business 155 passed, 1 ignored on purpose; no failure |
| SP-006/TC-5, release | `cargo test --release --test business sp006_tc5 -- --nocapture` | passed: correction 11 ms, rule that takes 1 999 movements 43 ms |
| exploration | throw-away scripts driving the interface | below |

Lint, types, audit, coverage and secret scan were not repeated (`verify.md`).

## Acceptance criteria

"By hand" means by script on the running product in this cycle, through the interface unless said otherwise, with invented data.

| Criterion | Status | Evidence |
|---|---|---|
| S-003/AC-1 | met | by hand, totals behind the dialog already changed; `correction.spec.ts` |
| S-003/AC-2 | met | by hand: "GINASIO FITUP PORTO" proposed, numbers follow the text; older rule named with its count |
| S-003/AC-3 | met | by hand, "ginasio fitup" also took "GINÁSIO"; `sp006_rules.rs` |
| S-003/AC-4 | met | by hand, second import |
| S-003/AC-5 | met | by hand, button and Escape |
| S-003/AC-6 | met | by hand, a later rule left the corrected movement alone; mark shown |
| S-003/AC-7 | met | older starting rule by hand, existing and imported; both creation orders in `sp006_rules.rs` |
| S-003/AC-8 | met | by hand: empty, 2 letters, spaces |
| S-003/AC-9 | met | by hand, "Entradas" already chosen, changed to "Ambas" |
| S-003/AC-10 | met | by hand with 2 movements, exact sentences; 12 in `sp006_rules.rs` |
| S-003/AC-11 | met | by hand |
| SP-006/TC-1 | met | by hand and `correction.spec.ts`; no text in any address |
| SP-006/TC-2 | met | by hand, one request for the list; the rest in `sp006_contract.rs` |
| SP-006/TC-3 | met | by hand, both failures |
| SP-006/TC-4 | met | by hand, 100 characters; "12" refused |
| SP-006/TC-5 | met | measured above |
| SP-015/TC-1 | met | `migrations.rs` |
| SP-015/TC-2 | met | `migrations.rs` |
| SP-015/TC-3 | met | `migrations.rs` |
| SP-015/TC-4 | met | by hand, files byte for byte the same; `sp015_store.rs` |
| SP-015/TC-5 | met | `sp015_store.rs`, `migrations.rs` |
| SP-015/TC-6 | met | by hand, 644 to 600, both files |
| SP-015/TC-7 | met | by hand, table below; the others in `sp015_refusals.rs` and a unit test |
| SP-015/TC-8 | met | by hand: first name in the form, the others by the API |
| SP-015/TC-9 | met | by hand, one "Importar ficheiro"; gone after an import |
| SP-015/TC-10 | met | measured at the five widths, both themes; whole tiles, edge visible |
| SP-015/TC-11 | met | by hand: killed 3 times while the store was being written, 0 movements after; Ctrl-C signal, code 0 and 49 000 movements; `integrity_check` ok in all four |
| SP-015/TC-12 | met | by hand: 1 imported, 2 left out; two files of 49 990 rows, exact sum in the API |

**SP-006: 16 of 16. SP-015: 12 of 12.** In Chromium only. The specs ask for three engines: Firefox and WebKit stay unverified. TC-1, 2, 3 and 5 of SP-015 rest on the automated tests only, because the product has no second migration.

## A refused start, as a person sees it

Real program in a pseudo-terminal, then with captured output. Exit code 2 in every case.

| Case | Text in the terminal | Captured |
|---|---|---|
| Beginning of the store damaged; store cut short | "não conseguiu abrir os seus dados…", what to do, the folder. File unchanged | log line only |
| Store of a newer version | "gravados por uma versão mais recente… Nada foi alterado." Files unchanged | log line only |
| Folder without write permission (as user 65534) | "Não foi possível usar a pasta de dados…", the folder | not run by hand |
| The folder is a file | the same | not run by hand |
| Second start | "já está a correr", with the address to open | log line only, no address |
| Port taken; port "abc"; relative folder; address 0.0.0.0 | the text of its own cause | not run by hand |
| **Middle of the store damaged** | **none: it starts** (finding 5) | — |

The texts are clear and say what to do. The line of the log comes first and looks like an error of a machine, but the explanation is right under it.

## The owner's real files

Four checking files imported through the interface; the corrections made by script through the API, any category, always accepting the rule as proposed. Counts only, no screenshot; each temporary folder was removed at the end and checked. The card file was not imported.

398 movements, 202 uncategorized (51%).

| Which movement is taken next | to 25% | to 10% | to 0% |
|---|---|---|---|
| The one whose rule text repeats most | 10 | 44 | 83 |
| The one whose whole description repeats most | 12 | 48 | 83 |
| The first of the list, as a person does | 19 | 53 | 85 |

**Rules that caught more than the movement corrected: 23 of 83** (17 of them caught two or more others). The other 60 changed nothing else. From the top of the list: 24 of 85. One rule in the third order had a movement held back, none in the first two.

## The product, used as a person would

| Step | Result |
|---|---|
| Thirty corrections in a row by mouse, 202 uncategorized in 398 | 202 → 61. Median 0.5 s of waiting for each; the list does not jump; the next movement takes the place of the last |
| The same by keyboard alone | 202 → 61, 156 keys. Median 0.3 s. Letters, Enter, Enter, Tab: the focus is always on the next movement |
| Rule too wide ("COMPRA") | The dialog says 181 change and names nine older rules. Accepted without another question (finding 1) |
| Rule too narrow | "0 passam", and that it applies to later imports |
| Rule blocked by an older one | Said before and after, in plain words. The way out does not exist yet (finding 1) |
| Movement a rule had set, corrected | Stays by hand; the others stay with the old rule |
| Back to "Por categorizar" | Finding 2 |
| Import again, same file, after teaching | Nothing added; corrections and marks kept |
| Two tabs | The second shows old data until something changes there; then it is right. Nothing lost |
| Reload with the dialog open | The correction is kept; the rule is no longer offered for that movement unless its category changes (finding 6) |
| Two corrections before the first answer | Two dialogs, one after the other |
| Leaving while a correction is saved | Saved; no dialog |
| Double click on "Criar regra" | One rule |
| Program stopped with the dialog open | The screen "A aplicação deixou de responder." |
| 320 px and 1280 px, light and dark: list, dialog, message | No sideways scroll, buttons in sight, axe reports nothing; a long message that stays in sight never hid the control with the focus |

## The moment that matters

**How long.** 53 corrections from the top of the list bring the real files under 10%. The product adds under half a minute in all. If deciding each one takes 10 to 15 seconds, which is my assumption and not a measure, that is **about 10 minutes**, and 15 to 20 to reach zero. It is one sitting. The first 20 halve the list, which is a good reward; after that, most are of places that appear once.

**Is it pleasant.** Yes, more than I expected. The rhythm is steady, nothing jumps, the numbers go down in sight, and the keyboard is really fast.

**Does the person understand the rule before accepting it.** How many, yes. **Which ones, no.** "13 passam" cannot be checked: the dialog does not show one of them, nor the movement it came from, which it covers. For an unusual text the person accepts on trust.

**What is in the way.**
- **A mistake cannot be undone.** The rhythm that makes it fast (Enter, Enter) also accepts a wrong category. That rule then wins over every later one, for the movements there are and for those of the next imports, and there is no list of rules to change it in. I would tell the owner this before the first correction, or bring forward the deletion of a rule.
- In about seven cases out of ten the answer is "Regra criada. 0 movimentos foram alterados." It is true and sounds like a failure.
- The list goes by date. By what repeats most, 25% is reached with 10 corrections instead of 19.

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | requirement | medium | po | A rule made by mistake cannot be undone or replaced until SP-010 (wave 8). A second rule with the right category is held back by the wrong one, also for later imports, and the message sends her to "lista de regras", which does not exist. The plan accepts this; the real use makes it likely. Proposal: list and delete rules before the owner corrects the real movements, or at least "Anular" in the message of the rule just created | Three movements of one place. Correct one to "Saúde", "Criar regra". Correct the same one to "Compras", "Criar regra": the others stay in "Saúde"; import another of that place: "Saúde" (`qa-wrong-rule-cannot-be-replaced-light-1280`) |
| 2 | requirement, defect | medium | po, dev-frontend, dev-backend | Going back to "Por categorizar" offers a rule *to* "Por categorizar". Accepted, it holds back every later rule for that place, for good. Its preview is also wrong: "3 passam para a categoria «Por categorizar»", then "0 movimentos foram alterados", because they were already there. Without the rule, the movement is marked "Definida manualmente" and no rule takes it again. Proposal: no dialog for this category, no such rule in the API, and the movement back to "decided by no rule" | Four of one place, uncategorized. One to "Compras", "Não criar regra"; the same one to "Por categorizar", "Criar regra"; another to "Compras", "Criar regra": 0 changed, 2 held back (`qa-uncategorized-rule-blocks-light-1280`) |
| 3 | usability | medium | po, dev-ux | The dialog says how many movements change and not which, and does not show the movement corrected. Proposal: the description of that movement, and up to three or five different descriptions that change | Correct any movement and shorten the text (`qa-rule-too-wide-light-1280`) |
| 4 | usability | low | po, dev-ux | "Regra criada. 0 movimentos foram alterados." for 60 of the 83 real rules. Proposal, with nothing held back: "Regra criada. Aplica-se aos movimentos que importar depois." | Correct a movement whose place appears once |
| 5 | requirement | low | po, architect | A store damaged in the middle passes the start. The screen then says to close and start again, which never helps, and nothing says that the data is damaged. Outside SP-015 as written | Overwrite 40% to 80% of the store file, start, open the address (`qa-store-damaged-inside-light-1280`) |
| 6 | usability | low | po | Once the dialog is declined or lost by a reload, there is no way to ask for the rule again except changing the category to another and back | Correct, reload with the dialog open, choose the same category |
| 7 | usability | low | po, dev-ux | Nothing helps to begin with what repeats most: 19 corrections instead of 10 to reach 25%. SP-009 may answer this | Counts above |
| 8 | defect | low | dev-backend | A rule of punctuation only ("´^~", "...") is accepted. "..." would match any description with three dots | Any correction, text "´^~", "Criar regra" |

None blocks: every criterion is met, and findings 1 to 3 follow what the spec asks, apart from the wrong preview in 2. **Findings 1 and 2 are worth settling before the owner corrects the real movements**, because the rules made then stay.

Of cycle 04: findings 1, 2, 3 and 4 are closed. 5, 6, 7 and 8 were not tried again.

## Tests proposed

- Business: a rule to the uncategorized category, and the preview equal to `changed_count` (after finding 2 is decided).
- Business: a wrong rule and the right one after it, then an import, so that the consequence is written down (finding 1).
- UI: thirty corrections by keyboard, the focus on the next movement after each.
- UI: reload with the dialog open: the correction is kept, no rule exists.
- UI: two tabs correcting movements of the same place.
- Business: a store damaged after its first pages (after finding 5 is decided).

## Not verified

- Firefox and WebKit: not installed here.
- macOS, Windows, a real phone, a real screen reader, the native open list of the category select.
- A failed migration and a failed copy on the program as delivered: only by its tests.
- A disk that is full; a power cut.
- The exact sum of TC-12 as the screen writes it: only the API was compared. T-045 says the screen may be some cents off at that size.
- A person who is not technical: time for each decision is assumed, and the opinion is of QA.

## Skipped or deviated

- No test was added to the product: the task allows only this report and screenshots.
- The real files were corrected by script through the API, not click by click; the time for each correction was measured on invented data of the same size.
- By mouse, the category was chosen by script in the select, since the browser's native list cannot be clicked here.
- For the folder without write permission a second temporary folder was used in `/tmp`, removed at the end.

## Only the user can do

- Decide findings 1 and 2 before correcting the real movements.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

## Verdict

VERDICT: APPROVED
