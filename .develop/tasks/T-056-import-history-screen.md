---
id: T-056
title: Import history screen
spec: SP-007
story: S-002
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-055]
date: 2026-12-27
---

# T-056 Import history screen

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

The screen "Histórico de importações" at `/historico` (SP-007 Behavior 6, last point), with its empty state, its pages and the states of [[flows]].

## Contracts and boundaries

- Consumes: `GET /api/imports`. Turns on the navigation entry "Histórico". Does not touch the import screen (T-021).
- In `messages/pt-PT.ts`: a new block `history`.

## Acceptance criteria covered

S-002/AC-10 (as seen).

## Required tests

- Unit: table, pages, empty state, failure; local date and time.
- UI: after two imports on the real program, both are there with their numbers — three engines.
- Accessibility: axe; pages by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
