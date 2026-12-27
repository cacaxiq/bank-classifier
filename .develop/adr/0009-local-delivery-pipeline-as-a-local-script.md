---
id: "0009"
title: Local delivery — one environment on this computer, the pipeline as a local script
status: accepted — decided by the user on 2026-12-26 (OQ-3)
date: 2026-12-26
author: architect
---

# 0009 Local delivery, pipeline as a local script

## Context

[[prd]] §7 forbids the product being reachable from another machine before sign-in exists, and sign-in is out of the MVP ([[0004-owner-on-every-record-no-sign-in-in-mvp]]). So no hosted environment is possible; the question was only where the product runs for delivery and where the pipeline that re-runs the checks lives. `config.yml` came from the template with `staging` and `production`, `deploy.continuous: true` and an empty delivery branch. The team's protocol asks for an independent re-run of the `verify` commands and of the evidence ledger before anything is published.

## Decision

- **One environment, `local`:** the application built from the delivery branch, running on this computer on the loopback address.
- **The pipeline is a script in the repository, `scripts/pipeline`** (plain `sh`), run on this computer by the deploy role after each commit on `main`, and runnable by hand. From a clean checkout of the commit it runs every `verify` command, `ledger.sh verify` and `audit.sh`, builds the application, replaces the local instance it started earlier, and runs a smoke check (`/api/health`, first screen). It stops at the first failure and writes its result to the cycle's `deploy.md`.
- **Delivery branch `main`; no remote.** Nothing is pushed.
- `deploy.environments` in `config.yml` becomes the single entry `local` (`how: sh scripts/pipeline`, `confirm: false`); `staging` and `production` are removed; `tools.ci` stays empty. The foundation spec makes this edit — text in [[architecture]] §8.

## Alternatives

- **A private repository on a git host with a hosted pipeline.** Every push verified again on another machine; branch protection possible. Not chosen now: the user must create the repository and grant access, and statement samples must never be pushed. Remains the natural next step — the hosted pipeline would call the same script.
- **A local container.** Closest to a future hosted deployment. Not chosen: Docker needed to run the product and more to build in the foundation, for no requirement.
- **Hosted staging or production.** Not available: no sign-in.

## Consequences

- Nothing to pay, no account to create, no data leaves the computer — consistent with SR-1 and SR-4.
- The re-run of the evidence is on the same machine and account as the work. A clean checkout catches what only worked in the working folder; it is **not** an independent party. Protected history (no force-push, required checks, signed commits) does not exist without a git host. The ledger still shows when a sealed report was edited, but someone with the machine can rewrite the ledger and the history together. If stronger guarantees are wanted, the first alternative adds them without a design change.
- The repository exists in one place. Until a remote or a backup exists, losing this machine loses the work — a step only the user can take.
- The `production` approval point never fires, since no environment asks for confirmation.
- The form of what the script builds and starts follows [[0008-technology-stack]]: one executable (`rust`) or a package run by the Python runtime (`python`). The script's steps are the same.

## Amendments

**2026-12-26 — after the design audit ([[design]], findings 5, 6 and 7) and the approval of the architecture.**

- The pipeline's tests never run against the person's store: every test run uses a temporary storage folder and a port other than the default, and the end-to-end harness fails before starting if the resolved storage location is the default one.
- `verify.dependency_audit` is `sh scripts/dependency-audit`. It fails — never passes — when the advisory database is missing, could not be fetched, or is older than 7 days; it checks licences and sources of the whole Rust tree and audits the whole npm tree, build chain included. Until the database can be fetched from this machine the audit is "not run" and the foundation gate stays open.
- `verify.secret_scan` is `sh scripts/secret-scan`: gitleaks with added rules for Portuguese IBANs, card numbers and tax or phone numbers, plus a check that no statement file is tracked outside the fixture folders.
- The smoke check also proves the start-up token: a request without it is refused, one with it is accepted ([[0010-start-up-token-on-the-loopback-api]]).
- `config.yml` was edited by the architect with revision 3 of the architecture (not left to the foundation spec): `deploy.branch: main`, the single environment `local` at `http://127.0.0.1:8765`, `infra.provider: local`, `tools.ci` naming the local script.

**2026-12-27 — after the security audit of cycle 01 (findings F1 to F3 and C1).**

- "No remote" is no longer true. The repository has a remote on GitHub, reported as public by the audit, and the user authorized pushes to `main` on 2026-12-26. There is still no hosted pipeline. Consequence: personal data in a commit is published by the push, so the scan must look at files **before** the commit.
- `scripts/secret-scan` also covers untracked files and decodes UTF-16 (SP-002, T-039). Whoever commits runs it after staging and before the commit, and again before a push.
- The local environment has no fixed address: [[0015-free-port-at-each-start-and-one-instance-per-data-folder]]. The smoke check reads it from `session.address`.

**2026-12-27 — [[0018-one-file-per-system-built-by-github-actions]] (proposed).** "No hosted pipeline" changes in one part: GitHub Actions builds and tests the program for Windows and macOS. This script stays the gate of every commit, and the environment is still one.
