---
id: T-075
title: One warning at a time on the import screen
spec: SP-019
story: 
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-073]
date: 2026-12-27
---

# T-075 One warning at a time on the import screen

Spec: [[SP-019-corrections-after-the-card]]

## What to do

- SP-019 Behavior 3, 4 and 5 on "Importar", in the step with columns and in the one with a remembered mapping.
- The note about card payments as one component of its own, with the two texts of Behavior 6 (`components/MissingPurchases.tsx`), used by `InternalTransfers`. **Do this first and say so:** T-032 and T-034 use it.

## Contracts and boundaries

- Works in `screens/import`, `screens/transactions/InternalTransfers.tsx`, the new component, `messages.import` and the texts `older` of `messages.transactions`, its own lines of `components.css` and of the gallery ([[design-system]]: the lines of the components it changes).
- Not in `SummaryPanel`, `TransactionsScreen` nor `address.ts`, which are of T-077.
- The same dev-frontend goes on to T-023.

## Acceptance criteria covered

SP-019/TC-1, TC-4, TC-5, TC-6 (as seen).

## Required tests

- Unit: each text, singular and plural; a warning that arrives with the first reading, with another column and with the answer `409`.
- UI: TC-1 whole, TC-4, TC-5 — three engines. Accessibility: axe with the warning alone and with the rest; focus and announcements.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
