---
id: T-046
title: Home screen and strip of tiles
spec: SP-015
story:
owner: dev-ux
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
