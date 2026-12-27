---
id: T-068
title: Build and test on Windows and Mac
spec: SP-017
story:
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
