---
id: T-004
title: Local environment and first pipeline run
spec: SP-001
story: 
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-002, T-003]
date: 2026-12-26
---

# T-004 Local environment and first pipeline run

Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]

## What to do

- With T-002 and T-003 in place and the first commit allowed by the user, run `sh scripts/pipeline` on the commit and make the path commit → running product work end to end on this computer: clean checkout, every `verify` command, ledger and audit, build, start on the default data folder, smoke check, `deploy.md`.
- Confirm the single environment `local` at `http://127.0.0.1:8765` answers as the smoke check requires and that a second pipeline run replaces only the instance the first one started.
- Record: tool versions, the advisory database commit and date (or "not run" with the reason), the locked crate versions with their release dates (design-audit finding 11 ii), cold-build and pipeline times.
- Hand to the orchestrator what the foundation approval needs: what runs, where, and what is still open.

## Contracts and boundaries

- Consumes: everything of T-001 to T-003; `deploy.environments` in `.develop/config.yml`.
- Writes: the cycle's `deploy.md`; nothing in the application.

## Acceptance criteria covered

SP-001/TC-1.

## Required tests

- The pipeline run itself, twice (first start and replacement), with its real output summarised.
- A deliberate failure (a failing unit test on a scratch commit, not merged) stops the pipeline before the running instance is touched.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
