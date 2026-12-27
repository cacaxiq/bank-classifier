---
id: T-019
title: Category control and rule proposal dialog
spec: SP-006
story: S-003
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-018]
date: 2026-12-26
---

# T-019 Category control and rule proposal dialog

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

In "Movimentos", as SP-006 Behavior 6: the category select per row saving at once and refreshing the summary; the "Definida manualmente" mark; the dialog "Criar uma regra?" with editable text, direction choice, the live **preview block** (how many match, how many take the category, and the older rules that keep the others), both outcomes, validation message and focus handling; and the **held-back message** after creation, in the exact pt-PT sentences of Behavior 6, staying until closed and absent when nothing is held back. Build the dialog, the preview block and the message as reusable components — SP-009 and SP-010 use them too.

## Contracts and boundaries

- Consumes: `correctCategory`, `previewRule`, `createRule`, `GET /api/categories`.

## Acceptance criteria covered

S-003/AC-1, AC-2, AC-3, AC-5, AC-6, AC-8, AC-9, AC-10, AC-11 (as seen).

## Required tests

- Unit: dialog state; preview refresh; validation; message with one, several and no held-back rules, singular and plural.
- UI: correction, both dialog outcomes, shortened text changing the preview, the held-back message present and absent, the manual mark — three engines.
- Accessibility: axe with the dialog open and with the message shown; message closed by keyboard; keyboard only; focus in and back; messages announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
