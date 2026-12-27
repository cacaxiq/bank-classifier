---
id: T-023
title: Categories screen
spec: SP-008
story: S-004
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-26
---

# T-023 Categories screen

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

Screen "Categorias" as SP-008 Behavior 4: tables per kind, the fixed-commitment checkbox on spending rows only, create, rename, change of kind with its confirmation (number of transactions that count differently, and the lost mark when there is one), delete with the counts, the receiving category and the list of rules to be deleted, the protected row with its explanation. The kind of "Por categorizar" reads as the spec gives it (open point 4 resolved).

## Contracts and boundaries

- Consumes: the category operations and `listRules` by category; refreshes every category select in the product.
- Adds the navigation entry "Categorias" (`navigation.ts` and `App.tsx`: its own lines).
- The three functions of `api/client.ts` are there since T-081.
- Works in the new `screens/categories`, `messages.categories`, its own lines of `components.css` and of the gallery. `CategorySelect` and the rest of "Movimentos" are not changed.
- Starts on the contract (T-081); the end-to-end tests need T-022. The same dev-frontend goes on to T-079.

## Acceptance criteria covered

S-004/AC-1, AC-2, AC-3, AC-4, AC-5, AC-6, AC-11 (as seen).

## Required tests

- UI: a new and a renamed category in "Movimentos" and in "Regras"; create, rename, mark, change of kind (confirm and cancel), delete with move (counts; confirm and cancel), protected category — three engines.
- Accessibility: axe on the screen and both dialogs; keyboard only; errors linked to fields.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
