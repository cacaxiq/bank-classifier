---
id: T-068
title: Build and test on Windows and Mac
spec: SP-017
story:
owner: infra
status: done
depends_on: [T-066, T-067]
date: 2026-12-27
---

# T-068 Build and test on Windows and Mac

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

- `.github/workflows/program.yml`, as SP-017 Behavior 12 **and version 2**, whose conditions come from the security check of cycle 07.
- `scripts/check-program.mjs`: the checks of the delivered file on the runner (TC-8 to TC-10) and what needs a Windows console (TC-3, TC-4).
- The test of the workflow file (TC-7), called by `verify` (beside `secret-scan-test`), shown to fail for each point.
- What the suites need to run on the two systems. A failure of the product goes back to dev-backend or dev-frontend; a test is not weakened.
- `infra.md`: the workflow, the files, the log, the new files of the data folder, how a program is found and given to the owner. `config.yml`: the text of `tools.ci`.

## Contracts and boundaries

- `scripts/pipeline`, `scripts/start` and the `verify` commands that exist do not change.
- Look up the commits of the actions again before pinning them, with `git ls-remote`.
- **The first push of the workflow waits for the yes of the owner** ([[0018-one-file-per-system-built-by-github-actions]]): it changes a decision of theirs and uses three actions outside the approved list. Everything can be built and reviewed before it.
- `check-program.mjs` uses the default data folder, and only when `CI` is set and that folder does not exist yet. Anywhere else it refuses.

## Acceptance criteria covered

SP-017/TC-3 and TC-4 (Windows), TC-7 to TC-11.

## Required tests

- TC-7 here. The others in the run: its address, the result of each machine and what it could not verify go in the notes.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, infra.** Built, not pushed. Nothing has run on GitHub yet.

- `.github/workflows/program.yml`: build (Windows, Mac) → test on three machines → offer. `scripts/workflow-test.mjs` (TC-7) is in `verify.secret_scan`: 2 checks of the real file and 48 changes, each refused. `scripts/check-program.mjs`: TC-3, TC-4, TC-8 to TC-10. `web/package.json`: the hash of pnpm. `infra.md`, `config.yml`.
- The three commits were read again with `git ls-remote`: they are v7.0.1, v7.0.2 and v8.0.2, as in the spec.
- **Tests changed to run elsewhere, none weakened.** `settings.rs`: complete paths of the system. `logging.rs`: the log of the earlier start is closed before the next, as it is when a process ends. `process.rs`, `sp015_store.rs`, `sp016_private.rs`: `ulimit -f` counts in 512 or 1024 bytes depending on the `sh`; the unit is measured. `sp017_window.rs`: leaves out the `^D` that `script` of macOS prints.

**Run here**
- actionlint 1.7.12 with shellcheck 0.10.0: clean. The workflow read by the test is the same as read by PyYAML. The script steps that do not depend on the system were run on Linux, taken from the file, with wrong and missing hashes too.
- Linux: Rust 94 + 260 + 91 passed, 1 ignored; interface 453; end to end 75, Chromium only, by the step of the workflow; clippy and format clean; secret scan passed. The full `verify` with coverage was not run.
- **The Windows program, built with the GNU tools and run under Wine**: Rust 94 + 186 + 91 passed, 1 ignored. `check-program.mjs` under Wine: 11 of 13 passed, among them the page opened by `explorer.exe` from a folder with a space and accents, and the texts of the window. The 2 that failed are the closing of the window: Wine ends the process at once, also a small program of ours that only listens. PowerShell does not run there, so its part was replaced by an equivalent one in C; the real one was compiled, not run.
- `check-program.mjs` for the Mac on Linux, with stand-ins for the commands of macOS and a private copy of the program: 11 of 11, and it fails with a wrong version. This tests the script, not macOS. Both Mac targets pass clippy; nothing was linked for them.

**Not verified**
- TC-8, TC-9 and TC-11, and TC-3 and TC-4 on Windows, until the first run. Firefox and WebKit: their download is blocked here.
- TC-10 with an earlier commit: the data is made by the test build of the same commit, which has another version.
- Windows Terminal as the window: the check sets the classic console, the one it can read and close. On the Mac the window is closed by ending the Terminal, because closing only the window needs a permission given on the screen.
- That the owner's two settings on GitHub are made.

**Skipped or deviated**
- Two names for what is not tested, `por-testar-windows` and `por-testar-mac`: a name can be used once in a run.
- The page that opens by itself is "NOT VERIFIED", and does not stop the delivery, only when the machine does not open a page of the check either.
- `web/package.json`, `sp015_store.rs`, `sp016_private.rs` were also changed.

**Only the user can do**
- Before the first push, on GitHub: Settings → Actions → General → approval of workflows from forks for all external contributors; workflow permissions, read only.

**2026-12-27, infra, after the security look and the review of the workflow.**
- **C20, review 6.** `workflow-test.mjs` has the exact machines and a fingerprint of every step and job, and refuses characters that are not seen. **C21.** `check-program.mjs` runs only with `GITHUB_ACTIONS=true` and no `BANK_CLASSIFIER_*` setting. 24 of the 25 new cases were seen to fail before the change; the other is the one that has to go on. Now 75 passed.
- `infra.md`: nobody approves a run of a stranger's pull request before the team has read it. The owner says that the two settings are saved; the team cannot read them.

**2026-12-27, after the first runs on GitHub: WebKit on the two Macs only.** Decided by the coordinator.
- SP-017 (Tests on each of the three machines, and TC-11) says "the three engines" on every machine. From here on it is: Chromium and Firefox on Windows and both Macs; WebKit, the engine of Safari, on both Macs. Nobody uses Safari on Windows. The spec and ADR 0018 keep their words until the architect revises them.
- What was given up was looked at first. Of the six failures of WebKit on Windows, five are Tab, or Option+Tab, not reaching a link; the same journeys pass in WebKit on both Macs. The sixth (`reports.spec.ts:207`) was not about Windows: Chromium on a Mac had it too, and it is corrected.
- The workflow installs and names the engines of each machine, and its summary says which ran. `scripts/workflow-test.mjs` has the three new fingerprints and refuses an engine less, on the Macs and on Windows. **A security look at both is still to be done.**

### The runs

| Run | Result |
|---|---|
| 52103993084 | red: keyboard in WebKit, Firefox, slow machines; one kill test |
| 52109798328, 52111750335 | red: 3 to 7 journeys for each machine, one kill test |
| 52116582149 | red: one test, on the three machines |
| 52121218065 | red: the same test in another place, and one of WebKit |
| **52125056224** | **green**: Windows, Apple Mac and Intel Mac; `check-program` 13, 11 and 11, nothing left "not verified"; version 2026-12-27-120b005 |

The runs found four faults of the product that no Linux run had shown: a second click after a deletion, the place lost after a dialog in Safari, a false "deixou de responder" when leaving a page in Safari, and a chart wider than a window made narrower.
