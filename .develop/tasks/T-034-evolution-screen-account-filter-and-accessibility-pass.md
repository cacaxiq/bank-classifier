---
id: T-034
title: Evolution screen, account filter on the reports, accessibility pass
spec: SP-013
story: S-007
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-031, T-075, T-077]
date: 2026-12-26
---

# T-034 Evolution screen, account filter on the reports, accessibility pass

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

- The screen "Evolução" as SP-013 Behavior 2 and 3.
- When T-032 is done: the proof of the account filter on both screens and the pass with keyboard and screen reader (Behavior 4 and 5), correcting what it finds.

## Contracts and boundaries

- Consumes `getEvolution` and `listMonthsWithData`; can start on the contract, before T-033 ends, and beside T-032, by another dev-frontend.
- Uses `MonthColumns` (T-031), the links of T-077 and the note of T-075. Changes none of them.
- Works in the new `screens/evolution`, `messages.evolution`, and adds the entry "Evolução" (`navigation.ts`, `App.tsx`: its own lines).

## Acceptance criteria covered

S-007/AC-9 to AC-13 (as seen); SP-013/TC-1, TC-2.

## Required tests

- Unit: the options and the limits of "De" and "Até"; which dates make a month incomplete; signs of the differences.
- UI: AC-9 to AC-12, AC-9 also with a history shorter than twelve months; TC-2 — three engines.
- Accessibility: AC-13 — axe on both screens, a scripted pass with the keyboard only, assertions on names, captions and announcements; TC-1. List the pass with a real screen reader for QA as not done by this task.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
