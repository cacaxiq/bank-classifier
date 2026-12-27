---
id: T-092
title: The last gate
spec: SP-022
story:
owner: qa
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-085, T-088, T-090, T-091]
date: 2026-12-27
---

# T-092 The last gate

Spec: [[SP-022-the-last-gate]]

## What to do

SP-022 Behavior 6, in order, after the commit is on `main` and its run is green. Write `.develop/cycles/10/last-gate.md`, one section for each of the eight lines: who, command, result, evidence.
1. Take the version, the SHA-256 and the `MEASURED` lines from the run. Download the two files as the guide says and compare.
2. Line 1: the table of the 86 criteria.
3. Lines 3 and 5 on the machine of the team, once with the network and once without.
4. Line 4 with the real files: counts only, outside the repository, folders deleted and checked.
5. Line 7: the agent that reads only the guide. Give it the text of the guide, the program, a browser and an invented bank file; nothing of the repository.
6. Lines 6 and 8: read the board; write for the owner the three steps of Behavior 7, in Portuguese of Portugal, short enough to be sent as they are.
7. The list "not verified" (Behavior 9), corrected by what was seen.

## Contracts and boundaries

- Changes no code, test, guide or spec. A finding goes to its owner with its severity; Behavior 8 says what happens then.
- The runs on GitHub are public: no real file goes there, nor any text of one to a report.

## Acceptance criteria covered

SP-022/TC-6; the verdict of the eight lines.

## Required tests

- None new. The comparison of line 4 is seen to fail with one cent changed; the search of line 5, with a text that is there.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
