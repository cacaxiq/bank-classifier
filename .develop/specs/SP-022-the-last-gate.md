---
id: SP-022
title: The last gate — is the product finished
type: feature
status: in progress
order: 22
wave: 15
depends_on: [SP-005, SP-009, SP-014, SP-017, SP-021]
story:
owners: [dev-frontend, infra, qa]
priority: 1
estimate: M
change: C-024
version: 1
external:
date: 2026-12-27
---

# SP-022 The last gate — is the product finished

## Goal

The eight lines of "When the product is finished" ([[plan]]) are gone through once, on the very file the owner downloads, and what was seen is written in one place. Then the team stops.

## Scope

Included: the journeys and the limits as tests that run on the delivered file on Windows and on both Macs; a check that every criterion has a test that names it; the checklist and its report.

Not included: any new function; a real screen reader; a second kind of file to download.

## Behavior

**1. "The file" and "the run".** The delivered version is the last commit on `main` that touches the product. Its run of `program.yml` must be green. Each check runs on `por-testar`, whose SHA-256 the last job compares with the build before it gives the file its name: so what is tested **is** what is downloaded. Commits with records or the guide only do not start a run and do not change the version.

**2. The measured suite**, `web/measured/`, run by `pnpm --dir web measured`: its own configuration, **one test at a time**, Chromium only, no retry, invented data only. It uses the harness and the network block of `web/e2e`, and `BANK_CLASSIFIER_E2E_PROGRAM` for the file. It keeps the output of the program in the temporary folder of the test. Each measure is one printed line, `MEASURED | <name> | <value> | <target> | <met or not>`, and a target not met fails the test.

| Test | What it does | Target |
|---|---|---|
| J1 | Start of the program, first run, account, a file with unknown column names, mapping, totals, one correction with its rule | program time + 5 s for each action of the person: under 5 min |
| J2 | Program closed and opened, new file that overlaps, no mapping asked, "Relatório" | the same: under 1 min |
| J3 | Account of the card, its file, the bill counted once | every figure to the cent |
| J4 | "Relatório" of two months, a figure followed to its movements, "Evolução", "Grupos" | the same |
| J5 | A category renamed, one created, one marked as fixed, a rule deleted | reports follow |
| J6 | One import deleted, then everything | first run; nothing left in the folder |
| Import | 5 000 rows in CSV, and the same in `.xlsx`, through the screen, with 20 000 movements already there | under 10 s each |
| Screens | "Movimentos", "Relatório", "Evolução" (24 and 60 months), "Grupos" with everything, with 20 000 movements over 24 months, two accounts and 200 rules: from the click to the last figure | under 2 s each |
| Private | After J1 to J6, the output and the log of the program | none of the names, descriptions, file names and amounts used |

The 5 seconds for each action are an estimate, said as such: no script proves how long a person takes. The targets are the same on the hosted machines, which are slower than an ordinary laptop: the figures of cycle 09 were some ten times under them. A target is never raised to pass; the figure is written in any case.

**3. Every screen, both themes.** In `web/e2e`, one test in the three engines opens **every** entry of the navigation, the details that have an address, the first run and the three steps of "Importar", with data, and runs `inEveryLook` (light and dark, 1280 and 320 px, axe, no sideways scroll). The list comes from the navigation itself, so a new screen cannot be forgotten. For S-007/AC-13, on "Relatório" and "Evolução" it also compares the accessibility tree (`ariaSnapshot`) with the figures: each one is there with the name of its row and column.

**4. No request to another address.** Two proofs, both during J1 to J6:
- *The page*: the network block of the harness, with nothing blocked, because nothing asked.
- *The program*: every second, the connections of its process are listed (`lsof -nP -a -i -p` on the Macs, `Get-NetTCPConnection -OwningProcess` on Windows, `/proc` on Linux). Anything but `127.0.0.1` fails. The check is seen to fail with a small process that connects elsewhere.
- On the machine of the team, once more with no network at all: `unshare --net`, with only the loopback raised.

**5. Every criterion has a test that names it.** `scripts/criteria-check.mjs`, no dependency: reads the criteria of S-001 to S-008 and looks for them in `backend/`, `web/` and `scripts/` (`S-001/AC-4, AC-5`, `AC-1 to AC-6` and `AC-4 and AC-5` are understood). Prints one line for each criterion with its files, and fails when one has none or when a test names one that does not exist. It runs in `verify` (`config.yml`, beside `workflow-test.mjs`), and is shown to fail first. That the test proves the criterion is judged by QA, not by the script.

**6. The checklist.** Who goes through it is QA ([[T-092-last-gate]]), after the gate, the push and the green run. Everything is written in `.develop/cycles/10/last-gate.md`, one section for each line, with command, result and evidence; the last line is the verdict.

| Line of [[plan]] | Who | How | Met when |
|---|---|---|---|
| 1 Every criterion | QA | `criteria-check`; the 86 in a table, each with its test and the run where it passed; each test read once against its criterion | 86 with a test that proves it; every spec accepted |
| 2 Opens by double click | infra wrote it, QA reads it | The summary of the run: three machines, every suite, nothing "NOT VERIFIED"; the two files downloaded as the guide says, their SHA-256 and version compared with the summary | All equal, all green |
| 3 J1 to J6 | the run; QA on the machine of the team | Behavior 2 on the three systems; once more without a network (Behavior 4); and by the reader of line 7 | Table with the times on the four machines, all met |
| 4 The figures | QA, only on the machine of the team | The five real files, by script and with counts only, on a build of the same commit: each movement once; income, spending, every category, group and month equal to a separate reading of the files; the comparison seen to fail with one cent changed. Nothing of it is copied to the repository or to GitHub | No difference |
| 5 The limits | the run; QA | Behavior 2, 3 and 4. Personal data: `secret-scan`, and a script outside the repository that looks for every description, name and number of the real files in every file of the history (count only; the texts of the starting rules are left out) | Targets met; axe clean; 0 found |
| 6 Nothing above low | orchestrator, checked by QA | The board; each low one is closed or is in a table of [[plan]] | No open high or medium |
| 7 The gate and the guide | orchestrator runs `sh scripts/pipeline`; QA | `deploy.md` of the last commit. The guide: a new agent that is given **only** the text of the guide, a browser, the program and an invented bank file, and does sections 3 to 7; for 1 and 2 it says what it would press. It reports each place where it stopped or guessed. README and guide have no "ainda não" or "still to come" for what exists | Published; no step that cannot be followed |
| 8 The owner | the owner | Behavior 7 | Their answer, copied in |

**7. What is left for the owner, once, and nothing more.** The owner already opened the program on their computer. One sitting:
1. Change to the last version, by section 6 of the guide (with the copy of the data).
2. Import the files of the bank until the same day, and look at one month in "Relatório".
3. Say what stopped them, or that nothing did.

The team does not wait open for it: with lines 1 to 7 met, the state is "finished, waiting for the word of the owner". What stopped them is corrected if it is high or medium; everything else goes to "Next".

One more question for the owner, because only they can say yes: when this gate has passed, the copies of the real files that the team was given are not needed any more; they are deleted only after that yes.

**8. If a line fails.** High or medium: corrected in this cycle, with the second look that every cycle has, a new run, and then only the lines it touches, always with 2 and 7. Low: accepted in [[plan]] or sent to "Next"; it opens no new round.

**9. What stays "not verified"**, said plainly in the report and to the owner:
- A real screen reader. S-007/AC-13 is met by keyboard and by the accessibility tree; nobody heard it.
- How long a person really takes in J1 and J2.
- Excel files of a real bank, and any file of a bank other than the first; separate debit and credit columns.
- The owner's real files on Windows or on a Mac: only the owner has them there.
- The change from 2026-12-27-120b005 on Windows and on a Mac: proved on Linux with that version, and on the three systems with data of another build.
- The Portuguese names of the buttons of Windows and macOS; a computer with Smart App Control on; versions of macOS other than that of the runners.
- Loss of power while writing: only killed processes.

## Acceptance criteria

- **SP-022/TC-1** — Given the stories, When `criteria-check` runs, Then 86 criteria are listed, each with at least one test; given a criterion taken out of a test, or a test that names S-009/AC-1, Then it fails and names it.
- **SP-022/TC-2** — Given a push to `main`, Then the measured suite runs on the delivered file on the three machines, its lines are in the summary of the run, and a failure stops the delivery.
- **SP-022/TC-3** — Given J1 to J6, Then no connection but `127.0.0.1` was seen, from the page or from the program; given a process that connects elsewhere, Then the check fails.
- **SP-022/TC-4** — Given every screen, Then axe has no violation in both themes at 1280 and 320 px; given an entry added to the navigation, Then the test covers it without a change.
- **SP-022/TC-5** — Given the workflow with the new step, Then `workflow-test.mjs` passes with the fingerprints that were read, refuses it when the step is missing, and security has looked at the change.
- **SP-022/TC-6** — Given `last-gate.md`, Then it has the eight lines, each with who, command, result and evidence, and the list of Behavior 9.

## Contracts and data

- No operation, schema, migration or dependency. New: `web/measured/`, the script `measured`, `scripts/criteria-check.mjs`, one step of the workflow.

## Tasks

1. At the same time: [[T-090-journeys-and-limits-on-the-delivered-file]] — dev-frontend · [[T-091-criteria-check-and-the-measured-suite-on-github]] — infra
2. After the gate, the push and the green run: [[T-092-last-gate]] — qa

T-090 and T-091 are part of the cycle and of its commit; T-092 is not: it changes no code. The spec is accepted with the verdict of T-092.

## Tests

- The tests are the deliverable: Behavior 2 to 5. Each new check is seen to fail first (lesson 1).

## Depends on

- SP-005, SP-009, SP-021: the last functions; the gate has to see them.
- SP-014: J6. SP-017: the file and the run.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New. Why: "finished" was a list in the plan without who proves it and where it is written. The alternative, a last pass by hand on Linux as in every cycle, would leave the owner's own file unmeasured. Change record: to be opened by the orchestrator.
