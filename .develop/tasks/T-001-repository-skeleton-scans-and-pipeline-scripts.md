---
id: T-001
title: Repository skeleton, scans and pipeline scripts
spec: SP-001
story: 
owner: infra
status: done
depends_on: []
date: 2026-12-26
---

# T-001 Repository skeleton, scans and pipeline scripts

Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]

## What to do

- Create the repository layout of SP-001 Behavior 1 (cargo workspace with the two crates as empty shells, `web/` placeholder, `contracts/`, `scripts/`, `.gitignore`, `.gitleaks.toml`, `backend/deny.toml`). Initialise git on branch `main`; **do not commit** — the first commit needs the user's yes, which the orchestrator obtains.
- Install and record the versions of the missing tools (Behavior 11): `llvm-tools` component, cargo-llvm-cov, cargo-deny, gitleaks, Playwright browsers. Only tools on the approved list ([[architecture]] §9).
- Write `scripts/start`, `scripts/secret-scan`, `scripts/dependency-audit` and `scripts/pipeline` exactly as Behavior 10 (plain `sh`). The pipeline works from a clean checkout, runs the `verify` commands of `.develop/config.yml` in order, then `ledger.sh verify` and `audit.sh`, replaces only the instance it started itself, runs the smoke check and writes `deploy.md`. It never prints the start-up token.
- `deny.toml`: explicit licence allow-list, crates.io as the only source, unmaintained = warn. `dependency-audit` exits non-zero when the advisory database is missing, was not fetched in this run or is older than 7 days, and prints the database commit and date.
- If the advisory database cannot be fetched from this machine, do not work around it: report the audit as **not run** and list the step under "Only the user can do".

## Contracts and boundaries

- Creates: repository layout, `scripts/{start,pipeline,secret-scan,dependency-audit}`, `.gitleaks.toml`, `backend/deny.toml`, `.gitignore`.
- Consumes: `verify` and `deploy` in `.develop/config.yml` (already written — do not edit); `.develop/team/scripts/ledger.sh`, `audit.sh`.
- Does not write application code: the crates and `web/` are filled by T-002 and T-003.

## Acceptance criteria covered

SP-001/TC-9 (and the scripts behind TC-1, finished in T-004).

## Required tests

- `secret-scan` fails on a tracked file with `PT50` + 21 digits, on a 16-digit card number, and on a `.csv` outside the fixture folders; passes on the clean tree. Show the three failing runs and the passing one.
- `dependency-audit` fails with the advisory database absent and with one made older than 7 days; state plainly whether a real fetch succeeded on this machine.
- `sh -n` (syntax) on every script.

## Delivery notes

**Done.** Layout, `.gitignore`, `.gitleaks.toml`, `backend/deny.toml`, `scripts/{start,secret-scan,dependency-audit,pipeline}`; also `.develop/infra.md` (infra role deliverable). Nothing committed.

**Tools:** cargo/rustc 1.100.1, `llvm-tools` component, cargo-llvm-cov 0.9.4, cargo-deny 0.22.3, gitleaks 8.30.1 (built from source with go), Node.js 22.24.0, pnpm 10.28.0, Playwright 1.63.0 with its Chromium (revision 1243).

**Checks run** (in a throwaway clone outside the repository, with the working folder committed there):

| Check | Result |
|---|---|
| `sh -n` on the four scripts | passes |
| `secret-scan`: Portuguese IBAN (with and without spaces); 16-digit card number; phone number in a test file; `.csv` outside the fixtures; `.xls` and `.xlsx` content under another name | exit 1 each |
| `secret-scan`: synthetic `0000` IBAN in a `.csv` inside `web/e2e/fixtures` | exit 0 |
| `secret-scan` on the repository as it is | **exit 1**: `.develop/export/{azure-devops,jira,work-items}.csv` are tracked. No other finding, history included |
| `secret-scan` with those three untracked | exit 0 |
| `dependency-audit` | exit 0; database really fetched from github.com/rustsec/advisory-db, commit `3efcfee5` of 2026-12-27; advisories, licences, sources ok; npm: no known vulnerability |
| `dependency-audit` with the clock 8 days ahead | exit 2, NOT RUN |
| `dependency-audit` with the network broken, with and without an earlier database | exit 2, NOT RUN |

**Finding for the architect:** the database marks `chrono` (R11) as unmaintained since 2026-09-14 (RUSTSEC-2026-0543, no fixed version; it suggests jiff or time). It is a warning, as specified, and not a vulnerability; the locked version was released on 2026-12-10. No code uses chrono yet, so SP-002 is the cheap moment to decide.

### Not verified
- The scripts on macOS and Windows.

### Skipped or deviated
- The three planning exports were left tracked and the scan was not given an exception: both are decisions of the orchestrator.

### Only the user can do
- None.
