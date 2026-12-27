---
id: T-091
title: Criteria check, and the measured suite on GitHub
spec: SP-022
story:
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
