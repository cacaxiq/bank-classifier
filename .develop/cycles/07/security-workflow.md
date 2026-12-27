# Security — the workflow, before its first push

Date: 2026-12-27. Specs: [[SP-017-a-program-the-owner-can-open]], version 2, tasks T-068 and T-069; ADR 0018. It follows `security.md` of this cycle (C19 and the nine conditions). Numbering continues at C20.

## Scope

Uncommitted files of this clone, on `bae2f94`: `.github/workflows/program.yml`, `scripts/check-program.mjs`, `scripts/workflow-test.mjs`, `web/package.json`, `docs/guia-de-utilizacao.md`, `.develop/infra.md`, and the changes of the Rust tests that come with them (tests only: no code of the product changes). **Nothing has run on GitHub**: what follows was read, or tried on Linux on copies.

## Audit engine

`security-review` compares commits and was not run again: these files are not committed. Checklist by hand.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; the 4 untracked files included |
| rules of the workflow | `node scripts/workflow-test.mjs` | 50 passed, 0 failed |
| dependencies | not run again | only `packageManager` changes, by the hash of the same pnpm |

## The nine conditions

| # | Condition | State | How it was tried |
|---|---|---|---|
| 1 | Triggers by allowed list | **met** | Another event, a pattern of branches, `branches-ignore`, a YAML merge, a second document: all refused. By hand on another branch, `deliver` does not run (`if` of the job) |
| 2 | Permissions, and nothing of an event in a script | **met** | `contents: read` for all, no job asks for more, no secret. In a `run` there is no `${{`; `github.head_ref`, `format(…)` with a commit message and a folded `run` are refused. The title of a commit, a name or a ref reaches no script today |
| 3 | Approval for all external contributors | **said by the owner, not verified** | This session cannot read the settings (403) |
| 4 | The guide leads to the right run | **met** | Filter by `push`, `main` and success; "Use só esta lista" |
| 5 | An untested file never has the final name | **met** in this file | See below |
| 6 | How the owner can tell | **met** | Version noted from the page and compared with the window |
| 7 | Tools | **met** | The hash of pnpm is the one of the registry, calculated again from the package. Rust and Node.js are in the summary |
| 8 | Public logs | **met** | See below |
| 9 | Real `open` and `explorer.exe`, accents, permissions | **written, not run** | It is known after the first run |

**The three commits** were read again at GitHub: they are v7.0.1, v7.0.2 and v8.0.2. The options used (`archive: false`) exist in that commit.

### A stranger, or a changed branch

- A pull request does not start this file. One that brings its own version waits for approval, has a token that only reads and no secret, and is listed with the event `pull_request`, so it is not in the list of the guide. A branch called `main` in a fork is not either: its pushes run in the fork.
- A changed branch of this repository needs somebody who can write to it. That person could also change `main`: no rule protects it (as in cycle 07).

### What is downloaded during the run

| What | From | Checked | Can it change the file delivered? |
|---|---|---|---|
| Actions | GitHub | by commit | yes |
| pnpm | npm registry | SHA-512 in the repository | yes |
| npm packages | npm registry | hashes of the lock file; no package runs a script on install | yes |
| Crates | crates.io | hashes of the lock file | yes |
| Rust for the second Mac processor | rust-lang.org | by `rustup`, against a list from the same place | yes |
| Rust, Node.js, system tools | images of GitHub | no; versions in the summary | yes |
| The three browsers | Playwright | only by the secure connection | **no**: only the test machines have them, and the last job compares the file with the hash of the build |

### Can an untested file get the final name?

Not with this file. `deliver` needs `build` and every machine of `test`; a failed, skipped or cancelled suite stops it; `pipefail` is on, so `sed` hides no failure. The step that gives the names was run with a wrong hash (each file), one or both empty, and two versions that differ or are empty: it failed each time and gave no name. The last job runs no code of third parties.

**"NOT VERIFIED" and still delivered.** It is possible in two cases: the machine does not open a page of the check either, or the Explorer does not start the program and the same command of the system does. Permissions, version, closing, data and libraries can only pass or fail. The end-to-end suite opens `session.html` of that same file in three engines. What is left unproved is a convenience, and the window shows the address: **acceptable**. The team reads the summary before telling the owner to download, as `infra.md` says.

### What the public can see

- Start-up tokens are hidden in the output of the suites and in `check-program.mjs`, also in the message of a failed check, whose expected text has the address. The programs are gone by then in any case.
- `icacls` prints the names of the machine of GitHub. No trace, video, image, log or data folder is uploaded. Artifacts: the two untested files (1 day) and the two final ones. The data is invented.

### Could `check-program.mjs` touch a real data folder?

It refuses without `CI`, and when the default folder exists: both tried. One gap: C21.

### The guide

It asks for nothing unsafe: no command, never turn off the protection, stop when Smart App Control blocks, never send files, the folder or the address. The two warnings of the system are passed only for a file of that list.

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C20 | low | `scripts/workflow-test.mjs:141` | The test says what the workflow may not do, but not that it has to test. **Accepted by it**: the Rust suite removed, the Intel Mac removed, a suite with `|| true` or `set +o pipefail`, the check of the file with an `if` that is never true, the comparison of the hash of pnpm turned off, another file copied to the final name after the comparison. Also accepted: a key hidden in a comment after the character U+0085 or U+2028, which some readers of YAML take as a new line (PyYAML does; GitHub not known). | No stranger: it needs a change on `main`. A later change, made in good faith, could deliver an untested file with this gate green. | Require the three machines, the steps `rust`, `interface`, `e2e` and `opened` with their exact `if`, and the exact text of the scripts that check hashes and give the names. Refuse U+0085, U+2028 and U+2029 anywhere. A case for each. | infra |
| C21 | low | `scripts/check-program.mjs:533` | The guard looks only at the default folder. With `CI` set and `BANK_CLASSIFIER_DATA_DIR` pointing to another one, **it goes on** (tried on Linux, where it stops only because of the system). On Windows the program would then open that folder, and at the end every running `Classificador-Bancario` is ended. | By mistake, on a personal computer with both variables set. It would open and perhaps update a real store; the invented data is not written, because the script waits for the default folder. | Refuse without `GITHUB_ACTIONS=true` and when any `BANK_CLASSIFIER_*` setting of the program is set. | infra |

### Observations, not findings

- `infra.md` should also say: never approve a run of a stranger's pull request without reading its changes, `.github/` first.
- The guide leaves the folder `bank-classifier-antiga` after a copy is put back. It still has everything that is deleted later in the program: say to delete it once the copy is seen to be right.

## C19

**Closed**, on the word of the owner for the settings: the list of the guide leaves out runs of pull requests, and the name is given only after the tests.

## Not verified

- Everything that needs GitHub: the run, the three machines, the real `open` and `explorer.exe`, the page of the list and its filter, and how the artifacts are shown.
- The two settings of GitHub Actions (no access from here).
- That GitHub reads the YAML as the test does. Unusual forms are refused, with the exception in C20; the file of today has none of those characters.
- Names of the buttons in Portuguese.

## Skipped or deviated

- `security-review` was not run. The suites and the dependency audit were not run again; the notes of T-068 were taken as the record.
- Copies used for the attempts were left in `/tmp/sec07.1uD3gK/wf`.

## Only the user can do

- Nothing more before the push, if both settings are saved as said. Afterwards: never approve a run of a stranger's pull request that the team has not read.

## Verdict

2 new findings, both low: C20 and C21. C19 closed. Nothing reaches `security.block_on: high`. The workflow may be pushed; the first file goes to the owner only after the team has read the summary of a green run.

First look: approved. The verdict in force is the last line of this file.

## Third round

2026-12-27, on commit `2a763dd` of `fix-program`. Only what was asked: the engines of each machine, the new fingerprints and `web/src/api/client.ts`. The changed Rust tests were not reviewed. Attempts were made on Linux, on a copy of the workflow. The run on the test branch had not ended; it offers no file, because `deliver` runs only on `main`.

### Script injection: none

The new output `names` is one of two texts written in the step itself, chosen by `matrix.system`, which is also written in the file. No commit, branch, title or name of a person reaches it. It goes to the next steps by `env`, never by `${{ }}` inside a script. The one variable without quotes, `${engines//,/ }`, is meant to be split and holds only those texts. The suites that run before cannot change it: the `env` of a step wins over what they may leave for later steps.

### An engine that is skipped

| Case | Result |
|---|---|
| The output is empty, or has an empty or unknown name | the end-to-end suite refuses to start and the job fails |
| An engine is not installed | the step fails, the suite does not run, the job fails, no file |
| `matrix.system` is something else | all three engines |
| WebKit on Windows | left out on purpose; the summary names the engines that ran, from the same output that the suite uses |

No engine can be left out by accident with this file and still lead to a file. **One is left out by decision**: the delivered Windows program is not tested in WebKit. That is acceptable: Safari does not exist there, and the same interface is tested in WebKit on both Macs. In one engine a test may skip itself (`planted-worker.spec.ts`, no service workers); it says "NOT VERIFIED" in the log.

What the workflow test cannot see is a change inside `web/`: a test that skips itself or an engine taken out of `playwright.config.ts`. That is for the code review, as with any test. Observation, not a finding.

### C20: stays closed

`node scripts/workflow-test.mjs`: 77 passed, 0 failed. All that the first look got accepted is now refused, and so are 10 new attempts: one engine less on the Macs, an output that names other engines than those installed, no output, the variable of the suite taken out, `--grep`, a summary that says three engines, another `id`, a Mac called `windows`, another `fail-fast`, and a key hidden after U+2028. The fingerprint covers the script, the condition and the values of each step, and the job. The cases of C21 are in the same test and pass.

A fingerprint shows that something changed, not that the change is good: whoever renews one has to read the step. The four renewed here were read.

### `client.ts`: hides nothing that matters

- For at most 5 seconds after the page begins to leave, a failed request does not ask whether the program stopped. The failure itself is not hidden: the request still fails, and the screen gets the general error.
- If she stays, the next request that fails after that asks, and the "stopped" or "open it again" screen appears. Coming back to the page ends the wait at once.
- It protects nothing: the program refuses a request without the right token whatever the page thinks. In those seconds no data is shown that would not be shown before.
- The cost is small: if the program really stops in those seconds and she stays, she reads a general error first and the reason at the next action.

This was read, with its unit tests; it was not tried in a browser here.

### Not verified

- The run on GitHub, and so the engines on the real machines. The run of `main` at 12:55 UTC failed: there is no file to give to the owner yet.
- Safari itself: WebKit of Playwright stands for it.

### Skipped or deviated

- The verdict line of the first look was replaced by a sentence, so that the file has only one. Nothing else above was changed.
- The end-to-end suite and the scans were not run again. The copy is in `/tmp/sec07.1uD3gK/wf3`.

### Only the user can do

- Nothing new.

### Verdict of the third round

No new finding. C19, C20 and C21 closed. As before, a file goes to the owner only from a green run of `main`, after the team has read its summary.

VERDICT: APPROVED
