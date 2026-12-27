---
id: T-028
title: Positive amounts as spending; proof of counting once
spec: SP-011
story: S-005
owner: dev-backend
status: done
depends_on: [T-020]
date: 2026-12-26
---

# T-028 Positive amounts as spending; proof of counting once

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

- `positive_is_spending` in preview and import: sign inverted when reading, stored with the mapping (SP-011 Behavior 2).
- The sign proposal for card accounts from the whole file, and the extra sample row of a missing sign (Behavior 2a). The check of SP-004 Behavior 9 is made on the amounts after the choice of sign.
- Business tests proving Behavior 3 and 4 with the story's figures; fix the summary or list only if a test shows a gap against [[architecture]] §5.2.

## Contracts and boundaries

- Changes: handling of `ColumnMapping.positive_is_spending`. No new operation. After T-020: both work in the mapping and the use cases of `importing`.

## Acceptance criteria covered

S-005/AC-2, AC-3, AC-4, AC-5, AC-6, AC-8, AC-9 (API side); SP-011/TC-1, TC-2, TC-3.

## Required tests

- Unit: sign inversion; sign proposal.
- Business: one per criterion with synthetic files for a checking and a card account; AC-4 with 300,00 + 700,00 + 300,00 → 1 000,00; TC-1 to TC-3. The optional `real_samples` gains the card assertions.

## Delivery notes
**Done (2026-12-27).**

- `positive_is_spending: true` inverts every amount as it is read, in the preview and in the import, for any type of account; it is remembered with the mapping.
- For a card the sign is proposed from the whole file; for a checking account it is never true. The majority is counted on the rows that can be imported, like the confirmation, so a proposal that is accepted never asks for it.
- After the first 10 rows, the preview shows the first of a side that is missing among them (12 at most), for any account.
- The confirmation is judged after the choice of sign.
- Summary and list needed no change: no test showed a gap.

### Files
- `core/src/importing/`: `statement_file.rs`, `money_in.rs`, `use_cases.rs`; `core/src/shared/money.rs`; `app/src/importing/`: `store.rs`, `imports_http.rs`. No migration.

### Tests
- `sp011_card.rs` (6): AC-2, TC-2, TC-3, the added rows, a changed layout. `sp011_counting.rs` (8): AC-1, AC-3, AC-4 with the figures of the story, AC-5, AC-6, AC-8, AC-9, TC-1. Unit: inversion and proposal.
- 11 of the 14 failed before the code; AC-3, AC-6 and the choice against the proposal passed at once, because they describe what was already there. In a copy: no inversion, 12 tests fail; the proposal for a checking account too, 5; the sign not stored, 1.
- `real_samples` tells the files apart by `Saldo`, uses the type of account and the sign proposed, imports again with the remembered mapping, and pairs the payments.
- **Changed tests**: `sp003_upload` no longer has `true` among the refused values; `sp004_the_preview_judges_the_whole_file...` expects the 11th row.
- `cargo llvm-cov --manifest-path backend/Cargo.toml --workspace --fail-under-lines 80`, with the private samples, on the shared tree: 88 + 238 + 87 = 413 passed, 0 failed, 1 ignored (the writer of the contract file); 98.9% of lines. With only the changes of T-055, T-020 and T-028 on the last commit: 383 passed, 0 failed, 1 ignored. Clippy with `-D warnings`, format and `scripts/secret-scan` clean.

### Proof on the release program, five private files, counts only
Built from the last commit with these three tasks only, on a temporary folder, now removed.

| | Checking | Card |
|---|---|---|
| Movements | 398 (78 skipped as repeated) | 67 |
| Payments of the card | 13 | 5 |
| Paired on both sides | 5 | 5 |
| On one side only | 8, all before the first day of the card file | 0 |
| Categorized | 196 (49%) | 36 (54%) |

- Pass: the totals of all accounts, of each account and of each of the 12 months equal those recalculated from the list without the internal transfers; spending of all is spending of checking plus purchases of the card; no payment is behind income or spending; no other pair of opposite amounts within 15 days; every file a second time, without a mapping, adds nothing; the card file sent to the checking account is `layout_changed`.
- For the 8 payments alone, the purchases they paid are in no total until an older card export is imported.

### For the coordinator
- `sp015_tc11_an_import_cut_off...` fails at times when the machine is busy (load 5 to 12 here, with other suites running). **It is not from these tasks**: it failed in 6 of 7 full runs under coverage of the last commit without any of these changes, and passes alone. Probable cause, not proved: the test client gives up reading after 10 seconds, which cancels the request. `sp016_a_large_deletion_killed_by_chance...` failed twice in the same runs of the last commit.
- A card file imported with one sign and again with the other enters twice, because the amounts differ. The remembered choice makes it unlikely; the import can be deleted.

### Not verified
- A card file with negative purchases and a refund from a real bank: only invented ones. Windows and macOS.

### Skipped or deviated
- None.

### Only the user can do
- To see the purchases behind the 8 older payments: export the older months of the card from the bank and import them into the card account.

### Changed after review and QA (cycle 07)

- **File in another account (QA 1).** `core/importing/elsewhere.rs`: rows that another account has and this one does not, counted like duplicates, when they are more than half of the rows read. Also with the contrary sign, but then only with rows of both sides, so that payments of a card and transfers between own accounts are not taken for the same file. Checked in the preview and again inside the unit of work of the import. A checking file that was never imported into its own account is **not** noticed in the card: nothing in the store tells it.
- **Sign (QA 2, suggestion 3).** Proposed for a card only with 5 rows or more that are not zero and at least 3 in 4 on one side; otherwise `sign_undecided`, also when an earlier sign is remembered and the layout changed. It replaces "more than half" of SP-011 Behavior 2a. A remembered mapping that fits keeps its sign, whatever the file has.
- **Older payments (QA 3).** `core/reporting/card_payments.rs`. Pairs the same amount up to 15 days apart, one to one, whatever the period asked. A figure only with exactly one card account; a second one, even empty, is doubt.
- An upload has now up to 5 parts, because both confirmations can be needed.
- Tests: `sp011_other_account.rs` (5), `sp011_older_bills.rs` (4), 2 new in `sp011_card.rs`, unit tests of the sign and of the pairs. 7 of the 9 in the two new files failed before the code; the two that say when nothing is told passed at once and fail with the code changed in a copy, as do 9 of 9 changes tried there for all these points. Changed: files with few rows in `sp011_card.rs` and `sp011_counting.rs`; tests that import the same file into two accounts now confirm it; the number of parts in `sp003_upload.rs`.
- `cargo llvm-cov --manifest-path backend/Cargo.toml --workspace --fail-under-lines 80`, with the private samples, on the shared tree: 94 + 260 + 91 = 445 passed, 0 failed, 1 ignored; 98.9% of lines. Clippy, format and secret scan clean.
- **Release program, five private files, counts only.** In the right accounts: no warning and no confirmation, also when each is sent again. Each in the wrong account: all its rows found in the right one (45, 114, 120, 197, 67) and refused. 398 and 67 movements; 13 payments on checking and 5 on the card, 5 paired; `older_card_payments` tells 8, with the sum calculated apart, and by month they add up to 8. Totals right for all, each account and 12 months.
- Time, 49 000 invented rows that are all in another account: preview 0.71 s, import 1.43 s; summary with about 98 500 movements 0.15 s.

**For the architect**
- SP-011 Behavior 2a and TC-2 (the clear majority), Behavior 5 and architecture 3.2, 5.2 (the new fields and codes); 3.1 F10 says at most 4 parts.
- The category of the payments is found by its name in the starting data, because the store does not keep its key. When SP-008 lets her rename it, the figure would disappear without a word: SP-008 has to settle it.
- Reporting reads the table of accounts for the cards, because the read model does not show one without movements.

Not verified: Windows and macOS; a real card with few rows. Skipped or deviated: none. Only the user can do: none.
