---
id: T-091
title: Criteria check, and the measured suite on GitHub
spec: SP-022
story:
owner: infra
status: done
depends_on: []
date: 2026-12-27
---

# T-091 Criteria check, and the measured suite on GitHub

Spec: [[SP-022-the-last-gate]]

## What to do

- `scripts/criteria-check.mjs` (SP-022 Behavior 5) and its place in `verify` (`config.yml`). It can be finished only when the tests of SP-005 and SP-009 are there; until then it lists the criteria that miss.
- One step in the job `test` of `program.yml`, after the end-to-end suite: `pnpm --dir web measured` on the delivered file, its lines `MEASURED` in the summary of the run, its result in "What passed on this machine". `scripts/workflow-test.mjs` with the new fingerprints. Time limit of the job looked at again.
- `infra.md`: what the new step is, and how to read it.

## Contracts and boundaries

- No new action, permission, secret or artifact. Output filtered as in the other steps: no token.
- The change of the workflow needs a look of security, which this cycle has.

## Acceptance criteria covered

SP-022/TC-1, TC-2, TC-5.

## Required tests

- `criteria-check`: a criterion without a test, a test with a criterion that does not exist, lists and ranges. `workflow-test`: without the step, and with it changed.
- The script of the step run on Linux, taken from the file.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, infra.** Both parts are built. It stays open until the tests of SP-005 and SP-009 and the suite of T-090 are there.

**For T-090, what the workflow counts on**
- The command is `pnpm --dir web measured`, with `BANK_CLASSIFIER_E2E_PROGRAM` and `BANK_CLASSIFIER_E2E_ENGINES=chromium` set. It ends with an error when anything fails.
- Each measure is a line of its own on standard output, starting in the first column, with no colour and no `|` inside a value: `MEASURED | <name> | <value> | <target> | met`, or `not met` at the end. Print it before the test fails, so that the figure is written in any case.
- A limit for the whole suite in its configuration (`globalTimeout`), at most 12 minutes: the job has 54 for everything and the Intel Mac used 27 for the version 2026-12-27-120b005.

**Done**
- `scripts/criteria-check.mjs`, in `verify.secret_scan` after `workflow-test.mjs`. It proves itself first with 20 invented cases (lists, ranges, titles, function names; without a test; one that does not exist; only in the heading of a file, in code of the product, in a test that is skipped). It is stricter than Behavior 5: a mention in the middle of a sentence, or only in the heading of a file, is not a test that names the criterion.
- `program.yml`: the step "Journeys and limits on the file, measured" after the end-to-end suite, its table and its result in the summary; the limit of the job from 75 to 54 minutes. No new action, permission, secret or artifact. `workflow-test.mjs`: three new fingerprints and five new cases.
- `infra.md`, `config.yml`.

**Run here**
- `criteria-check`: 74 of 86. The 12 that miss are S-002/AC-1, 2, 3, 8, 9 (SP-005) and S-006/AC-1 to AC-7 (SP-009). **Until they are there `verify.secret_scan` fails, as it should.**
- `workflow-test`: refused the changed workflow before the new fingerprints, 82 passed with them. actionlint with shellcheck: clean.
- The script of the step, taken from the file, on Linux with a stand-in for `pnpm`: passes when all is met; fails when the suite fails, a target is not met, a line cannot be read or nothing was measured; a token is hidden.

**To correct by others**
- `backend/app/tests/business/sp012_report.rs:120` says "S-007/AC-6, with the three descriptions of S-006/AC-1, and AC-8", which reads as S-006/AC-8, and that does not exist. "S-007/AC-6 and AC-8, with the three descriptions of S-006/AC-1" says what is meant. It is for the dev of T-024.

**Not verified**
- The step with the real suite, which does not exist yet, and on Windows and macOS. How long it takes there. The look of security.

**Skipped or deviated**
- None.

**Only the user can do**
- None.

**2026-12-27, infra, closing.**
- `criteria-check`: 86 of 86.
- **The measured step on the real suite**, taken from the file, with a release build of the tree of 18:55 UTC, Linux, Chromium: 17 lines in the summary, all "met", 31 s. T-090 measured the same 31 s. Its 12 minutes are some 23 times that; the hosted machines took up to six times longer than this one, so about 3 minutes are expected. The step has 14, a little more than the suite, so that it is the suite that says what did not end.
- **A run that hangs** (52144609800: over an hour in the end-to-end step on the Intel Mac, and no log). It was cancelled by a newer push, after the limit of 75 minutes had passed too, so the machine had probably stopped answering. Changed: a time limit for each suite; one end-to-end step for each engine (WebKit on the Macs only, as before), so that GitHub has the log of each as it ends; the filter that hides a token is `perl` and passes each line on at once, `sed` kept the last ones; the last step runs also after a cancel or a time limit and lists the end-to-end tests that finished. No new action, permission, secret or artifact.
- `workflow-test.mjs`: the new fingerprints, `always()` among the approved values, five new cases; 87 passed. actionlint with shellcheck clean. Run here, from the file: the end-to-end step in Chromium (144 passed, 4,3 min with two at a time, its lines there while it ran) and the last step with that list.

**Not verified**
- All of it on GitHub, a cancel or a time limit there, `perl` on Windows. The security look of this change.
- **The cause of the hang.** The time of a whole run: about 45 minutes expected on the Intel Mac, from 20 minutes of end-to-end with fewer tests; the limit is 54.

**Skipped or deviated**
- If the machine itself stops, no step can write: only the steps that had ended are kept.
