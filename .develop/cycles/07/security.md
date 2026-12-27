# Security — cycle 07

Date: 2026-12-27. Specs: [[SP-007-remembered-mapping-duplicates-and-import-history]], version 8, [[SP-011-credit-card-accounts-and-internal-transfers]], version 7, [[SP-018-corrections-before-daily-use]], version 1, and [[SP-017-a-program-the-owner-can-open]], version 1. One report for the four. Earlier findings: `cycles/06/security.md` (C10, C14, C15); numbering continues at C16.

## Scope

Cycle: the staged diff (116 files). Of SP-017, T-065 to T-067 are code; T-068 and T-069 are not started, so **their plan was reviewed** (SP-017 Behavior 12 to 14, ADR 0018), not a workflow. The staged files were exported to a private copy, built there (release) and run on temporary data folders, with invented data only. The real samples were not opened. At the end (09:28 UTC) the staged code was the same as the code tested.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty and **it gave no findings and proves nothing here**. Its method and the role's checklist were applied by hand, without its sub-tasks.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 814 staged, 18 changed, 1 untracked, 1458 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; advisories, licences and sources ok; npm none. Known warning: `chrono` unmaintained, only through the test library `axum-test` |

No manifest or lock file is in the diff: no new dependency.

## What was exercised

### The page with the token, and the command that opens it

On Linux the product opens nothing. A second build, in the private copy, had one line changed so that Linux ran a script of the audit through the product's own code. The real `open` and `explorer.exe` were not run.

| Question | Result |
|---|---|
| Who can read `session.html` | 600, folder 700, also with umask 0. Another account (uid 65534) could not list the folder or read the log. With the folder open to others (755, 770) nothing is opened and the second start does not show the token. With 711 or 701 it opens: others can pass through the folder, but its files are 600 |
| For how long | Removed when the program stops (Ctrl+C, window closed). After `kill -9` it stays, with a token that is already useless, until the next start removes it. The old token on a new instance: 401 |
| In backups | A copy made while the program runs holds the token of that run; useless once it stops |
| In the browser | Session storage: the token, as designed. Local storage: nothing. **History: the whole address stays (C17)** |
| Arguments | One: the path. Neither token nor port. No shell |
| 8 folder names: spaces, both quotes, `$(…)`, backticks, `;`, a leading `-`, a comma, a line break, accents | Each arrived whole, as one argument; nothing was executed |
| Page | No script, address escaped, `no-referrer`; no request to another address |

### Window, second start, log, port

| Case | Result |
|---|---|
| Second start | code 2, the page of the first is opened, every file of the folder unchanged |
| Another version, with control characters in `session.version` | nothing opened; the content of the file is not shown |
| Log: names, file names, descriptions, account number, header, query, path and method, all marked | 0 marks, no token. Identifiers, counts, codes and routes only |
| Log file | 600, replaced at each start. A link planted in its place is removed and its target is untouched |
| Size of the log | **no limit (C18)** |
| Captured output | no log file; output as before |
| 40 starts | 40 different ports, 49168 to 65189 |

### The mapping, the card and the accounts

Account and owner are in every new query, with bound parameters. A mapping is stored only by an import that succeeds, in the same unit of work. `account_id` and `category_id` are the only new values in the addresses. The new screens insert no HTML. What the names of the columns can hold: C10 and C16.

### Screenshots

The 8 images were looked at. Invented names and amounts, as in the sources of the gallery. No account number, holder, token or address, and no metadata. **No personal data found.**

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C10 (low) | **open, and it now has a consequence (C16)** | `backend/core/src/importing/table.rs:120`. Reproduced: `EXTRATO;<number>;SALDO <amount>;;` is taken as the header. Until now those texts were only shown; now they can be stored. Planned in SP-005 (T-051) |
| C14 (low) | **closed** | `backend/app/src/importing/store.rs:289`. With a copy and a half-made copy put there by hand: both gone after the deletion, 0 marks in the folder. Unknown import (404) or no token (401): the copy stays. A copy that cannot be removed: 500, import and copy stay. The copy is unlinked, not overwritten: the residual risk already accepted in architecture 7.4 |
| C15 (low) | **closed** | `backend/app/src/platform/store.rs:183`. 8 of 8 deletions killed after the journal went left about 11 900 marks; after the next start 0, same rows in every table, integrity ok. Tails of 1 byte and 1.6 MB: cut to the exact size. A damaged or shortened store: not cut, refused |

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C19 | medium (plan) | SP-017 Behavior 12, 13 and TC-7; ADR 0018 | "Never on `pull_request`" is only true of our file. A pull request from a fork can bring its own version of `program.yml`, with that trigger, and GitHub runs the version of the pull request. Such a run can read only what is public, with no secret, but it can offer an artifact called `Classificador-Bancario.exe`, on the same Actions page to which the guide sends the owner. By GitHub's documentation only first-time contributors need approval by default. Not tried. The guide does not say how to tell the right run, nor what to do with the SHA-256. | A stranger with one accepted contribution, or whose run somebody approves, opens a pull request. The owner takes the newest run, downloads the file and allows it past the warning of the system, as the guide teaches. The program then runs as the owner, with the statements. | The conditions below, before the first file is offered to the owner. | infra, architect |
| C16 | low | `backend/core/src/importing/import.rs:171`; `table.rs:187` | The names of the columns are stored with the mapping and stay when the import is deleted. When the file has no header, or C10 happens, they are data. **Reproduced**: a file without a header left the description and the amount of its first movement in the store; the other left the account number and the balance. Both imports had been deleted. | Whoever gets the store or a backup reads what the product says it deleted (SR-10), and the account number that SR-2 says is not stored. The person has to have chosen such columns, and the file is owner-only. | Do not remember a mapping whose names look like data (a date, an amount, a long number); import all the same and ask again next time. Or remove the mapping with the last import of the account. Best together with C10. | architect, dev-backend |
| C17 | low | `backend/app/src/platform/session.rs:73`; `web/src/api/startup-token.ts:18` | `replaceState` does not take the address out of the browser's own history. **Reproduced** in Chromium with a profile on disk: the `History` file kept `http://127.0.0.1:<port>/#token=<token>` after the browser closed. The comment in the code says the opposite. It was already so with a pasted address; now it happens at every start. | A browser that synchronises its history may send the token out of the computer. It works only on that computer and only until the program stops, so another account would need that history while the program runs. | Correct the comment and architecture 7.2, and accept the risk in writing; or have the page carry a code that works once and is exchanged for the token. | architect |
| C18 | low | `backend/app/src/platform/logging.rs:378` | The log on disk has no limit in one run, and refused requests are written too. **Measured**: about 110 bytes for each; 15 000 requests with no token took 0.26 s, a rate of 6 MB per second. | Another account or program of the computer that finds the port fills the owner's disk; the store can then not be written. Normal use writes little. | Stop writing, with a last line that says so, at a fixed size (for example 10 MB). | dev-backend |

## Conditions for the workflow (T-068, T-069)

What is planned and right: `contents: read`, no secret, three actions by commit, `persist-credentials: false`, no cache, no `-latest`, `--locked`. **The three commits were compared with their tags at GitHub and match.**

1. **Triggers by allowed list.** The test of TC-7 accepts exactly `push` to `main` and `workflow_dispatch`, and refuses everything else (`pull_request_target`, `workflow_run`, `issue_comment`…). A run by hand on another branch builds no file to deliver.
2. **Permissions** also checked in each job: a job can ask for more than the workflow. No `${{ github.event… }}` or branch name inside a `run`.
3. **Approval of runs** set to all external contributors, before the first push of the workflow (the owner does it, below).
4. **The guide leads to the right run**: a link to the runs of `program.yml` filtered by event `push`, branch `main` and success. The branch alone is not enough: a fork can have a `main` too. It says never to accept the file from a link, a message or a pull request.
5. **An untested file never has the final name.** The Mac file has to pass between machines, so it is uploaded before the tests end, against "uploaded only after every job passed". Give it a name such as `por-testar`, kept 1 day; a last job, which needs all the others, compares its SHA-256 with the one of the build and only then uploads the two final files. TC-7 and TC-11 have to allow it.
6. **How the owner can tell.** With no terminal she compares the version in the window with the one in the summary of that run; the guide says so. This shows that it is the right file, not that nobody forged it: the text can be copied. What protects her is taking it from that page. The SHA-256 is for the team, and Safari may unzip the Mac file, which changes what is compared.
7. **Tools**: pnpm with its hash in `packageManager`; the versions of Rust and Node.js in the summary.
8. **Public logs**: `check-program.mjs` never prints the window, `session.*` or a page address, also when a check fails; the token is masked.
9. **On the runners**: the page opened by the real `open` and `explorer.exe`, with a space and accents in the path; `icacls` and `stat` of the folder (TC-9).

## Not verified

- Windows and macOS: the real opening commands, permissions of the folder, closing the window, history of Safari, Edge and Firefox. Firefox and WebKit are not installed here.
- The settings of GitHub Actions and the protection of `main`: the access of this session does not reach them. There is no ruleset and no workflow today.
- Whether GitHub runs a changed workflow from a fork: from its documentation and known behaviour, not tried.
- Loss of power: only a killed process was tested.
- Personal data by comparison with the real files: they were not opened, as instructed.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- The temporary copy and data folders, all with invented data, were left in place, as instructed: `/tmp/sec07.1uD3gK`.

## Only the user can do

- On GitHub, before the first push of the workflow: Settings → Actions → General. In the approval of workflows from forks, choose the option for **all external contributors**. In "Workflow permissions", choose read only. Save. Never approve a run of a pull request without the team having read it.
- The yes to points 1 and 2 of ADR 0018, already asked for there.

## Verdict

4 new findings: 0 critical, 0 high, 1 medium (in the plan), 3 low. From earlier cycles: C14 and C15 closed; C10 open. Nothing reaches `security.block_on: high`. C19 has to be closed before a file is offered to the owner.

First look: approved. The verdict in force is the last line of this file.

## Second look

2026-12-27, 10:11 UTC. Only what was asked: C16, C17, C18, the session files at the stop, the new inputs of the import and the screenshots. The other code that changed was not reviewed. The staged files were built (release) in the same private folder and were still the same at the end. No manifest or lock file changed. `sh scripts/secret-scan`: exit 0.

### C16: closed, with a remainder that goes to C10

A mapping is remembered only when its three names have no digit, are not repeated and are texts of the header; it goes with the last import that used it.

| File, imported with the wrong header | Remembered |
|---|---|
| No header: first movement with date and amount | no; 0 marks in the store after the deletion |
| Account line with number and balance | no; 0 marks |
| Line `Titular;<name of a person>;Euro` | **yes, the name** |
| No header, first movement with no date and no amount in digits | **yes, its description** |

An account number, a balance or an amount written in digits cannot be stored any more. The name of a person can, in the last two cases: all three chosen columns have to have a text without digits in the wrong line. It stays when the import that brought it is deleted and a later one that used it remains; after the last one, 0 marks. It needs the wrong header of C10, so the fix is there (SP-005, T-051): the header is not taken from a line of account data, and can be chosen.

### C18: closed

| Case | Result |
|---|---|
| 180 000 requests with no token, in 3.8 s | largest sizes 5 240 919 and 5 242 806 bytes, under 5 MiB each; the program went on answering |
| Permissions, with umask 0 | both files 600, also after they change places |
| Reason of a refused start, then a good start and that flood | still there, first line of the new file |
| Token in the logs | none |
| Links planted in place of both files | the files they point to keep their content |

Up to 10 MiB in all. The architecture says "5 MB, with one earlier file": the limit is for each.

### C17: the acceptance is right, one of its reasons is not

Accepting it is reasonable and stays low. In revision 14 of `.develop/architecture.md`:

- "opens nothing once the program has stopped": right, tested in the first look (401).
- "whoever can read that history can already read the data folder of the same person": **not right when the browser synchronises its history**. Then other computers, the provider of the browser, or another account of this computer that uses the same browser account can read the history and not the folder. The comment in `backend/app/src/platform/session.rs` says it well.
- What limits the risk is that the address answers only on this computer and only until the program stops. What is left: another account of this computer with the same synchronised browser, while the program runs.

To correct: that sentence, and the comment in `web/src/api/startup-token.ts:18`, which still says that the token leaves the history. C17 stays **open (low), text only** (architect, dev-frontend).

### Session files at the beginning of the stop

With a request in progress, the four files were gone 2 ms after the signal, while the program was still ending; new connections were refused. A second start said "Aguarde um momento…", waited until the first had ended (5.2 s) and started with another token. It did not take the folder before that. No problem found.

### The new inputs of the import

| Test | Result |
|---|---|
| `other_account_confirmed` absent or `false` | 409 `found_in_other_account`, nothing stored; the answer names no account |
| Only `money_in_confirmed` | 409: one confirmation does not stand for the other, in either direction |
| `TRUE`, empty, repeated, an unknown part | 422, nothing stored |
| No token | 401 |
| The sign absent | 422 `sign_required`, also with both confirmations; the preview says `sign_undecided` and reads nothing |
| The sign as `null`, text or number | 422 |
| `found_in_other_account` in the preview | name and identifier of the account and two counts. Only accounts of the current owner are searched, and the same token already lists them: nothing new is revealed |
| Log | code and identifiers, no name |
| Cost: 12 accounts with 5 000 movements, file of 5 000 rows | 0.14 s |

The check is made again inside the unit of work of the import, so leaving out the preview does not avoid it.

### Screenshots

The 8 new or changed ones were looked at (4 of QA). Invented names and amounts, "EMPRESA X" and "Cartão A" to "C" among them; no account number, holder, token or address, and no metadata. **No personal data found.**

### Not verified

- Windows and macOS: changing the names of the log files, and the wait of the second start.
- The rest of the code that changed since the first look, among it the note on older card payments.

### Skipped or deviated

- The verdict line of the first look was replaced by a sentence, so that the file has only one. Nothing else above was changed.
- The test suites and the dependency audit were not run again. Data left in `/tmp/sec07.1uD3gK`.

### Only the user can do

- As in the first look: the GitHub Actions settings, and the yes to ADR 0018.

### Verdict of the second look

C16 and C18 closed. Open: C10 (low, with what is left of C16), C17 (low, text), C19 (medium, in the plan of the workflow). No new finding. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
