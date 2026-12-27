---
id: T-045
title: Explained refusals and clean names
spec: SP-015
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-044]
date: 2026-12-27
---

# T-045 Explained refusals and clean names

Spec: [[SP-015-safe-updates-explained-refusals-and-home-screen]]

## What to do

- The terminal texts of SP-015 Behavior 3, in one module of `platform`, printed after the log line only when the output is a terminal.
- `clean_name` in the shared kernel of `core`, used by `AccountName` (Behavior 4).
- At most 9 digits before the decimals of an amount, in `core/importing/row.rs` (Behavior 7).
- `.develop/infra.md`, "Rolling back": an earlier version refuses a store updated by a later one; the way back is to stop the product and put `bank-classifier.sqlite.before-migration` in the place of the store, which loses what was entered since the update.

## Contracts and boundaries

- Consumes: the causes of T-044. No change to the API, no new dependency: `core` keeps its three.

## Acceptance criteria covered

SP-015/TC-7, TC-8, TC-11, TC-12.

## Required tests

- Unit: every cause that can stop a start has a text; `port_unavailable` with and without the setting; `clean_name` for each group of characters, accents kept.
- Business: TC-7 in a pseudo-terminal and captured, with a damaged store, a folder that cannot be written and a taken port; TC-8 through the API; TC-11 on the real process; TC-12, seen to fail with the limit of today. Write the nine digits with their separators: without them the secret scan takes the number for a phone number.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
