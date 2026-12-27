# Security — cycle 08

Date: 2026-12-27. Specs: [[SP-019-corrections-after-the-card]], version 2, [[SP-012-monthly-report]], version 6, [[SP-013-evolution-over-time]], version 7. One report for the three. Earlier findings: `cycles/07/security.md` and `security-workflow.md`; numbering continues at C22.

## Scope

Cycle: the staged diff (105 files). The staged files were exported to a private copy, built there (release) and run on two temporary data folders, with invented data only. The real samples were not opened. At 12:17 UTC the staged files were still the ones tested.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty: **it gave no findings and proves nothing here**. Its method and the checklist of the role were applied by hand, without its sub-tasks.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 894 staged, 22 changed, 1 untracked, 1700 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; advisories, licences and sources ok; npm none |

No manifest or lock file is in the diff: no new dependency.

## What was exercised

### The read routes

`/api/reports/months`, `/summary`, `/evolution` and `/api/transactions`:

| Test | Result |
|---|---|
| No token, wrong token, another scheme | 401 on the four |
| `Host` of another site, without the port, absent | 403 on the four |
| `POST`, `PUT`, `DELETE` with a token; `POST` from another origin | 404; 403 |
| `GET` with a foreign `Origin` and a valid token | 200 as designed (only changes need `Origin`), with no cross-origin header: another page cannot read it, nor send the token |
| 18 hostile values in each of the 19 parameters (quotes, SQL, `%00`, wrong months, 7 000 letters, a path), and each repeated | 422, except valid forms: a UUID in braces or as `urn:uuid:`, which are rewritten to the usual form, and `true` for the boolean |
| Unknown parameter; `limit` 0 and 201; `offset` over 32 bits | 422 |
| Evolution: 61 months, upside down, years 0000 and 9999 | 422 over 60 months; at most 60 points; no failure at the ends of the calendar |

SQL: every value is a bound parameter. What is written into the text of a query is fixed text of the program, or a number of `?` (`backend/app/src/reporting/store.rs:197`).

### Cost of the widest request

| Data | Summary of everything | Evolution, 60 months | A group | Preview of a file |
|---|---|---|---|---|
| 20 000 movements, 12 accounts, 60 imports | 0.19 s | 0.17 s | 0.15 s | 0.06 s (1 708 rows) |
| 200 000 | 3.5 s | 2.9 s | 2.1 s | not measured |
| 210 000, of which 10 000 with 1 800 letters | 4.3 s | 4.0 s | 3.7 s | 2.3 s (49 999 rows) |

Requests are answered one after the other: 8 summaries at once on the last store took from 5 to 39 s. It needs the token and ten times the volume of the requirement: not a finding.

### Owner and group identifier

A second owner was written by hand into the store, with an account, a category, an import and the same descriptions.

- Nothing of it changed a summary, a list of months or an evolution. Its account gives an empty list. Its category gives 422, the same as an unknown one.
- The group identifier is the random identifier of one movement. It reveals nothing without the token. The one of another owner and one that does not exist get the same 404. A group never brought a movement of the other owner.
- The key of the group is not sent; the name of the group is, in the answer only.

### Addresses, history and storage

Chromium with a profile on disk: every link of the report, every month, account and category of the filters, the import warning. 77 addresses in the history.

- They hold identifiers, months and fixed words. **No description, name or amount**, and none in the titles of the pages. Marks put in descriptions, accounts, files and a category, and an amount shown on the screen: 0 in all the files of the profile.
- Local storage and cookies: empty. Session storage: the token only. State of the history: no data.
- The token is in the history and in the files of the open session: C17, accepted.
- What a person types by hand in `category_id` or `account_id` is sent to the API as typed and refused there (422); it is not logged.

### Text drawn on the screen

Descriptions, a category, two accounts and a file with HTML and with characters that change the direction of the text, shown in the report, the evolution, the list, the filters and the new warning: all as text. No element created, no dialog, no request to another address, no violation of the content policy. Nothing from the bank is drawn inside a chart: only months, amounts and a date; the name of a category is in the label of the image, as an attribute. No raw HTML is inserted in `web/src`.

The warning shows the names of the other account and of its file to the person who holds the token, which already lists both. The confirmation is checked again at the import: without it, 409 and nothing stored.

### Logs

1098 lines: 0 marks, 0 tokens, no query. Route, status, code, counts and identifiers only.

### Screenshots

**The 8 staged images: no personal data found.** The amounts and movements are invented, as in `web/gallery/report-data.ts` and `web/e2e/year.ts`. "CGD" and "CONTINENTE MATOSINHOS" are real brands with invented movements, used in the project in earlier cycles. No account number, holder, token or address, and no metadata.

**The 4 that QA added meanwhile (`qa-*.png`, not staged): origin not verified.** No account number, holder, token or metadata in them. But QA also used the real files of the owner in this cycle, and three of these images have the shape that `qa.md` gives for those files: twelve months, 8 older card payments, about half uncategorized. `qa.md` says that its tests by hand used invented data and that the real files were used without screenshots; the script that made the images is no longer there to confirm it. The repository is public: **QA confirms, image by image, that the data is invented before they are committed**; without that, they stay out.

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C22 | low | `web/src/screens/evolution/range.ts:15`; `backend/core/src/importing/row.rs:112` | A statement may bring any year from 0001 to 9999, and "De" and "Até" list every month between the first and the last. **Reproduced**: a file of three rows, dated 0001, 2026 and 9999, is imported with no warning; "Evolução" then has 240 000 options and takes 4.9 s to open, and its default range is the year 9999, at zero but for one movement. It is finding 61 of the board, which there needs a typed address; here a file is enough. | A damaged or prepared file makes the screen slow and hides the real months until that import is deleted. Nothing is read or lost. | Refuse, as an unreadable row, a date outside a reasonable range (for example 1970 to next year); and list only months with data, or a limited number of them. | architect, dev-backend, dev-frontend |

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C10 (low) | **open**, planned in SP-005 (T-051) | `backend/core/src/importing/table.rs` is not in the diff. Reproduced: `EXTRATO;<number>;SALDO <amount>;;` is still taken as the header and shown in the preview. Findings 18, 20 and 22 of the board are of the same family |
| C17 (low) | **accepted; the text is right now** | `web/src/api/startup-token.ts:19` and revision 14 of the architecture say that the history keeps the address, also when it is synchronised. One case is not written there: another account of this computer with the same synchronised browser, while the program runs |
| C20 (low) | **closed** | In the private copy, six changes of the workflow: U+0085, U+2028, a suite whose failure is ignored, the Rust suite only echoed, no Intel Mac, no comparison of the hash. All six were refused by `workflow-test.mjs`, which passes on the file as it is |
| C21 (low) | **closed**, by reading | `scripts/check-program.mjs:534` asks for `GITHUB_ACTIONS=true`, and line 538 refuses any `BANK_CLASSIFIER_*` setting |
| Board 16 (medium) | open, not of this cycle | An unquoted separator; not tested again |
| Board 57 (low) | open, SP-014 | A copy restored on a Mac; not testable here |

## Not verified

- Where the figures of the 4 images of QA come from (Screenshots, above).
- Firefox and WebKit, with their history and storage: not installed here. Windows and macOS.
- Personal data by comparison with the real files: they were not opened, as instructed.
- A real second owner: the product has one; the other was written into the store.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- The copy, the browser profile and the data folders, all with invented data, were left in `/tmp/sec08.jifGYp`, as instructed. The two programs started here were stopped.

## Only the user can do

- None.

## Verdict

1 new finding, low: C22. Nothing reaches `security.block_on: high`. The verdict is on the staged files; the 4 images of QA are committed only after the confirmation asked for above.

VERDICT: APPROVED

## Answer of the orchestrator

The four `qa-*.png` were looked at one by one and compared with the owner's files by a script that prints only counts: the files hold no month of 2025, which three of the images show; none of the 12 figures checked is an amount or a monthly total of the files; the two places named are not in them. The images hold invented data.
