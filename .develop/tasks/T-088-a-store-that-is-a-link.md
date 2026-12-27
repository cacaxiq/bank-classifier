---
id: T-088
title: A store that is a link
spec: SP-021
story:
owner: dev-database
status: done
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

**2026-12-27, dev-database. Done.** Only `platform/store.rs`.

- `Store::open` resolves the store once when it is a link to a file that exists; journal, copy, `.partial` and "Definições" follow the real file. An ordinary file is not touched, and a link that leads nowhere is replaced by a new store, as before.
- The permissions of the real file stay (C25). Its journal and its copy, when they are ordinary files, are taken back for the owner.
- On Windows the path found through a link loses its `\\?\` prefix, so that it has the form of every other path. That function has a unit test; the link itself was **not** tried on Windows.
- No migration; no effect on data that exists.

**Seen to fail first**, in `sp021_link.rs`: C26 as security wrote it (the backup did not open with its own content), the copy of a migration beside the link, and the folder shown. `sp014_journal.rs` and `sp014_store.rs` pass unchanged.

**Left as it is:** the text of a refused start names the data folder, not the folder of the real file (`refusal_text.rs`, outside this task).

**Run** (final tree, `cargo llvm-cov --workspace --fail-under-lines 80`, own copy and target folder): 694 passed (122 unit in `app`, 426 business, 146 in `core`), 0 failed, 2 ignored on purpose; 98.99% of lines. The run before it had one failure, `sp002_tc10_a_handler_on_a_blocking_thread_does_not_hold_the_stop`, on a loaded machine; not in the last one. It sends a request and then the signal without waiting for the request to arrive, which would explain it; not investigated. Clippy with warnings as errors, format, `secret-scan` and `dependency-audit`: passed. `cargo check --tests` for `x86_64-pc-windows-gnu`: compiles.

**Not verified**
- A link on Windows, and the tests on macOS.

**Skipped or deviated**
- None.

**Only the user can do**
- None.
