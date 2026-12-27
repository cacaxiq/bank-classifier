---
id: T-088
title: A store that is a link
spec: SP-021
story:
owner: dev-database
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-088 A store that is a link

Spec: [[SP-021-last-corrections]]

## What to do

SP-021 Behavior 4: in `Store::open`, a store file that is a link to a file that exists is resolved once, before the journal, the copy and the permissions are looked for. Seen to fail first with C26 as security wrote it: killed while deleting an account, a backup in the place of the real file.

## Contracts and boundaries

- Only `platform/store.rs` (and `files.rs` if it needs a function). An ordinary file keeps its path untouched. What a link leads to keeps its permissions (C25).
- A folder that is a link does not change.

## Acceptance criteria covered

SP-021/TC-6.

## Required tests

- Real process: C26; a normal close and open; a migration pending (the copy is beside the real file); delete everything; a link that leads nowhere; a relative link; a link to a link. On Windows, where a link needs a permission, the test says with `cfg` why it is not there.
- The tests of `sp014_journal.rs` and `sp014_store.rs` pass unchanged.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
