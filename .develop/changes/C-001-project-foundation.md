---
id: C-001
type: feature
title: Project foundation
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-001
story:
cycles: [01]
commits: [2db1950]
published: local @ 2db1950
---

# C-001 Project foundation

## Request
From the project owner, on approving the specs: "I want to see the agent running, the dashboard working... if it finds a bug, a problem, it goes back into the process until the site is ready." SP-001 is the first spec of the approved plan.

## Why
The path from a commit to the running product must exist before any feature is written.

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A program that opens a first screen in the browser, reachable only from this computer and only with the link it creates at each start. A commit reaches the running product with one command.

## Trace
- Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]
- Tasks: T-001, T-002, T-003, T-004
- Reports: cycles/01/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 76 tests, scans clean |
| review | approved |
| security | approved: 2 medium, planned in SP-002 |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a screen reader.

## Skipped or deviated

## Only the user can do
