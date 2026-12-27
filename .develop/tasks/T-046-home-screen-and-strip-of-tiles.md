---
id: T-046
title: Home screen and strip of tiles
spec: SP-015
story:
owner: dev-ux
status: done
depends_on: []
date: 2026-12-27
---

# T-046 Home screen and strip of tiles

Spec: [[SP-015-safe-updates-explained-refusals-and-home-screen]]

## What to do

- The home screen while there are no movements (SP-015 Behavior 5), with the components that exist; wording in [[flows]].
- The strip of tiles of `Welcome` between 640 and 831 px (Behavior 6), in `Azulejo`, `Page` and the styles.
- Update [[design-system]] and the gallery.

## Contracts and boundaries

- Consumes: `GET /api/accounts` (`transaction_count`). No new endpoint, no new dependency.

## Acceptance criteria covered

SP-015/TC-9, TC-10.

## Required tests

- Unit: the two states of the home screen, with one main action in each.
- UI: TC-9 with an import; TC-10 at 639, 640, 768, 831 and 832 px, light and dark.
- Accessibility: axe on both states; the tiles stay hidden from a screen reader.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `HomeScreen`: without movements, the block "Ainda não há movimentos." under the table, with the only "Importar ficheiro" of the screen; the heading has none. `EmptyState` gained an optional title.
- `Welcome` from 640 to 831 px: a second `Azulejo` of 14 by 2 tiles (41 to 55 px), as tall as its tiles need, ended by a 4 px cobalt line; the wall of 6 by 7 is as before below 640 and from 832 px.
- [[design-system]] and the gallery (`first-run`, `accounts`).

### Tests

- Unit `HomeScreen.test.tsx`: TC-9, both states. Gallery: TC-10 measured at 639, 640, 768, 831 and 832 px in both themes, with axe between 640 and 831 px. Real program: `first-account.spec.ts`, TC-9 with an import. The unit test and TC-10 were seen to fail before the change; the one on the real program was written after it.
- Results of the whole suite in T-054.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" are met only in Chromium.
- A real screen reader, a real phone, and the native list of macOS.

### Skipped or deviated
- The strip and the wall are both in the page and the styles show one: the styles cannot change how many tiles a drawing has.

### Only the user can do
- None.
