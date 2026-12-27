---
id: T-069
title: Guide for the owner
spec: SP-017
story:
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-068]
date: 2026-12-27
---

# T-069 Guide for the owner

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

- `docs/guia-de-utilizacao.md`, as SP-017 Behavior 13 and 14.
- `README.md`: what works today, the link to the guide, and that Excel and the reports are still to come.

## Contracts and boundaries

- pt-PT, short sentences, one action per step, no command to type. No real name, account or amount.
- The names of the buttons: confirm what can be confirmed (for example in the texts of the system on the Mac runner); mark the others in the notes, not in the guide.
- Says never to turn off the protection of the system.

## Acceptance criteria covered

SP-017/TC-12.

## Required tests

- `scripts/secret-scan`. Each path and file name of the guide compared with those of the program and of the workflow.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
