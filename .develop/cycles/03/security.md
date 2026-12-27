# Security — cycle 03

Date: 2026-12-27. Spec: [[SP-003-import-a-csv-statement]]. Earlier findings: `cycles/02/security.md` (C5–C8); numbering continues at C9.

## Scope

Cycle: the staged diff (99 files) on top of `52b1690`, plus the unstaged change of `.gitleaks.toml`. The product was built (release) in a private copy and run on a temporary data folder and a free port. At the end the sources, contract, scripts and `.gitleaks.toml` were still equal to the copy tested. Only invented data was used; the real samples were not opened.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty and **it gave no findings and proves nothing here**. Its method was applied by hand to the staged diff, with the role's checklist and tests on the running product.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 443 staged, 16 changed, 1 untracked, 586 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; database `3efcfee5` of 2026-12-27; advisories, licences, sources ok; npm (high and above) none. One warning: `chrono` is unmaintained (RUSTSEC-2026-0543), only through the test library `axum-test` |

New direct dependencies: `csv` 1.4.0, `encoding_rs` 0.8.44 and the `multipart` feature of axum (`multer` 3.1.0). All three are on the approved list. No new npm package in the diff.

## What was exercised

| Test | Result |
|---|---|
| Both routes: no token, wrong token, token in the query; foreign, absent, `null` and other-port `Origin`; foreign `Host` | 401 or 403 every time |
| Path variants (final `/`, encoded letter, double `/`, upper case) and other methods | none reaches the import; the 16 kB limit applies to the variant tried (413) |
| Answer headers of the preview | policy, `nosniff`, `no-store` and the others present |
| Size: 10 MB + 1 byte; 1 GB declared; 200 MB in chunks without a length | 413; the last connection was cut after about 10.8 MB sent |
| Parts: missing, repeated, 5 and 5 000 parts, cut body, empty body, mapping over 4 kB, deeply nested, unknown or repeated keys, SQL in the account | 422 or 404 with fixed codes |
| Multipart: 10 MB of part header without end, 10 MB before the first boundary, near-boundaries repeated over 10 MB, 10 MB account identifier | 422, 422, 413, 404; at most 0.74 s |
| 22 hostile contents, 20 as previews and 2 as imports: 10 MB of one character, 50 000 lines of 100 fields, a quote left open on every line, 50 possible headers of long texts, characters that expand | all answered; slowest 3.43 s |
| 3 000 random files in five encodings | 0 panics, nothing on standard error |
| 3 heavy previews at once | 1.2 to 1.9 s; the account list answered in 0.03 s meanwhile |
| Connection dropped half-way through the upload | the product keeps answering |
| Account number, holder, opening and closing balances, row balance, footer (invented, UTF-16 file) | after an import: 0 times in the bytes of the store (UTF-8 and UTF-16) and 0 in its columns. A similar file: 0 times in the logs, which also have no cell, header, file name, account name or token |
| `header_row` pointed at an account line | `mapping_invalid`; the line is not returned |
| Files opened during an import (`strace`) | only the store's journal, in the data folder, removed at the end. Temporary folder empty; modes 700 and 600 |
| Interface in Chromium: HTML, script, SVG, `javascript:`, formula and direction characters in the file name, header and cells, up to the result | 0 dialogs, 0 elements injected, no direction character outside `<bdi>`, no request to another address; browser storage holds only the token |

A search for `00000000000` in the store does match, but the match is the end of the fixed owner identifier. With another number (`10203040506`) there is none.

SQL uses bound parameters and the queries are limited to the owner (read in the code). The optional `real_samples` test prints positions and counts only (read, not run).

### Screenshots

All 17 staged images were looked at. Descriptions say "INVENTADO" or are the test's own; the row balance is the constant 4321.01; the account "Conta à ordem CGD" and "COMPRA 4821" are literals of `web/e2e`. No account number, holder, token or address is shown. **No personal data found.**

### The `card-number` exception (`.gitleaks.toml`, not staged)

Needed, and limited to one rule: the 9 matches in `.develop/board/index.html` are decimals of the 3D library, and with a test card and an IBAN planted in it the IBAN was still refused. It is wider than needed: see C9.

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C5 (low) | **open** | Unchanged: `AGENTS.md:13` names only the guard, no git hook is installed, and `plan.md` records it as in no spec. The fixture half has nothing to protect now: both fixture folders are empty |
| C6 (low) | **partly closed** | File and account texts are now isolated with `<bdi>`, checked in the browser for the file's texts. Names with control, direction or only invisible characters are still accepted (code unchanged); planned in SP-015 |
| C7 (low) | **open** | `backend/app/src/platform/store.rs:26` unchanged; planned in SP-015 |
| C8 (low) | **closed** | `font-src 'self'` is in architecture 7.4 and ADR 0007, equal to the policy the product sends |

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C9 | low | `.gitleaks.toml:35` | The exception covers any card number, anywhere in two files. **Reproduced**: the usual 16-digit Visa test number, planted in either passes. `team/board/index.html` has no match and needs no exception, and the comment is not true today: the two files differ (71 kB and 1.7 MB). | A card number that reaches the board page is pushed to the public repository. Unlikely: project data goes to `state.js`, which stays covered. | Only `.develop/board/index.html`, with `condition = "AND"` and the 9 exact values as `regexes`. Tried in a copy: the real page passes, planted cards are refused in both files. Correct the comment. | infra |
| C10 | low | `backend/core/src/importing/table.rs:100` | When no header name is recognised, the first line with three filled fields followed by one of the same length is taken as the header. In a file that pads its account lines with separators, that is an account line. **Reproduced**: `EXTRATO;<number>;EUR;;` gives the account number as a column name and the balance as a sample row, against S-001/AC-14 ("none of those lines is shown"). Not stored or logged in this preview. | No attacker: the person sees her own account number on the screen, for example while sharing it, and cannot choose the right header. Files of the bank seen so far are not affected. | Without known names, prefer a candidate followed by a row with a readable date and amount; or state the exception in the spec. Before other banks are supported (SP-005). | architect, dev-backend |

### Observation, not a finding

- **Memory.** A hostile file inside every limit (10 MB, 49 000 rejected rows of 100 fields) took the process to 827 MB in one import, with an answer of 21 MB; three heavy previews at once reached 988 MB. About 500 MB stayed with the process after the first. Nothing limits simultaneous imports, but only the holder of the token can start one, and architecture 5.1 accepts memory exhaustion as not contained. To be bounded before publication (7.5) and measured again for spreadsheets (SP-005).

## Not verified

- Personal data by comparison with the real files: they were not opened, as instructed. The judgement on the screenshots rests on their content and on the test sources.
- Firefox and WebKit; macOS and Windows.
- That the board page is an unchanged copy of the published plugin: there was no original to compare with.
- A panic of the reader in the running product: none could be provoked; its containment has a unit test, which was read.
- Moderate and low npm advisories: the approved command reports from high up.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- `.gitleaks.toml` and the new board page are not staged, so the exception was judged from the working folder.

## Only the user can do

- None.

## Verdict

2 new findings: 0 critical, 0 high, 0 medium, 2 low. From cycle 02: C8 closed, C6 partly closed, C5 and C7 open, all low. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
