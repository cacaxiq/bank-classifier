---
id: T-036
title: Delete confirmations and settings screen
spec: SP-014
story: S-008
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-035, T-083]
date: 2026-12-26
---

# T-036 Delete confirmations and settings screen

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

As SP-014 Behavior 5: "Eliminar conta" with its confirmation in "Contas"; the screen "Definições" with the storage location, the advice and warning, and "Eliminar todos os dados" guarded by typing `ELIMINAR`; the first-run screen afterwards. Everything is fetched again after a deletion.

## Contracts and boundaries

- Consumes: the operations of T-035; starts when its contract is ready.
- Works in `screens/accounts`, a new `screens/settings`, and its own lines of `messages.accounts`, a new `messages.settings`, `navigation.ts` and `App.tsx`.
- Adds the navigation entry "Definições".

## Acceptance criteria covered

S-008/AC-4, AC-5, AC-7, AC-8 (as seen).

## Required tests

- UI: dialog content and cancel; disabled button until the word is typed; first-run afterwards — three engines.
- Accessibility: axe on "Definições" and each dialog; focus returned; button state announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
