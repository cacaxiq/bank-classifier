---
id: T-089
title: Last corrections on the screens
spec: SP-021
story:
owner: dev-frontend
status: done
depends_on: [T-086]
date: 2026-12-27
---

# T-089 Last corrections on the screens

Spec: [[SP-021-last-corrections]]

## What to do

SP-021 Behavior 1 (the sentence and the detail, in "Evolução" and "Relatório"), 3 (the mark and its note) and 5 (one sentence after everything is deleted).

## Contracts and boundaries

- Consumes `unmatched_payment_date` and `months_without_checking`. Starts on the contract; the end-to-end tests need T-087.
- Works in `screens/evolution`, `screens/report`, the message of the deletion, and its own lines of `messages/pt-PT.ts` (`evolution`, `report`, `settings`). When it ends, the same agent goes on with T-025.

## Acceptance criteria covered

SP-021/TC-1, TC-3, TC-5 (as seen), TC-7.

## Required tests

- Unit: the detail for each of its cases, with one and two cards.
- UI and accessibility as in the spec, three engines.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — done.** All three behaviors, on the real program.

- **The proof** (Behavior 1): `AccountsBehind` says one more sentence with the date of the bill, in "Evolução" and "Relatório"; "E se não faltar nada?" then says only what ends the warning. With two cards both say it, because the bill cannot be given to one of them; a checking account keeps its own detail.
- **The month in the middle** (Behavior 3): `partial.ts` marks it as incomplete in everything, with "sem movimentos da conta à ordem" in the table and above the drawing. When another account had stopped before, only this note is said there: it says it all. No sentence above the chart.
- **After everything is deleted** (Behavior 5): the message has the second sentence. `deletedBefore` now answers with a title and a text.

Files: `screens/AccountsBehind.tsx`, `screens/evolution/partial.ts`, `screens/deleted.ts`, `screens/FirstRunScreen.tsx`, own lines of `messages/pt-PT.ts`; the gallery (`report-data.ts`, `report-samples.tsx`, three views); [[design-system]]. No text that the spec does not give.

Tests, run and passed:
- `pnpm --dir web test`: SP-021/TC-1, TC-3, TC-5, TC-7 in `partial.test.ts`, `EvolutionScreen.test.tsx`, `ReportScreen.test.tsx`, `SettingsScreen.test.tsx`.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e incomplete-months deletion`, with a release program that has the part of T-087: TC-1 and TC-3 in one journey, TC-5, TC-7; axe in both themes, 1280 and 320 px.

**A test of before changed its expectation:** SP-020/TC-1 (`incomplete-months.spec.ts`) has a card that stopped with three later bills, so by SP-021 its detail is now the one of the proof. The earlier detail stays tested in `EvolutionScreen.test.tsx`.

**Asked in the middle by the orchestrator** (pipeline of cycle 09 stopped by `HomeScreen.test.tsx` on a busy machine): long names are put in at once in `HomeScreen.test.tsx` and `CategoriesScreen.test.tsx`, the only other place with the pattern. `web/test-setup.mjs` (in `vite.config.ts`) stops a test that ran out of time at its next key or press, in every file; `src/ended-test.test.tsx` proves it and was seen to fail without it. No limit raised, no case dropped. `HomeScreen.test.tsx` five times with the machine at a load of 23: 5 of 5.

- **Not verified:** Firefox, WebKit, Windows and macOS (they run on GitHub); a real screen reader.
- **Skipped or deviated:** none.
- **Only the user can do:** none.
