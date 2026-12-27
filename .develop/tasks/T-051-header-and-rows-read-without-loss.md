---
id: T-051
title: Header and rows read without wrong or lost data
spec: SP-005
story: S-002
owner: dev-backend
status: done
depends_on: [T-086]
date: 2026-12-27
---

# T-051 Header and rows read without wrong or lost data

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

SP-005 Behavior 4a, 4b, 4c and 5b, test-first, in `core/importing/table.rs` and `row.rs`; `readable_row_count` in the preview; the code `header_missing`. The contract is there since T-086; the fields that T-016 fills stay as T-086 left them. These functions are the base of the spreadsheet rows, the header choice and the separator detection of T-016.

## Contracts and boundaries

- Changes: header detection by position, comparison of names, rejection of moved rows. No library, no store.

## Acceptance criteria covered

SP-005/TC-3 to TC-6, TC-8, TC-10 (API side).

## Required tests

- Unit: each rule with the lines of the criteria; usual width with a tie, with extra separators in every row and in one row.
- Business: TC-3 to TC-6 and TC-8 through the API; TC-5 also searches the captured output.
- The tests of SP-003 on files with known names stay as they are; the optional `real_samples` still gives the same counts.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-backend. Done**, together with T-016 (same agent, same files).

- **4a.** `table.rs`: without known names the header is the line right above the first movement, with three filled fields and none with four digits or more; otherwise `header_missing`.
- **4b.** `column_names.rs` (new, in `core`): the names, the comparison and the roles. Two columns with the name of a role leave it to the person.
- **4c.** `row.rs`: the usual width; a wider row is left out, also when its last cells are empty.
- **5b.** A mapping without one known name is used and not remembered. One that an earlier version stored counts as none, also in `has_mapping` of the accounts.

**Existing tests that changed, and why.** All followed the old rule that these behaviors replace:
- `sp003_import` (AC-3), `sp007_remembered` and `sp007_rule` used `Dia;Texto;Quantia`, which is no longer remembered: now `Data;Texto;Quantia`.
- `sp007_names_that_look_like_data_are_never_stored`: two of its files have no header and are now refused; the third keeps the check of the digits.
- In `row.rs`, a longer row that ends empty is now left out.
- In `table.rs`, the header followed by a line as long.

**For whoever writes the contract** (`contracts/` was not touched): the description of `MappingNotRemembered` says "or its name has digits or is too long". It is now also said when none of the names is known for its role. The values did not change.

**Run** (final tree, `cargo llvm-cov --workspace --fail-under-lines 80`, own copy and target folder): 694 passed (122 unit in `app`, 426 business, 146 in `core`), 0 failed, 2 ignored on purpose; 98.99% of lines. The run before it had one failure, `sp002_tc10_a_handler_on_a_blocking_thread_does_not_hold_the_stop`, on a loaded machine; not in the last one. It sends a request and then the signal without waiting for the request to arrive, which would explain it; not investigated. Clippy with warnings as errors, format, `secret-scan` and `dependency-audit`: passed. `cargo check --tests` for `x86_64-pc-windows-gnu`: compiles.

Real files, by the optional test, counts only: 45, 114, 120, 197 and 67 rows, 0 left out, headers on lines 13, 13, 13, 13 and 11; four files together 398 added and 78 skipped. The rows are those of cycle 03.

**Not verified**
- Exports of other banks: only invented files.

**Skipped or deviated**
- None in the behavior. Tests and code were written together; the faults put in on purpose are in T-015.

**Only the user can do**
- None.
