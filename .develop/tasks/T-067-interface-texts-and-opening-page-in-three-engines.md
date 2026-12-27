---
id: T-067
title: Interface texts, and the opening page in three engines
spec: SP-017
story:
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-065]
date: 2026-12-27
---

# T-067 Interface texts, and the opening page in three engines

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

SP-017 Behavior 11: the two screens that speak of a terminal. The end-to-end test that opens `session.html` as a file (TC-1).

## Contracts and boundaries

- Works in `messages/pt-PT.ts` (`openFromStart`, `notResponding`), the tests of both screens, `e2e/start.spec.ts`, `e2e/stopped-program.spec.ts` and the harness. Not in `api/client.ts` nor `Shell`.
- The harness must work on Windows and macOS: no command of a shell, folders that are still in use when they are removed.

## Acceptance criteria covered

SP-017/TC-1 (the page).

## Required tests

- UI: TC-1; both screens. The engines missing here are proved by T-068.
- Accessibility: axe on both screens and on `session.html`.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
