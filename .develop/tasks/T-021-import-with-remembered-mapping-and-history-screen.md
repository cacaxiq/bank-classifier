---
id: T-021
title: Import with remembered mapping; history screen
spec: SP-007
story: S-002
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-020]
date: 2026-12-26
---

# T-021 Import with remembered mapping; history screen

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

As SP-007 Behavior 6: the shortened import flow when a remembered mapping applies ("Mapear de novo" available), the layout-changed path with the new proposal already chosen, the result line with added, skipped and rejected, and the new screen "Histórico de importações".

## Contracts and boundaries

- Consumes: the preview's `remembered_mapping` and `layout_changed`; `GET /api/imports`.
- Adds the navigation entry "Histórico".

## Acceptance criteria covered

S-002/AC-4, AC-5, AC-6, AC-10, AC-11 (as seen: the result line).

## Required tests

- UI: second import with no mapping asked; the result line with one row added and one skipped of two equal rows; layout changed; history — three engines.
- Accessibility: axe on the changed steps and the history screen.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
