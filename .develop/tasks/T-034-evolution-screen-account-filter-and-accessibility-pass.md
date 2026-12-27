---
id: T-034
title: Evolution screen, account filter on the reports, accessibility pass
spec: SP-013
story: S-007
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-033]
date: 2026-12-26
---

# T-034 Evolution screen, account filter on the reports, accessibility pass

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

Screen "Evolução" as SP-013 Behavior 2, with "Receitas menos despesas" by that name; the control "Conta" on "Relatório" (Behavior 3); and the keyboard and screen-reader pass of both report screens (Behavior 4), fixing whatever it finds.

## Contracts and boundaries

- Consumes: `getEvolution`; `account_id` on summary, months and groups.
- Adds the navigation entry "Evolução".

## Acceptance criteria covered

S-007/AC-9 to AC-13 (as seen).

## Required tests

- UI: AC-9 to AC-12, AC-9 also with a history shorter than twelve months — three engines.
- Accessibility: AC-13 — axe on both screens, scripted keyboard-only pass, assertions on names, captions and announcements. List the manual screen-reader pass for QA as not done by this task.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
