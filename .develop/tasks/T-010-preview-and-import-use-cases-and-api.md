---
id: T-010
title: Preview and import use cases and API
spec: SP-003
story: S-001
owner: dev-backend
status: done
depends_on: [T-009, T-037]
date: 2026-12-26
---

# T-010 Preview and import use cases and API

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `PreviewStatementFile` and `ImportStatementFile` behind the routes that T-041 left receiving the file, as SP-003 Behavior 4a, 5, 7 and 7a. Reading and parsing run on a blocking thread, outside the unit of work.
- Import in one unit of work: import record, transactions, and — through `TransactionsImported`, handled in the same unit of work — a `default` assignment to "Por categorizar" for each. All or nothing.
- Rejected rows returned, never stored. `no_readable_rows` when nothing can be read.
- Log events of Behavior 8, with codes only.

## Contracts and boundaries

- Completes the routes of T-041; the contract does not change. Creates the event `TransactionsImported` and its handler `AssignCategories` in Categorization, here only with source `default`.
- Ports: `ImportRepository`, `EventPublisher`, `AssignmentRepository`. (`TransactionLookup` comes with SP-004, its first user.)

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-11 to AC-14 (API side); SP-003/TC-1, TC-2, TC-4, TC-7.

## Required tests

- Business, one per criterion, with synthetic files built by the test; AC-11 lists the data folder and the system temporary folder before and after and searches captured standard output and standard error for marker texts.
- TC-1 with a provoked failure inside the unit of work.
- AC-14: the invented account number and balances appear in no answer, not in the store file and not in the output.
- The optional test `real_samples` (SP-003 "Tests"), which prints no content and is skipped without `BANK_CLASSIFIER_SAMPLES_DIR`; say in the delivery notes whether it ran, with counts only.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `core/importing/statement_file.rs` (`PreviewStatementFile`, and `ReadStatementFile`: the half of the import that needs no store) and `import.rs` (`ImportStatementFile`: the half that stores, in one unit of work). `core/events.rs` has `TransactionsImported` and `EventPublisher`; `core/categorization/assignment.rs` has `AssignCategories`; they are joined in `app/platform/application.rs` (`Subscribers`).
- `app/importing/imports_http.rs`: the two routes complete, with the log lines `import_previewed`, `import_stored`, `import_refused`. A reader that panics is answered with `file_not_readable`.
- **The contract did not change after T-041.**

### Tests

- `cargo test --manifest-path backend/Cargo.toml --workspace`: **97 unit** (58 in `app`, 39 in `core`) and **91 business** tests pass; 1 ignored on purpose (it rewrites the contract file). `cargo llvm-cov`: 98.71% of lines. fmt and clippy with `-D warnings` clean. `scripts/dependency-audit` passed.
- New business files: `sp003_import.rs` (AC-2, 3, 7, 8, 9, 12, 13; TC-1, 3, 4, 7), `sp003_private.rs` (AC-11, AC-14, TC-2, on the real process with a temporary folder of its own), `sp003_real_samples.rs`.
- Shown to fail first, on a copy with one fault at a time: file name logged, temporary copy written, failure of the assignment ignored, row balance stored, a line above the table shown, open quote not handled, moved columns accepted, file size not measured. Each made the tests meant for it fail.
- `real_samples` **ran** (`BANK_CLASSIFIER_SAMPLES_DIR=/home/user/bank-samples cargo test --manifest-path backend/Cargo.toml --test business real_samples -- --nocapture`): five files with 45, 114, 120, 197 and 67 rows, 0 rejected, all imported, a mapping proposed for each; 44, 113, 119 and 196 pairs of balances hold in the four with a balance column. In the normal run of the suite it is skipped.
- Release executable on a temporary folder, through the API: an invented export with 6 rows, 5 imported and 1 rejected; the five real files with the same counts as above; 49 001 invented rows in 0.8 s (preview) and 1.5 s (import); PNG and a file over 10 MB refused with health still answering; temporary folder empty after it; exit code 0.

### Not verified
- Windows and macOS. The interface against the API (T-043).
- `sh scripts/secret-scan` **fails**, not on this work: `card-number` in `.develop/board/index.html`, changed by somebody else. It looks like long decimals of a script inside that page. Nothing in `backend/` or `contracts/` is refused.

### Skipped or deviated
- `real_samples` compares the rows imported with the lines of the product's own reader and parses the balances apart from the product's amount parser.
- `backend/target/release/bank-classifier`, where the pipeline publishes, now holds a build of the working folder, not of a commit. The next pipeline run replaces it.
- The published instance was not running when checked at 02:27 UTC. Its session files are from 02:06 and the machine started at about 02:10. Nothing here stopped it or used its folder.

### Only the user can do
- None.
