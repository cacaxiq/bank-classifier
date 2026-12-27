---
id: T-079
title: What a rule leaves behind, in "Regras"
spec: SP-008
story: S-004
owner: dev-frontend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-023, T-078]
date: 2026-12-27
---

# T-079 What a rule leaves behind, in "Regras"

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

SP-008 Behavior 5 in the interface: the number that leaves, in the dialog; the movements chosen by hand that stay, in the messages after a change, after a deletion and after "Anular regra".

## Contracts and boundaries

- Works in `screens/rules` and `messages.rules`. `RuleCreatedMessage` is used by "Movimentos": its properties do not change.

## Acceptance criteria covered

SP-008/TC-1, TC-2 (as seen).

## Required tests

- Unit: each message, singular and plural, with and without what stays; not said twice with the movement just corrected.
- UI: TC-2 — three engines. Accessibility: axe; the link by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — done.** SP-008 Behavior 5 in the interface.

- The dialog shows `released_count` for every change, "N movimentos deixam esta regra."; what it worked out by itself is gone (`RuleFormDialog`, `RulePreviewBlock`, `RuleEditor`).
- New `screens/rules/LeftByHand.tsx`: how many stay, the way to them, then up to five names. In the message of a change and of a deletion ("Regras") and after "Anular regra". The category is the one the rule had before.
- After "Anular regra" the movement corrected is taken out of the number and of the names, and the others are "Mais N movimentos…"; nothing is said when it was the only one. They stay in sight after "Devolver o movimento". The properties of `RuleCreatedMessage` did not change.
- When more than five descriptions stay and the one corrected is not among those named, whether it is one of them is told by its category and the text of the rule.

**Tests**: `RulesScreen.test.tsx`, `rules/RuleDialog.test.tsx`; `e2e/left-by-hand.spec.ts` (two, on the real program: TC-1, TC-2, axe in light, dark, 1280 and 320 px, the link by keyboard). The old test of the number worked out by the interface was replaced, because the number now comes from the application. Written after the first version of the code. Runs and numbers: [[T-023-categories-screen]].

Screenshot: `.develop/cycles/09/evidence/rule-left-by-hand-1280-dark.png`.

**Not verified:** Firefox and WebKit, Windows and macOS (GitHub runs them); a real screen reader. · **Skipped or deviated:** tests not written first. · **Only the user can do:** none.
