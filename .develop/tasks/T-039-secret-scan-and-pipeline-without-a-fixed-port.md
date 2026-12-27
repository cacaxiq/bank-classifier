---
id: T-039
title: Secret scan and pipeline without a fixed port
spec: SP-002
story: 
owner: infra
status: done
depends_on: [T-038]
date: 2026-12-27
---

# T-039 Secret scan and pipeline without a fixed port

Spec: [[SP-002-store-starting-data-shell-and-first-account]]

## What to do

- `scripts/secret-scan` as SP-002 Behavior 1f: staged content, working copy, untracked files that are not ignored; UTF-16 decoded, in the history too; the refused names; the counts. Decode with a tool the scripts already need (Node.js) or a standard one; install nothing. The search by content of a spreadsheet stays.
- `.gitignore`: `.csv`, `.xls`, `.xlsx` in any case, `.env` and `.env.*` (not `.env.example`), with exceptions for `backend/app/tests/fixtures` and `web/e2e/fixtures`; `instance.lock` and `session.address`.
- `scripts/secret-scan-test`: one case after another in a temporary repository with a copy of the script and of `.gitleaks.toml`, removed at the end. **Values are invented and put together while the test runs**, so that the scan of this repository does not find them in the test itself. Never use, open or copy a real statement.
- `scripts/pipeline`: the rows of Behavior 1c. Everything else stays, including that it stops only the instance it started.
- `.develop/config.yml`, two lines, in the same delivery as the scripts: `verify.secret_scan: sh scripts/secret-scan-test && sh scripts/secret-scan`, and the `url` of [[architecture]] §8. Also correct the comment "no remote, nothing is pushed" of `deploy.branch`.
- `.develop/infra.md`: the address, the files in the data folder, the setting `BANK_CLASSIFIER_PORT` with its risk ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]]), the command that shows the address, what a second start does, and the rule to run the scan after staging and before every commit and push.

## Contracts and boundaries

- Consumes: `session.address`, `session.token` (T-038).
- `scripts/start` does not change.

## Acceptance criteria covered

SP-002/TC-12.

## Required tests

- TC-12, every case, each shown to fail for its own reason; run once against the old script to see that the UTF-16 and untracked cases were missed.
- The publication steps on a temporary data folder: first start; replacement; an instance started by hand is not stopped and the run fails before replacing anything; session files left by a killed process do not mislead the smoke check; the token appears neither in the output nor in `deploy.md`.
- The scan passes on this repository.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `scripts/secret-scan`: rewritten around one Node.js program inside the script. Looks at staged content, tracked files that differ in the folder, untracked files that are not ignored, and the history. UTF-16 is not guessed: any content with a zero byte is also read as UTF-16 in both byte orders, from the first and the second byte. Decoded text is searched as a data file, so the phone and tax rule applies whatever the file is called. Prints file, rule and counts. Exit codes: 1 found, 2 the scan could not be done.
- `scripts/secret-scan-test`: 138 checks (TC-12), values put together while it runs.
- `scripts/pipeline`: no port; step "no other instance" in place of "port is free"; the smoke check reads both session files at each attempt for up to 10 seconds, and fails at once if the process ended; address from the file in `deploy.md` and in the last line. A process that ended but was not collected by its parent counts as ended.
- `.gitignore`, `.develop/config.yml` (two values, one comment), `.develop/infra.md`.
- `.gitleaks.toml`: see "Skipped or deviated".

### Tests and results

- `sh scripts/secret-scan-test`: 138 passed, 0 failed, 11.6 s.
- The same test over the old script: 74 failed. The old script let through (exit 0) every UTF-16 case, every untracked value or statement file, every `.env`, and changes made after staging.
- `sh scripts/secret-scan` on this repository: passed, 1.3 s (the old one took 1.7 s). Also passed in a clean, detached clone. Without gitleaks and with a broken configuration: exit code 2.
- The nine-digit amount in `web/src/format/format.test.ts` that the scan refused at 01:44 UTC no longer trips it; not changed by this task.
- **Added after the coordinator's trial with real files** (a card statement renamed to `.txt` passed): rule `statement-content`, in UTF-8 and UTF-16, history included. Refused outside the fixture folders: five or more rows that start with two dates (`dd-mm-yyyy`, `dd/mm/yyyy`, `yyyy-mm-dd`; `;`, `,` or tab; indented or quoted too), or a statement title at the very start of a line. Tests may hold fewer than five rows, with the title in an indented string, or use a fixture folder. The counts and times above are from before this rule; now 179 checks pass in about 22 s and the scan takes about 2 s and passes on this repository.
- `scripts/pipeline`, whole and unchanged, in a throw-away repository with a temporary data folder. Its `verify` commands and the ledger and audit scripts were stubs; the executables were real: the published one, and one built from the working folder.
  - The committed pipeline started the old executable on port 18765; the new pipeline recognised it by `pipeline.pid`, stopped it, and published on a free port. A second replacement also passed.
  - Instance killed with its session files left: next run published at the new address.
  - Instance started by hand: exit 1 at "no other instance", that instance still running, executable not replaced.
  - Process that ends at once, with old session files present: smoke check failed at once.
  - `BANK_CLASSIFIER_PORT=18766`: published there.
  - 7 tokens used, none in any output, `deploy.md` or the last `pipeline.log`.
- The real instance (port 8765) was not stopped. Its record in `pipeline.pid` matches the running process, by the comparison the pipeline makes.

### Not verified

- The real publication, and the pipeline with the real `verify` commands: the orchestrator runs it after the gate.
- macOS and Windows.

### Skipped or deviated

- `.gitleaks.toml` changed, which the task does not list: the card rule took the all-digit UUID of `backend/app/src/platform/application.rs` for a card. Two exceptions were added, for digits grouped exactly 8-4-4 or 4-12.
- An instance of the version before SP-002 started **by hand** is not detected, because it writes no `session.address`.
- `scripts/pipeline` cannot publish a version from before SP-002 (no `session.address`); written in `infra.md`.
- Text inside `.xlsx` files of the fixture folders is compressed and is not searched, as before; written in `infra.md`.
- The publication check was a one-off run, not a script kept in the repository: the task names none.

### Only the user can do

- None.
