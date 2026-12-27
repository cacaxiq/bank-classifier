---
id: T-074
title: Which import has the rows of a file
spec: SP-019
story: 
owner: dev-backend
status: done
depends_on: [T-073]
date: 2026-12-27
---

# T-074 Which import has the rows of a file

Spec: [[SP-019-corrections-after-the-card]]

## What to do

SP-019 Behavior 1 and 2, test-first: when a file is told to be in another account, when that asks for a confirmation, and which import of that account holds most of its rows.

## Contracts and boundaries

- Works in `core/importing/elsewhere.rs`, `import.rs`, the port and `importing/store.rs`, `imports_http.rs`. Nothing in `reporting`.
- The check stays inside the unit of work of the import. The import stops only with `confirmation_required`.
- Only accounts and imports of the current owner. The log keeps identifiers and codes.
- The same dev-backend goes on to T-022.

## Acceptance criteria covered

SP-019/TC-1, TC-2, TC-3 (API side).

## Required tests

- Unit: the table of Behavior 1 at its limits; most rows in one of three imports, and a tie.
- Business: TC-1 with the deletion in between; TC-2; TC-3; the contrary sign as today; the time with 12 accounts of 5 000 movements, reported.

## Delivery notes

Done (2026-12-27), as SP-019 Behavior 1 and 2. A file is told to be in another account with three rows or more, or with more than half of it; it waits for `other_account_confirmed` only when both hold. The check stays in the unit of work of the import. `import_id` is the import with most of those rows, the newest on a tie, and `import_row_count` is how many of them it brought.

- The contrary sign works as before: the rows looked for in each import are the ones counted for the account, so the two numbers agree.
- Equal movements are counted as everywhere (ADR 0012): two equal rows need two equal movements.

### Files
- `backend/core/src/importing/{elsewhere,import,duplicates}.rs`, `backend/app/src/importing/store.rs` (written with T-073).
- Tests: `sp019_other_account.rs` (new), unit tests in `elsewhere.rs`; `sp011_other_account.rs`: a file with exactly half of its rows elsewhere is now told without a confirmation, as the spec changed it.

### Tests
- Seen to fail first: TC-2, TC-3, the import with most rows, and the changed test of SP-011. TC-1 passed already with the answers of T-073, which name the only import.
- Unit: the table at its limits; most rows in one of three imports, a tie, repeated rows.
- Time, release build: the preview of a file of 5 000 rows beside 12 accounts of 5 000 movements each, the whole file in every one: 0.29 s (`cargo test --release --test business sp019_times -- --nocapture`).
- The full suite is reported in T-033.

### Not verified
- None.

### Skipped or deviated
- T-022 is not started: SP-008 went to cycle 09.

### Only the user can do
- None.

### Changed after review, QA and security (cycle 08)

- **QA 6, the columns of the wrong file stayed.** Cause: instants are stored in whole seconds, and an import of the same second as the one that brought the mapping was taken for one that had used it. An import that brings another mapping is now always later than the last one of its account, by one second when they fall together; other imports are never earlier than the last. Only within one minute: a clock set further back works as before. No migration. What stays as SP-007 says: the mapping before the wrong one is not kept, so after the deletion a card file with few rows asks for the sign again.
- **Security C22.** A date before 1990-01-01 or more than one year after today is left out as `date_unreadable`, in the preview and in the import. `PreviewStatementFile` and `ReadStatementFile` receive the clock. Movements imported before this change stay.
- **Review 1**: `import_count`, in `elsewhere.rs`.
- Files: `backend/core/src/importing/{import,mapping,elsewhere,account,use_cases,row,statement_file}.rs`, `backend/app/src/importing/{http,store,imports_http}.rs`; tests in `sp007_rule.rs`, `sp003_import.rs`, `sp019_other_account.rs`, `sp019_card_payments.rs`, `sp011_other_account.rs`.
- Each new test was seen to fail first, except the unit tests of the instant and of the limits of the date, written with the code. `cargo llvm-cov` with the real files: 94 + 294 + 103 = 491 passed, 0 failed, 1 ignored on purpose, 99.00% of lines. Clippy, format and secret scan pass.
