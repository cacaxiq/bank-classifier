---
id: T-074
title: Which import has the rows of a file
spec: SP-019
story: 
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-073]
date: 2026-12-27
---

# T-074 Which import has the rows of a file

Spec: [[SP-019-corrections-after-the-card]]

## What to do

SP-019 Behavior 1 and 2, test-first: when a file is told to be in another account, when that asks for a confirmation, and which import of that account holds most of its rows.

## Contracts and boundaries

- Works in `core/importing/elsewhere.rs`, `import.rs`, the port and `importing/store.rs`, `imports_http.rs`. Nothing in `reporting`.
- The check stays inside the unit of work of the import. The import stops only with `confirmation_required`.
- Only accounts and imports of the current owner. The log keeps identifiers and codes.
- The same dev-backend goes on to T-022.

## Acceptance criteria covered

SP-019/TC-1, TC-2, TC-3 (API side).

## Required tests

- Unit: the table of Behavior 1 at its limits; most rows in one of three imports, and a tie.
- Business: TC-1 with the deletion in between; TC-2; TC-3; the contrary sign as today; the time with 12 accounts of 5 000 movements, reported.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
