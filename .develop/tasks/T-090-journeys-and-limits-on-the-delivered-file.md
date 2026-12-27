---
id: T-090
title: Journeys, limits and every screen, on the delivered file
spec: SP-022
story:
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-016, T-017, T-024, T-025, T-087, T-089]
date: 2026-12-27
---

# T-090 Journeys, limits and every screen, on the delivered file

Spec: [[SP-022-the-last-gate]]

## What to do

- `web/measured/`, its configuration and the script `measured` of `web/package.json` (SP-022 Behavior 2): J1 to J6, the import of 5 000 rows, the screens with 20 000 movements, and what the program wrote. Reuses `web/e2e/harness.mjs`; the output of the program goes to a file of the temporary folder, only here.
- The connections of the program during J1 to J6, for the three systems (Behavior 4).
- In `web/e2e`, the test of every screen, from the navigation, with the accessibility tree of the two report screens (Behavior 3).

## Contracts and boundaries

- The command, `pnpm --dir web measured`, and the line `MEASURED | …` are agreed with T-091, which can start at once.
- Changes no code of the product. A fault it finds goes to the task of that screen.
- Large CSV files are built by the test; the `.xlsx` of 5 000 rows is a fixture of T-015. No new dependency.
- No token in the output.

## Acceptance criteria covered

SP-022/TC-3, TC-4; the part of TC-2 that runs.

## Required tests

- Each check seen to fail: a target of 1 ms, a process that connects elsewhere, a description written in the output, an entry of the navigation without data.
- Report the figures of the machine of the team, also once with `unshare --net` and only the loopback raised.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
