---
id: T-004
title: Local environment and first pipeline run
spec: SP-001
story: 
owner: infra
status: done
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

**Blocked: TC-1 is not met.** The pipeline has not published anything; nothing runs on port 8765 and the default data folder was not created.

**Real run** of `sh scripts/pipeline`, in a throwaway clone with the working folder committed there and the three `.develop/export/*.csv` untracked, `BANK_CLASSIFIER_E2E_ENGINES=chromium`: 71 s, **exit 1 at the step `audit`**.

| Step | Exit code | Seconds |
|---|---|---|
| check out, install | 0 | 1 |
| build | 0 | 17 |
| lint | 0 | 18 |
| typecheck | 0 | 3 |
| test | 0 | 28 |
| secret_scan | 0 | 2 |
| dependency_audit | 0 | 2 |
| evidence ledger ("No ledger yet") | 0 | 0 |
| audit: "no recorded approval for: foundation" | **1** | 0 |

**What blocks it**
1. `audit.sh` demands the `foundation` approval as soon as SP-001 is in progress, while the foundation is approved by looking at the published product. The approval was not recorded nor the check bypassed.
2. As committed today the run would stop earlier, at `secret_scan` (T-001). Remedy: `git rm --cached .develop/export/*.csv` and an ignore line for them.
3. The commit on `main`, which belongs to the orchestrator.

**Publication steps, rehearsed apart from the gates** (the functions of the script, on a temporary data folder and port 18766; this is not a pipeline run): first start and replacement pass the four smoke checks; the second run stops only the process of the first; with a process it did not start on the port it refuses and leaves it running; the token is not in the log.

**Deliberate failure:** a failing unit test on a scratch commit stops the run at `test` (exit 1) and the running instance stays untouched.

**Product opened:** `sh scripts/start` in a terminal, address opened in Chromium: home screen, token gone from the address, 4 requests, all to the loopback address; without the token the "open from the start-up address" screen; `/api/session` without it 401; token file removed after the interrupt.

**Records:** tool versions in T-001; advisory database commit `3efcfee5` of 2026-12-27; every locked crate with its release date in `cycles/01/evidence/locked-crates.tsv`. `verify` in `config.yml` works as written and was not changed.

### Not verified
- TC-1, and the pipeline from start to end in one run.
- Firefox and WebKit (T-003).

### Skipped or deviated
- The pipeline writes its instance's output to `pipeline.log` in the data folder and copies the executable to `backend/target/release/`, where `scripts/start` looks for it; the spec names no place for either.

### Only the user can do
- Decide the `foundation` approval; the orchestrator records it.
- Install Firefox and WebKit (`pnpm --dir web exec playwright install`) where TC-7 is to be verified in full.
