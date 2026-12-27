---
id: T-090
title: Journeys, limits and every screen, on the delivered file
spec: SP-022
story:
owner: dev-frontend
status: done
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

**2026-12-27, dev-frontend. Done**, against a program with T-015, T-016, T-024, T-025, T-051, T-087 and T-089 in review.

- `web/measured/`, run by `pnpm --dir web measured`: `journeys.spec.ts` (J1 to J6, one after the other on the same data, 247 figures compared with the rows of the files; then the connections, the folder after the deletion, and what the program wrote), `limits.spec.ts` (the screens and the imports), `checks.spec.ts` (the checks seen to fail). One test at a time, Chromium, no retry, 12 minutes at most.
- J1 to J6 are **one test**: Playwright starts another process after a failure, and the data would be lost between them. A journey that stops halfway writes its line, `not met`, and the ones after it do not run.
- Each action of the person counts 5 s, an estimate, on top of the real time. The time of a screen is taken frame by frame, the slowest of three.
- The connections are looked at from the first moment of the process, at each opening. A look that sees no connection is not counted, because the program always listens.
- `web/e2e/every-screen.spec.ts`: every entry of the navigation, five details with an address, the first run, the three steps of "Importar"; and the accessibility tree of "Relatório" and "Evolução", wide and narrow. `web/e2e/filling.ts` and `reading-reports.ts` hold what was in one test and is now used by several; `year.spec.ts` compares the same as before.
- `web/package.json` has the script; `web/tsconfig.json` has the new folder.

**Run here**, release build of the shared tree at 18:41 UTC, Linux, Chromium

| Measure | Value | Target |
|---|---|---|
| J1 | 71,3 s: 1,3 s of the program and 14 actions | under 300 s |
| J2 | 30,8 s: 0,8 s and 6 actions | under 60 s |
| J3 · J4 · J5 · J6 | 56,0 · 41,0 · 87,2 · 35,7 s; 30, 103, 74 and 12 figures equal | every figure to the cent |
| Movimentos · Relatório · Evolução 24 · 60 months · Grupos | 0,47 · 0,23 · 0,33 · 0,35 · 0,29 s | under 2 s |
| 5 000 rows, CSV · Excel, beside 20 000 | 0,41 · 0,35 s | under 10 s |
| Connections of the program · requests of the page elsewhere | only 127.0.0.1, in 8 looks · 0 of 125 | none |
| Left in the folder after J6 · private texts in the output and the log | 0 of 58 · 0 of 295 | none |

- `measured`: 10 passed in 31 s. With `unshare --net` and only the loopback raised: 9 passed, 1 skipped (the process that connects elsewhere, which cannot without a network), all targets met.
- `e2e`: 144 passed. Interface suite: 713 passed and 1 expected to fail; 97,5% of the lines. Lint, types, `secret-scan`, `criteria-check` (86 of 86): passed.
- The lines pass through the filter of the workflow: 17 of 17 read.

**Seen to fail**: a target of 1 ms (five lines `not met`, with how much over); a description and an amount added to the output (2 found); a process that listens to other computers, and one that connects to 192.0.2.1; "Grupos" while the program had no groups to give, which is an entry without data.

**Not verified**
- The file GitHub delivers, and Windows and macOS: here it was a build of the same sources. The commands that look at the connections there (`lsof`, `Get-NetTCPConnection`) were tried only on invented answers.
- A connection shorter than the second between two looks. The run without a network covers it in part: nothing needed one.
- Firefox and WebKit for `every-screen.spec.ts`.
- How long a person really takes.

**Skipped or deviated**
- J1 uses names of columns that are unknown but for "Data": with none known, the mapping is not remembered (SP-005 Behavior 5b) and J2 would ask for it again.
- The store of the limits has one of its 20 000 movements 60 months back, so that "Evolução" can be asked for 60.

**Only the user can do**
- None.
