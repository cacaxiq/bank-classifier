# QA — cycle 02

## Scope

SP-002 version 4, tasks T-005 to T-008 and T-038 to T-040; S-001/AC-1. The product was run with `sh scripts/start` in a pseudo-terminal (release executable of 01:48), on temporary data folders, and used in Chromium. The instance on port 8765 and its folder were not touched. `scripts/pipeline` was not run. `review.md` did not exist yet when this was written; `security.md` appeared during the work and was not used.

**Scope check.** Every item of Behavior 1 to 10 is present. What depends on the publication is pending (below). By script: the 171 rules of the starting data equal the table of Behavior 6 in text, direction, category and order. The deviations declared in the tasks were read; none removes something a criterion asks for.

## Test runs

The full suites are in `verify.md` and were not repeated, except the one changed here.

| Suite | Command | Result |
|---|---|---|
| UI and accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 13 passed, Chromium only |
| lint, types of the changed file | `pnpm --dir web lint`, `pnpm --dir web exec tsc --noEmit` | clean |
| unit and business, Rust; unit, web; secret scan | only in a throw-away copy, with the product broken on purpose | below |

**Test added:** `web/e2e/first-account.spec.ts`, "the account is still there after closing the program and starting it again". No test proved this through the interface.

**Broken on purpose.** In a throw-away copy, 21 changes to the back end, 9 to the interface and 1 to the secret scan, one at a time. Every one made at least one test fail; none survived.

## Acceptance criteria

| Criterion | Status | Evidence |
|---|---|---|
| S-001/AC-1 | met in Chromium; **Firefox and WebKit not verified** | `first-account.spec.ts`, `s001_ac1_*`, `HomeScreen.test.tsx`; broken: field error not linked, wrong message, focus not moved, limit, failure hidden. `qa-01`, `qa-06` |
| SP-002/TC-1 | met | `sp002_tc1_*` (2); broken: file mode, fixed-commitment mark. By hand: files `0600`, 27 categories, 171 rules |
| SP-002/TC-2 | met | `sp002_tc2_*` (3); broken: no copy, failure ignored |
| SP-002/TC-3 | met | `sp002_tc3_*`; broken: owner filter of the accounts, of the rule count |
| SP-002/TC-4 | met | `sp002_tc4_*`, e2e with two windows; broken: name not normalized |
| SP-002/TC-5 | met | `format.test.ts`; broken: grouping, no-break space, date |
| SP-002/TC-6 | met | `sp002_tc6_*` (4); broken: check of general before specific |
| SP-002/TC-7 | met | `sp002_tc7_*` (3), real processes; broken: lock ignored, store opened before the bind. By hand: exit 2, the terminal shows the running address, the first keeps answering |
| SP-002/TC-8 | met | `sp002_tc8_*`; broken: `DD MEO` changed to `MEO` |
| SP-002/TC-9 | met in Chromium; **Firefox and WebKit not verified** | `planted-worker.spec.ts` (first proves that the worker works), `sp002_tc9_*`; broken: `Host` and `Origin` with any port |
| SP-002/TC-10 | met | `sp002_tc10_*` (4); broken: deadline, second signal, wait for the runtime. By hand with half a request: see the walk |
| SP-002/TC-11 | met | `sp002_tc11_*`; broken: write permission not looked at |
| SP-002/TC-12 | met | `scripts/secret-scan-test` in the copy: 179 passed; without the UTF-16 decoding 54 failed |
| SP-002/TC-13 | met | `sp002_tc13_*`, `sp001_tc6_a_provoked_panic_*`; broken: panic not contained |

## The product, used as a person would

| Step | Result |
|---|---|
| First start, open the link | Welcome in pt-PT, token gone from the address, only the token in session storage, no request outside the loopback address |
| Empty, only spaces, only a combining accent, 81 characters | The right sentence under the field; what was typed stays (`qa-02`, `qa-03`) |
| Simulated `500` | Generic message, name kept (`qa-05`) |
| Store really held by another program | "A criar…" for 5 s, then the generic message; health `503`; reload shows the message and "Tentar de novo", which recovers (`qa-18`); logged as `store_unavailable` |
| Double click on "Criar conta" | One request, one account |
| Second window, same name with other case, accents and spaces | "Já existe uma conta com esse nome."; after a reload it shows the list (`qa-07`) |
| Reload, unknown address, link to the start | The accounts |
| Ctrl-C, start again, new address | The account is there |
| Bare address, wrong token (SP-001) | "Abra a aplicação…"; the wrong token leaves the address (`qa-04`) |
| Program stopped with the page open (SP-001) | The page does not change by itself; "A aplicação deixou de responder…" at the next session check (`qa-08`). Finding 1 |
| Keyboard only | Skip link, name, field, button, each with a 2 px ring; Enter sends; the focus goes to the main region after creating (`qa-16`, `qa-17`) |
| Dark, 320 px, 768 px, 1920 px, 200% zoom (as a 640 px viewport at double density), forced colours | No sideways scroll, nothing cut, a 78-character word included (`qa-09` to `qa-15`, `qa-19` to `qa-23`) |
| Half a request, Ctrl-C (finding 1 of cycle 01) | Ends in 5.0 s with exit code 0; with a second Ctrl-C, at once. No session file left |
| Second start on the same folder (finding 2 of cycle 01) | Corrected |
| Store with a destroyed header, cut short, or damaged in the middle | Exit 2, `store_unavailable`, file unchanged. Finding 2 |
| Folder that cannot be written | Exit 2, `data_folder_unavailable` |
| Store that cannot be written | Starts and lists; creating gives the generic message, logged as `store_unavailable` |
| Logs of all this | No name, token or path |

## How it looks

The first run is handsome and has a character of its own: the tile wall, one blue button, clear type, and a dark theme as cared for as the light one. The accounts screen is correct and legible but bare: three words and a zero on an empty page, with none of the character of the welcome and nothing to do next. The errors are calm and in the right place. Findings 4 and 5 are what I would improve.

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | usability | medium | po for the wording, then dev-frontend; before or with SP-003 | The advice in the error leads nowhere when the program has stopped. "Tente de novo; se o problema continuar, reinicie a aplicação": after the restart the program has another address, so the old page repeats the same error for ever, and a reload shows the browser's own error page. Expected: when there is no answer, say that the program stopped and that the page must be opened from the new address. The wording is the one SP-002 fixes; the changing port made it wrong. The same holds for "volte a iniciá-la" | Open the first run, stop the program, press "Criar conta", start again, press it again (`qa-24`) |
| 2 | usability | medium | po, architect | A refused start tells a person only `{"cause":"store_unavailable","event":"start_refused"}`: nothing in Portuguese, nothing about what to do. It was finding 4 of cycle 01 (low), found in no later record. Higher now, because it is all she sees when her data is damaged. Only `already_running` has a sentence | Overwrite the first 100 bytes of the store in a test folder and start |
| 3 | defect | low | dev-backend | A name of invisible characters is accepted: U+200B alone gives a row with no name, and "cartão millennium" followed by U+200B is not seen as taken. Reachable by pasting | `POST /api/accounts` with `{"name":"\u200b","type":"checking"}`: 201 |
| 4 | usability | low | po, in SP-003 | After the first account the screen has no next step and does not say that importing comes later. As specified; make sure SP-003 puts "Importar ficheiro" there, as `flows.md` says | `qa-06` |
| 5 | usability | low | dev-ux | Between 640 and 831 px wide, 200% zoom on a laptop included, the strip of tiles shows few and very large shapes, and its white ones melt into the white panel | `qa-12`, `qa-13` |

None blocks: every criterion is met, no data is lost or exposed, and 1 and 2 follow what the spec asks today.

## Pending publication, by the orchestrator after the commit

- `scripts/pipeline` with the real `verify` commands: "no other instance", the smoke check that reads the session files, `deploy.md` and the last line without the token (Behavior 1c).
- First replacement of the instance on port 8765, a version without `session.address`, and the creation of the store in the real data folder.

## Not verified

- Firefox and WebKit: AC-1, TC-9 and every end-to-end test. Not installed here.
- macOS and Windows; a real screen reader (only axe and the accessible names).
- A disk that fills up. A folder read-only by permissions under an ordinary account: this session is root, so the immutable attribute was used instead.
- The publication, as listed above.

## Skipped or deviated

- The full suites were not repeated, as instructed.
- 200% zoom was reproduced by the equivalent viewport, not by the browser's zoom command.

## Only the user can do

- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where those engines are to be verified.

## Verdict

VERDICT: APPROVED
