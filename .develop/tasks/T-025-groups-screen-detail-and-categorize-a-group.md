---
id: T-025
title: Groups screen, group detail and categorizing a group
spec: SP-009
story: S-006
owner: dev-frontend
status: done
depends_on: [T-086, T-089]
date: 2026-12-26
---

# T-025 Groups screen, group detail and categorizing a group

Spec: [[SP-009-group-transactions-by-merchant]] · Story: [[S-006-group-transactions-by-merchant]]

## What to do

Screens "Grupos" and group detail as SP-009 Behavior 5: period, account and direction filters kept in the address as months, ids and enumerated values; the table; the detail; "Escolher categoria" for an uncategorized group opening the rule dialog of SP-006 pre-filled with the group's `rule_text`; afterwards the message with "Anular regra".

## Contracts and boundaries

- Starts on the contract, before T-024 ends; its end-to-end tests need T-024. After T-089, by the same agent. Does not touch the import screen, which T-017 changes at the same time.
- Consumes: `listGroups`, `listTransactions?group_id=`, the rule dialog component.
- Adds the navigation entry "Grupos". Months are chosen from lists, as in "Evolução" (T-034).

## Acceptance criteria covered

S-006/AC-1 to AC-7 (as seen).

## Required tests

- UI: filters, table, detail, AC-7 and undoing the rule, a group that is gone — three engines; assert no description text in any address.
- Accessibility: axe on both screens; filters and table by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — done**, on the real program with the calculation of T-024 as it was at 17:58 UTC.

- **"Grupos"** (`/grupos`): period, account and direction, and the page, in the address; the table, the largest first; "Escolher categoria" in the row of a group without any category. The rule dialog opens filled in with `rule_text` and the direction, shows what would change, and nothing changes before "Criar regra". Then the message with "Anular regra" and the focus on the name of the group.
- **A group** (`/grupos/grupo?group_id=…`): name, figures, category with the same choice, movements. Gone, or without movements in those months: said, with the way back, which puts the focus on the row she came from.
- The name of a group comes only from the list of groups, so the screen looks for it there: first in the page of the address, then from the largest, 200 at a time. It is in no address, not in the visit, and not in the title of the tab ("Grupo"), because the browser keeps those.

Files: `screens/GroupsScreen.tsx`, `GroupScreen.tsx`, `screens/groups/`; `components/CategoryPick.tsx`, taken out of `CategorySelect` so that a movement and a group are chosen in the same way; `Page` (`title`, `headingRef`); `RuleCreatedMessage` (the movement corrected is optional); `LimitedTo` ("Voltar ao grupo"); `App.tsx`, `navigation.ts`, `components.css`, `messages/pt-PT.ts` (`groups`, and two texts of `rules.created`); the gallery (17 views, 5 with a choice made); [[design-system]].

Tests, run in a copy of the tree, Chromium:
- `pnpm --dir web test`: 712 of 712, with two workers. On the machine at a load of 30 five tests of other screens ran out of time or of the second they wait for something; none of them writes into another any more.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test`: 42 of 42, axe in both themes, 1280 and 320 px.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 137 passed, 3 failed: `formats.spec.ts` (TC-7, TC-9) and two of `import.spec.ts`, of the import screen and its reading, still being written by T-016 and T-017. `groups.spec.ts`: 4 of 4 (AC-1 to AC-7, TC-1).
- Lint, types and the secret scan pass.

Texts that no spec gives: the block `groups` of the catalogue but for the names the spec fixes.

- **Not verified:** Firefox, WebKit, Windows and macOS (GitHub); a real screen reader; the time of a group's screen with 20 000 movements (T-090); the exception of SP-009 Behavior 1a on the screen, only its API is tested.
- **Skipped or deviated:** the table of a group has one column more, "Categoria", only when its movements are in several: it is what tells which one is wrong. "Corrigir em Movimentos" and the way back are not in the spec: without them a wrong category could be seen there and not corrected.
- **Only the user can do:** none.

**2026-12-27, after QA of cycle 10 — findings 1 and 2.**
- The page of a group no longer says that all of them change: "Escolha uma e veja quais mudam, antes de criar a regra."
- The dialog says how many of those that change are of other groups, and how many of this one stay out. Both come with every answer to the text or the direction, so a text edited by hand updates all of it. The message afterwards says how many stayed out, with the way to them.
- **The group is asked for without its period and account** (`GroupAsked` with only the id and the direction), because the rule is of every month: in March she sees 2, and the dialog speaks of the 4. How many are of other groups is what the rule applies to, less what it takes of the group.
- A group in several categories where some movements have none still offers the choice, on its page, with how many they are. In the row of the list it stays "várias": `Group` does not say how many have no category, and asking for each row would be one request a row.
- A group deleted meanwhile (`404`): the dialog closes and it is said; no rule is created.

Files: `screens/groups/`, `GroupScreen.tsx`, `GroupsScreen.tsx`, `rules/RulePreviewBlock.tsx`, `RuleFormDialog.tsx`, `RuleCreatedMessage.tsx`, own lines of `messages/pt-PT.ts` and `components.css`; the gallery (`group-taken-in-part`, three looks); [[design-system]].
Tests: four new in `GroupsScreen.test.tsx`, seen to fail against the code before; one journey in `e2e/groups.spec.ts`, axe in both themes, 1280 and 320 px.

Run on a copy of the shared tree of 20:14 UTC: unit 727 of 727 with three workers; `e2e groups rules correction` 27 of 27 in Chromium; gallery 42 of 42, before the last change of one sentence and of the order of two lines. Lint, types and the secret scan pass. **Not verified:** Firefox, WebKit, Windows, macOS; the whole end-to-end suite, which was not repeated. **Skipped or deviated:** the row of the list, above. **Only the user can do:** none.

**2026-12-27, after the review of cycle 10 — suggestion 4.** One test for each fault, each seen to fail with it: `readMovements` without `counted_as` and `wholeGroup` always `out` (`GroupsScreen.test.tsx`); the sign of another header and `rejected_row_count` not cleared (`ImportScreen.test.tsx`, where the whole import screen is). No code of the import changed.
**What was already in the category is not told as left behind.** After the rule, the movements of the group that are not in its category are counted again (`createForGroup`): only those are said to have stayed out, and with none the message is a success. Before it, the sentence of the application stays and one more says how many are already there: the answers do not tell which of those left out they are.
Unit tests, `e2e groups` in Chromium, lint, types and the secret scan run again and passed; the gallery was not.
