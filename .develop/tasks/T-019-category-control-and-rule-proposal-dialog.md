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

In "Movimentos", as SP-006 Behavior 6: the category select per row saving at once and refreshing the summary; the "Definida manualmente" mark; the dialog "Criar uma regra?" with editable text, direction choice, live count, both outcomes, validation message and focus handling. Build the dialog as a reusable component — SP-009 and SP-010 open it too.

## Contracts and boundaries

- Consumes: `correctCategory`, `previewRule`, `createRule`, `GET /api/categories`.

## Acceptance criteria covered

S-003/AC-1, AC-2, AC-3, AC-5, AC-6, AC-8, AC-9 (as seen).

## Required tests

- Unit: dialog state; count refresh; validation.
- UI: correction, both dialog outcomes, shortened text changing the count, the manual mark — three engines.
- Accessibility: axe with the dialog open; keyboard only; focus in and back; messages announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
