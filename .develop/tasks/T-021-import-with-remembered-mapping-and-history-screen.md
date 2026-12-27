---
id: T-021
title: Import with remembered mapping
spec: SP-007
story: S-002
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-020]
date: 2026-12-26
---

# T-021 Import with remembered mapping

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

As SP-007 Behavior 6: the shortened import flow when a remembered mapping applies ("Mapear de novo" available), the layout-changed path with the new proposal already chosen, the money-in confirmation in the shortened flow; the warning for another date column (Behavior 5a); the failure told on another screen (5b), beside the signal that an import ended, in `api/client.ts` and `Shell`. The history screen is T-056, of SP-016.

## Contracts and boundaries

- Consumes: the preview's `remembered_mapping` and `layout_changed`.
- Works in `ImportScreen`, `screens/import`, `api/client.ts`, `Shell` and `import` of the catalogue. Before T-057, which works in the same step.

## Acceptance criteria covered

S-002/AC-4, AC-5 (as seen); SP-007/TC-3, TC-4.

## Required tests

- UI: second import with no mapping asked; layout changed; TC-3; TC-4, holding the answer until she is in another screen — three engines.
- Accessibility: axe on the changed steps; the warning and the failure are announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
