---
id: T-007
title: Design system, shell and first-run flow
spec: SP-002
story: S-001
owner: dev-ux
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-007 Design system, shell and first-run flow

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Write `.develop/ux/design-system.md`: tokens by role, type and spacing scales, the shell (product name, navigation, main region, skip link), base components with every state (button, text field with label, hint and error, select, table with caption, message, confirmation dialog), focus style, the number, date and month formats of SP-002 Behavior 9.
- Define the first-run flow and the home screen with accounts (Behavior 10) and the copy in pt-PT (Portugal, not Brazil): screen texts, the reusable error messages, the generic failure message.
- State the navigation order for the screens the later specs add (Movimentos, Importar, Grupos, Relatório, Evolução, Categorias, Regras, Contas, Histórico, Definições) so each spec only switches its entry on.

## Contracts and boundaries

- Creates: `.develop/ux/design-system.md` (tokens, components, copy). Implemented by T-008.
- No dependency may be added (no CSS framework, no component library — [[architecture]] §9.1).

## Acceptance criteria covered

S-001/AC-1 (wording and flow).

## Required tests

- Contrast of every text and control pair checked against AA and listed.
- Keyboard order of the first-run flow written out.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
