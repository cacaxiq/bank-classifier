# Security — cycle 02

Date: 2026-12-27. Spec: [[SP-002-store-starting-data-shell-and-first-account]]. Earlier findings: `cycles/01/security.md` (C1–C4) and `security/foundation.md` (F1–F3); numbering continues at C5.

## Scope

Cycle: the staged diff (152 files) on top of `580f928`. The release executable of 01:48 was run from a private copy (no source file was newer), on temporary data folders and free ports. The instance on port 8765 and its folder were not touched.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty again and **it gave no findings and proves nothing here**. Its method was applied by hand to the staged diff, with the role's checklist and tests on the running product.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 356 staged, 4 changed, 0 untracked, 366 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; database `3efcfee5` of 2026-12-27; advisories, licences, sources ok; npm (high and above) none. `chrono` remains only through the test library `axum-test`; it is not in the executable |

New direct dependencies: `rusqlite` 0.44.0 (SQLite 3.55.0 compiled in), `time`, `@types/react`, `@types/react-dom` (development). All are on the approved list.

### Personal bank data

Script over the index, the changed files, the history and the commit messages, against the 5 real files (234 descriptions, 143 digit runs of 6 or more, 675 amounts). Counts only:

| What | Hits |
|---|---|
| Account numbers, references, long digit runs | 0 |
| Date, description and amount of one real row together | 0 |
| Description near its own amount | 1 distinct pair: one word and a round amount, already in the planning commit |
| Distinct descriptions found | 7, all made only of generic banking words |
| Starting rules (171) equal to a whole real description | 3, generic; no rule has a digit |
| Names of the real files | 0 |

**No personal bank data found.** The 8 staged screenshots were looked at: invented data only.

## Earlier findings

| # | State | Evidence in the running product |
|---|---|---|
| C1 (medium) | **closed** | Chromium, own stand-in server: a worker planted on the first address controlled that address; the second start had another port, the worker saw 0 requests and no token. With `BANK_CLASSIFIER_PORT` fixed to that port the worker still takes control: the residual risk accepted in ADR 0015 and explained in `infra.md` |
| C2 (low) | **closed** | 21 second starts on one folder, one with the port set: all exit 2, every file unchanged, the first instance still answers its token. 8 simultaneous starts on a new folder, 15 times: always exactly one instance, with complete starting data |
| C3 (low) | **closed** | Modes 777, 1777, 755, 750, 722 are reported, without the path; 700 and 711 are not |
| F1 (medium) | **partly closed** | The scan covers staged, changed and untracked files. Nothing makes it run before a commit: remainder in C5 |
| F2 (low) | **closed** | Each of the 5 real files, renamed to `.txt` and without extension, untracked and staged only, in a private clone since removed: refused 20 times of 20 |
| F3 (low) | **closed** | `git check-ignore` ignores `.csv`, `.XLS`, `.xlsx`, `.env`, `.env.local`; not in the fixture folders |

## What was exercised

| Test | Result |
|---|---|
| Permissions, started with `umask 000` | folder 700; store, journal, lock and session files 600; pre-migration copy 600 even when the old copy was 666. A symbolic link in place of the copy or the token is replaced, its target untouched |
| A second system account (`nobody`) | cannot list the folder or read token, store or process environment; API 401 |
| Account names: HTML, script, SQL, NUL, line breaks, escape codes, bidirectional, 80 and 81 characters, 15 000 characters | stored unchanged or 422; never executed; 0 elements injected, 0 dialogs; store intact. See C6 |
| Bodies: broken UTF-8, lone surrogate, deep nesting, wrong types, extra `id` and `owner_id` | 422; the extra fields are ignored |
| Error bodies and logs, also with the store destroyed while running | fixed codes only (422, 409, 500, 503); marker text, token and folder path 0 times in the logs |
| Token, `Host`, `Origin` on the new routes; path tricks; `Content-Length` with `Transfer-Encoding`; 20 kB bodies | 401, 403; page without data or 401; one answer; 413 |
| Another web page: read, health, `no-cors` post, frame | all blocked; no account created |
| Stop with 4 half-sent requests | exit 0 after 5.03 s; a second signal ends it at once; new connections refused; session files removed |
| Stop during writes from 6 clients | 718 confirmed accounts, 0 missing; integrity check ok |
| Content security policy, in the page | inline and foreign script, inline style, `eval`, image, font, connection, socket, worker, frame, object, form and base: blocked. Own fonts load; no violation in normal use |
| Terminal | token shown only in a terminal, never in a log line; a second start hides it when the folder is open to others |

SQL uses bound parameters everywhere and every query is limited to the owner (read in the code).

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C5 | low | `AGENTS.md:13`, `.develop/team/scripts/guard-commit.sh`, `scripts/secret-scan:122` | The scan before a commit depends on memory: the rule of every session names only `guard-commit.sh`, which does not look for bank data. **Reproduced**: a real statement staged as `note.txt` passes the guard (exit 0). Also, inside the fixture folders a statement is judged only by the numbers in it: 1 of the 5 real files, as `.csv` there, passes the scan (exit 0). | A renamed export, or a real one used as a fixture in SP-003, is committed and pushed to the public repository. | Run `scripts/secret-scan` from the commit step itself (a git hook or the guard). For fixtures, require proof that they are invented, such as a marker or a list of approved checksums. Before SP-003 adds fixtures. | infra |
| C6 | low | `backend/core/src/importing/account.rs:41` | Names made only of invisible characters (U+200B, U+202E, U+FEFF) are accepted, as are control and bidirectional characters. **Reproduced**: rows without a visible name; `abc[U+202E]gpj.exe` reads `abcexe.jpg`. | Only the person can create names today, by pasting. An account that cannot be told apart matters when choosing where to import or what to delete (SP-003, SP-014). | Refuse control and bidirectional control characters and names with nothing visible, with `validation_failed`; isolate the direction of names and, from SP-003, descriptions when shown. | dev-backend, dev-frontend |
| C7 | low | `backend/app/src/platform/store.rs:26` | A store file that already exists keeps its permissions. **Reproduced**: a 644 file stays 644, with no warning when the folder is 700. | A store restored from a copy, in a folder later opened to others, can be read by other accounts. | Set the store file to owner-only at every opening, or report it like the folder. | dev-backend |
| C8 | low | `.develop/architecture.md` 7.4, `.develop/adr/0007-protect-the-loopback-api-from-other-web-pages.md:44` | The recorded policy lacks `font-src 'self'`, which the product sends. The addition itself is safe. | None directly; a later check against the record would be wrong. | Add it to both records. | architect |

## Not verified

- C1 in Firefox and WebKit (not installed).
- macOS and Windows: permissions, choice of port, lock.
- A panic inside a handler: no route of the product panics; covered by a business test, not run again.
- `scripts/pipeline` from start to end: read, not run.
- Moderate and low npm advisories: the approved command reports from high up.
- Paraphrased or altered real rows: the search compares text.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- Compressed files are not searched by the scan (a `.gz` of a real statement passes); recorded for `.xlsx` in `infra.md`, not counted as a finding.
- Screenshots `qa-*.png` appeared during the audit; they are not staged and were not audited.

## Only the user can do

- None.

## Verdict

4 findings: 0 critical, 0 high, 0 medium, 4 low. Of the six earlier findings, five are closed and F1 is partly closed, its remainder carried as C5. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
