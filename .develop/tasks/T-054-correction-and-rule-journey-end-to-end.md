---
id: T-054
title: Correction and rule, end to end
spec: SP-006
story: S-003
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-018, T-019, T-053]
date: 2026-12-27
---

# T-054 Correction and rule, end to end

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

- Put the dialog and the message of T-053 in "Movimentos": opened after a correction that was saved; after either outcome the list and the summary are read again and the focus goes where Behavior 6 says.
- The journey on the real program with the network blocked: import a synthetic file with the wording of the real export, reach what is uncategorized from the summary, correct one, shorten the rule, confirm; then import a second file and see its movements arrive with the category.

## Contracts and boundaries

- Uses the real process. No change to the contract.

## Acceptance criteria covered

S-003/AC-1 to AC-6, AC-8 to AC-11 (as seen); SP-006/TC-1, TC-3.

## Required tests

- UI, three engines: the journey; both outcomes of the dialog; a rule held back, with the exact sentences; TC-1 with more than one page of uncategorized movements, down to an empty list; a correction that fails and a rule that fails.
- Accessibility: axe on the list with the dialog open and with the message shown; the whole correction by keyboard; focus when the row has left the list.
- An engine that is not installed is reported as not verified, never as passed.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
