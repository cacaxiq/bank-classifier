---
id: T-083
title: Incomplete months on the report screens
spec: SP-020
story:
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-27
---

# T-083 Incomplete months on the report screens

Spec: [[SP-020-months-that-look-complete]]

## What to do

SP-020 Behavior 4 to 7. The sentence about an account behind is one component, used by "Evolução" and "Relatório".

## Contracts and boundaries

- Consumes `accounts_behind`; starts on the contract, with invented answers, and needs T-082 only for the end-to-end tests. The rule of Behavior 1 and 2 is not repeated in the interface: it draws from `in_doubt_from`.
- Works in `screens/evolution`, `EvolutionScreen`, `screens/report`, one new component, `screens/import/Confirmation.tsx`, and its own lines of `messages.evolution`, `messages.report`, `messages.import`, `components.css` and the gallery. `MonthColumns` keeps its properties.
- The tests of SP-013 that hold the sentence that goes away, or "Mês incompleto", change to the new text and prove the same. No other test is changed.
- The same dev-frontend goes on to T-036.

## Acceptance criteria covered

SP-020/TC-1, TC-3 to TC-9 (as seen).

## Required tests

- Unit: the marks of each month from the answer; the options of "De" and "Até"; when the coincidence is said.
- UI: TC-1 and TC-5 to TC-9 — three engines. Accessibility as in the spec.
- Seen by the dev at 320 px, with a category followed and an account behind: at most two sentences about what is missing before the chart.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
