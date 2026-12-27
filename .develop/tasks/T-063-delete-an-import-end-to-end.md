---
id: T-063
title: Delete an import, end to end
spec: SP-016
story: S-008
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-056, T-062]
date: 2026-12-27
---

# T-063 Delete an import, end to end

Spec: [[SP-016-import-history-and-delete-an-import]] · Story: [[S-008-delete-my-data]]

## What to do

- The list that changed between two pages, in "Movimentos" (SP-016 Behavior 5): only for "Anterior" and "Seguinte".
- The journey on the real program: two files that overlap, a rule taught, the first import deleted, the second file imported again.

## Contracts and boundaries

- Works in `TransactionsScreen` after T-062 has finished with it. No change to the contract.

## Acceptance criteria covered

S-002/AC-10, S-008/AC-1 to AC-3 (as seen); SP-016/TC-2, TC-3.

## Required tests

- UI, three engines: the journey; cancel changes nothing; TC-2 with two windows; a page read again after a correction stays where it is.
- Accessibility: axe on the history and the dialog in the real program; the deletion by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
