---
id: T-039
title: Secret scan and pipeline without a fixed port
spec: SP-002
story: 
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
