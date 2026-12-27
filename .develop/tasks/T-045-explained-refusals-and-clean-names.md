---
id: T-045
title: Explained refusals and clean names
spec: SP-015
story:
owner: dev-backend
status: done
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

### Done

- `platform/refusal_text.rs` (new): the texts of Behavior 3, by a match without `_`; the text of a second start moved there unchanged. `startup.rs` prints it after the log line, only in a terminal.
- `core/shared/text.rs`: `clean_name`, used by `AccountName` before its other rules.
- `core/importing/row.rs`: at most 9 digits before the decimals. Zeros on the left count, as before: a bank that pads amounts beyond 9 digits would have its rows left out.
- No contract change, no dependency.

### Tests

- `sp015_refusals.rs`: TC-7 in a pseudo-terminal and captured: damaged store, failed migration, failed copy, newer store, unusable folder, taken port, invalid settings, second instance. `sp015_limits.rs`: TC-8, TC-12. `sp015_store.rs`: TC-11, killed while the store is being written. Unit: every cause that can stop a start, the port with and without the setting, each group of characters.
- Seen to fail: TC-12 with 12 digits (3 rows added instead of 1; with two files of twelve-digit amounts the list answers 500 `store_failed`); TC-7 with the text always printed; TC-8 without the cleaning.
- The pseudo-terminal is made by the `script` command (util-linux), so those tests run on Linux only and fail, not skip, without it.
- `cargo test --workspace` in the shared tree, T-018 included: 70 + 155 + 69 passed, 1 ignored (the writer of the contract file). Clippy with `-D warnings`, format and `scripts/secret-scan` clean.
- Release program run in a terminal: damaged store, newer store, folder without write permission (I run as root, so the program ran as uid 65534 on a folder of root), second instance. Texts as in the table; exit code 2; store unchanged.

### Skipped or deviated

- **`.develop/infra.md` was not changed:** the brief of this cycle allows only `backend/` and the task files. Text for "Rolling back", to be added by whoever owns the file:

  > An earlier version refuses a store that a later one has updated (`store_newer_than_program`) and does not touch it. To go back: stop the product, then put `bank-classifier.sqlite.before-migration` in the place of `bank-classifier.sqlite`, both in the data folder. Everything entered since the update is lost, so keep a copy of the newer file first.

### Open items

- `web/`: the sum of TC-12 is about 1.11 times 2^53 cents. The API answers it exactly, but a JavaScript number cannot hold it exactly, so the screen may be a few cents off. Only crafted files get there.
- A new cause of the log now needs a line in `refusal_text.rs`, or it does not compile.

### Not verified
- macOS and Windows. `starting_data_invalid`, `server_failed` and `port_unavailable` without the setting have a unit test only: they cannot be provoked in the real process.

### Only the user can do
- None.

### Changed after security review (cycle 05, C12)

- `is_invisible` in `core/shared/text.rs` has U+1BCA0 to U+1BCA3 and U+1D173 to U+1D17A too. `sp015_tc8_what_shows_nothing_is_removed_from_a_name` covers both ends of each range, and was seen to fail without the second. SP-015 Behavior 4 needs the same two ranges in its list.
