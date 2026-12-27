---
id: T-084
title: The guide after cycle 09
spec: SP-014
story: S-008
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-036, T-064, T-083]
date: 2026-12-27
---

# T-084 The guide after cycle 09

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

SP-014 Behavior 8, in `docs/guia-de-utilizacao.md` and `README.md`.

## Contracts and boundaries

- Only those two files. It starts when T-068 and T-069 (SP-017) are closed, because they are about the same guide.
- pt-PT, one action per step, no command to type, no real name, account or amount. No longer than today: what the program now says or does leaves the guide.

## Acceptance criteria covered

SP-014/TC-5.

## Required tests

- `sh scripts/secret-scan`; every name of a screen, button or file compared with the messages of the program.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
