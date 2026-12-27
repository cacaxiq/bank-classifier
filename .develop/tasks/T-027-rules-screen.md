---
id: T-027
title: Rules screen
spec: SP-010
story: S-004
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-026]
date: 2026-12-26
---

# T-027 Rules screen

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

Screen "Regras" as SP-010 Behavior 7: all rules loaded oldest first and filtered in memory by text and category without changing the order, the sentence that explains the order, the table with position and decided count, the create/change form with the preview block, the held-back message after saving (components of T-019), delete with confirmation; and the link to this screen in the held-back message of "Movimentos". The search text never goes into the address or to the server.

## Contracts and boundaries

- Consumes: the rule operations and `previewRule` (with `rule_id` when changing).
- Adds the navigation entry "Regras".

## Acceptance criteria covered

S-004/AC-7, AC-8, AC-9, AC-10 (as seen).

## Required tests

- UI: order kept while searching, create, change (message present and absent), delete, the link from "Movimentos" — three engines; the address never holds the search text.
- Accessibility: axe on screen, form, message and dialog; keyboard only.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
