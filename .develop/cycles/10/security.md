# Security — cycle 10

Date: 2026-12-27. Specs: [[SP-005-excel-files-header-row-and-more-formats]], [[SP-009-group-transactions-by-merchant]], [[SP-021-last-corrections]], [[SP-022-the-last-gate]]. One report for the four and for the hosted workflow. Earlier findings: `cycles/09/security.md`; numbering continues at C27.

## Scope

Cycle: `git diff HEAD`. It was copied, built (release) and run on invented data in temporary folders. At the end, every file of `backend`, `web`, `scripts`, `.github` and `contracts` was still the same as the copy. The default data folder was not opened. The five private files were read by one script that prints counts only.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty: **it gave no findings and proves nothing here**. Its method and the checklist of the role were applied by hand, without its sub-tasks. It also leaves out memory exhaustion, which is the main subject of this cycle.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | passed; 1062 staged, 3 changed, 0 untracked, 2239 of the history |
| dependencies | `sh scripts/dependency-audit` | passed; advisories, licences and sources ok; npm none |
| workflow | `node scripts/workflow-test.mjs` | 87 passed |
| criteria | `node scripts/criteria-check.mjs` | 86 of 86 |

New direct dependencies: calamine, zip and, for tests, rust_xlsxwriter. All three are in the approved list.

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C27 | low | `backend/app/src/importing/spreadsheet_reader.rs:143` (`measure_archive`) | A small `.xlsx` ends the program, inside every limit. The library copies one long text for each item that points to it: the name of a font or a format code for each cell format, the path of a sheet for each sheet. `styles_bytes` (10 MB) does not stop the first two, and nothing looks at the third. The note of T-015 gives 747 MB as the most an `.xlsx` takes; that is not so. | A crafted file of **2 kB takes 2.5 GB; one of 3 kB ends the program** at a limit of 4 GB (table below). Same effect as C28. | Without a dependency, in the walk that already reads every byte: refuse an attribute value over 1 000 characters, more than 65 490 cell formats (about the limit of Excel) and more than 1 000 sheets. Not by the name of the part: the file chooses the name of its workbook. Tried by building files at these limits: 144 MB with values of 1 000 characters, 520 MB with 4 000. The longest value in our `.xlsx` fixtures has 87. Tests with the two files of this report. | dev-backend |
| C28 | low, **risk accepted** | `spreadsheet_reader.rs:111` (`read_xls`); board 78 | The same in an `.xls`: the text is copied into each cell before the library counts cells. | See "The decision on `.xls`". | None now. | none; board 78 can be closed as accepted |
| C29 | low | `backend/app/src/platform/session.rs:26` (`lock_instance`), `store.rs:32` | The lock stays in the data folder and does not follow the real file. Two data folders whose stores are links to one file have two programs open on it. | Nobody but the person can make it, with two folders and two links by hand. **Reproduced**: both start; importing at the same time, some imports answer 500 `store_unavailable`; one after the other, all pass. The store was whole every time (`integrity_check`). | None needed for the owner. If touched again: take a second lock beside the real file. SP-021 asks only for the journal, the copy and the permissions. | dev-database, when convenient |

### Observations, not findings

- A store that is a link to a file of **another program**: a text file is refused and stays the same; a SQLite database of something else gets our tables added, and its own rows stay, also after "delete everything". Files beside the real one named `…-journal` and `….before-migration` are closed to other accounts (0600) even when the start is refused. Only who can write in the data folder can plant this.
- When memory runs out, the log has no event: only the line of the system, `memory allocation of N bytes failed`, with no content.
- A line above the table with three words and no digits, such as a holder's name, can appear among the header lines to choose from. SP-005 accepts it; it is not stored or logged.
- `workflow-test.mjs` does not refuse changes in the name of the workflow, `concurrency`, the order beside comments, or which `paths` start a run. None can deliver an untested file; a path left out only means that no new file is made.

## 1. Spreadsheets from strangers

Real process, one file at a time, address space limited to 4 GB (5 GB for `.xls`). "Ends" means that the process aborted for lack of memory **at that limit**.

| File | Size | Memory | Answer |
|---|---|---|---|
| Archive that inflates to 300 MB; 1 500 entries; a cell at the last row and column | 1 to 300 kB | 8 MB | `file_too_large` |
| 5 000 000 cells | 197 kB | 365 MB | `file_not_readable` (no table in it) |
| Four of these at once | | 1.4 GB | four answers, still working |
| 6 000 000 shared texts | 149 kB | 147 MB | read |
| One text of 90 MB | 91 kB | 369 MB | `file_too_large` |
| XML 5 000 000 levels deep | 15 kB | 51 MB | `file_not_readable` |
| Entities that multiply; an entity that names a file of the computer | 1 kB | 8 MB | `file_not_readable`, nothing read |
| Encrypted container, web page, cut archive, random bytes | | 8 to 9 MB | `file_type_not_accepted` |
| Only a hidden sheet; `.xls` with a password; sheet position past the end | | 8 MB | `file_not_readable` |
| 9.9 MB of empty formats | 16 kB | 304 MB | read |
| **Font name × formats**, part of 400 kB · 1 MB | 2 · 3 kB | **2.5 GB · ends** | C27 |
| **Format code × formats**, part of 400 kB | 2 kB | **2.3 GB** | C27 |
| **Path × sheets**, parts of 400 kB · 1 MB | 2 · 3 kB | **2.4 GB · ends** | C27 |

- **Afterwards.** After every file the program answered `health`, or had ended and started again at once. The store had the same content and passed `integrity_check` every time, also through `POST /api/imports`. Seven times a file that ends the program was sent beside an import of 49 000 rows: the import was whole.
- **What she sees when it ends**, in Chromium: "A aplicação deixou de responder. Abra o Classificador-Bancario outra vez…", and to confirm whether the movements came in before importing again. True and enough.
- **Left behind**: nothing in the data folder or in the temporary home; an entry named with `../` writes nothing.
- 3 000 files with bytes changed at random (`.xlsx` and `.xls`): no end, no 500, 75 MB at most.
- Both epochs give the same day for the same date. Day 60, a negative number, `1e300`, `NaN` and infinity are `date_unreadable`.
- Formulas, links and a macro part: only the stored value is shown; `=HYPERLINK(…)` stays text.

## 2. The decision on `.xls`

**Reproduced.** 722 kB (32 000 characters in 50 000 cells): 3.07 GB in 1.4 s, then refused. 5.4 MB: ends, here at 5 GB instead of 7. **It is worse than reported**: several sheets may point to the same cells, so 26 kB take 1.9 GB, and **55 kB end the program** at 5 GB.

**Real severity: low.** Someone has to build the file on purpose and get her to import it as a statement; a file of her bank does not do this. No data is lost, shown or sent. The cost is the program closing and, without a limit, a computer that slows down or has other programs closed for a moment.

| Way, without a new dependency | Closes it? | Cost |
|---|---|---|
| Smaller size limit for `.xls` | **No.** 55 kB is the size of a true statement | One line, for nothing |
| Fewer cells (`max_cells`) | **No.** It is counted after the texts of each sheet were copied | One line, for little |
| Reading the container ourselves | Only if all of it is read: header, chain of sectors, texts, cells and sheets. The header alone says nothing of this | An estimated 200 lines that read hostile bytes: more risk than it removes. With `cfb`, fewer, but still a second reader |
| Memory limit of the process | Not everywhere: needs `unsafe`, which the project forbids, or a dependency; to our knowledge macOS does not enforce it | Not proportional |
| Child process | It would save the program, not the memory, unless it is limited too | The largest: a second way to start, on three systems |

**Recommendation: accept it, as architecture 5.1 does, and do not ask the owner for `cfb`.** Cost: none. What closes the whole class, `.xls`, `.xlsx` and whatever comes, is a reader in a process of its own with limits, already a condition before publication (architecture 7.5). C27 is worth correcting because there it is cheap.

## 3. Text from files

Descriptions, a file name and header cells with HTML, `javascript:`, an address, `{count} {name}`, a direction character and a formula, through twelve screens in Chromium:

- All shown as text: no element, dialog, or request to another address.
- **Titles**: always fixed ("Grupo", "Importar"). **Addresses**: only identifiers, months and fixed values; 0 markers in all addresses visited.
- **Log and output**: 0 markers of descriptions, names or file names, and no token.
- Header lines: digits hidden. A line with four or more is not offered, tried also with full-width, Arabic, superscript and circled ones. Refusals quote nothing of the file.
- `GET /api/reports/groups`: 401 without the token, 403 with another `Host`, 422 for an unknown parameter or value.
- **Injection in what is exported**: not applicable. The product exports nothing.

## 4. The store as a link

**C26 is closed.** 30 deletions of an account killed with the journal in use beside the real file: with an earlier backup put in its place, 15 of 15 opened with exactly the backup; with its own store, 15 of 15 whole, before or after.

| Case | Result |
|---|---|
| Relative link; "delete everything" | 0 markers in the real file; no journal or copy beside it or beside the link; the link stays |
| Journal, copy and `.partial` that are links to a victim file | The links go; the victim keeps its content and its 644 |
| Link that leads nowhere, or to itself | Replaced by a new store in the folder |
| Link to a folder, or to a text file | Refused; content untouched |
| "Definições" | Shows the folder of the real file |
| Lock | Does not follow: C29 |

## 5. Personal data

- **Private files against the change**: 455 fields and 58 numbers and names compared with every added line and the eight spreadsheets. New matches: **0**. (16 dates and 7 texts that the repository already had.) With one field and one number planted on purpose, both were found.
- **Spreadsheets**: no author, company or last editor; dates of creation set to 1 January 2026.
- **The seven images**, looked at one by one: invented holders and shops, round or invented values, one real brand (a supermarket) with an invented movement. No account number or name; no metadata. **No personal data found.**

## The hosted workflow

`.github/workflows/program.yml`, `scripts/workflow-test.mjs`, `scripts/criteria-check.mjs`, `infra.md`.

| Question | Answer |
|---|---|
| New permission, secret, action or artifact | None. `contents: read`; the same three actions, by commit; the untested files for one day and the two final ones |
| Something from a pull request | Cannot start it: `push` to `main` and by hand only |
| A test's name run as a command, or in the file | No. The last step, taken from the file and run here with a name holding `$(…)`, backticks and quotes: printed as text, nothing ran. A line outside the form of a result does not reach the summary |
| Can a test change the delivered file | No. `deliver` takes what `build` made and compares its SHA-256 with the value of that job |
| A failed, cancelled or timed-out job that delivers | No. `deliver` needs `build` and `test` and has no `always()`, so GitHub skips it unless both succeed. The new `always()` is only on the last step of `test`, which cannot turn a failure into a success. A failure inside a pipe counts (`pipefail`), also in the measured step |
| Private in the summary | No. Measures, results, and names of tests, all from the public repository and invented data. The token (64 hexadecimal digits) is hidden before it is written |
| Do the fingerprints refuse a planted change | Yes. 1 929 changes made by a script, line by line (removed, repeated, added to, altered, swapped): 1 700 refused. The 229 accepted were read: comments, and the harmless parts named in the observations. **None changes a step, a job, a permission, an action or a condition** |

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C10 (low) | **closed** | A line with four digits or more is neither taken for the header nor offered, in five kinds of digits; that names not known are not remembered was seen in the diff and not tried here |
| C26 (low) | **closed** | Section 4 |

## Not verified

- Windows and macOS: the program, a store that is a link, and what those systems do when memory runs out without a limit.
- The workflow on GitHub itself: a real cancel or time limit there. The skipping of `deliver` is read from the file and the rules of GitHub.
- Firefox and WebKit. Spreadsheets written by Excel or by a bank.
- The limit of 20 seconds with the real process: no file of this audit reached it.
- The correction proposed for C27, as code: only files at its limits were measured.

## Skipped or deviated

- The 5.5 MB `.xls` was limited to 5 GB instead of 7, to spare the shared machine.
- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- The copy and its data, all invented, stay in `/tmp/sec10.IFB8Fc`. The programs started here were stopped.

## Only the user can do

- None. No new dependency has to be approved.

## Verdict

Three findings, all low: C27 to correct when possible, C28 accepted, C29 when convenient. Nothing reaches `security.block_on: high`. This covers the change and the workflow.

First look: approved. The verdict in force is the last line of this file.

## Second look

2026-12-27. Only the correction of C27 (`spreadsheet_reader.rs`, `settings.rs`) and the answer about C29. Built (release) in the copy of the first look, with the two files as they are now in the main tree; process limited to 4 GB. The only other change of code since then, in the wait of one test of the interface, was seen in the diff.

### C27: closed

| Tried | Result |
|---|---|
| The three hostile files of the first look | `file_too_large`, 9 MB at most |
| The same in UTF-16, both orders, with and without its mark | Refused, 10 MB at most. The library does not read UTF-16 parts: an honest one was refused before the correction too |
| Another encoding declared (ISO-2022-JP) to hide where a value ends | Not decoded by the library: 13 MB, nothing copied |
| Another folder, another name for the workbook, `XL\STYLES.XML`, prefixes, single quotes, quotes in a comment and in CDATA | Refused, 9 MB; the same package with honest content opens |
| Other things that go with each sheet: a folder of 60 kB, an identifier of 60 kB, 1 000 names of 90 kB | 8, 10 and 181 MB, refused as not readable |
| Other things that go with each cell: 60 MB of spaces as a shared text in 1 000 000 cells | 130 MB, 0.9 s |
| Exactly at the limits: two texts of almost 2 000 bytes and 65 490 formats | 266 MB, read |

In the source of the library, what is copied for each format is the font, its fill, its border and its format code; only the name of the font and the code are texts, and both are in `styles.xml`. What is copied for each sheet is the path, from a `.rels`, and the folder. All are limited now. No way round was found.

**Honest workbooks still open**: 49 000 movements, 18 002 formats, 500 fonts, 201 sheets and a link of 2 000 characters, written by openpyxl, and the same saved again by LibreOffice: every row readable, 34 MB, 0.4 s, as before the correction. The four spreadsheets of `web/e2e/fixtures` too. The longest tag in those styles has 208 bytes, against the limit of 2 000.

### C29: accepted as low, left open

Only the person can set it up, by hand, and the store was whole in every test. The reason that is enough is the second one: a lock file beside the real store would be a new file in a folder of hers, and would stay after "delete everything". The reasons about the locks of SQLite are plausible and were not tested here. SP-021 does not ask for it.

### Not verified

- A workbook saved by Excel itself, Windows and macOS.
- The four `c27_*` tests and the suites were read or taken from T-015, not run again.

### Skipped or deviated

- None.

### Only the user can do

- None.

### Verdict of the second look

C27 closed. C28 accepted, C29 accepted and open, both low. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
