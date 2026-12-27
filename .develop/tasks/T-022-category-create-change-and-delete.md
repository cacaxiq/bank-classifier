---
id: T-022
title: Category create, change and delete
spec: SP-008
story: S-004
owner: dev-backend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-26
---

# T-022 Category create, change and delete

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

- `CreateCategory`, `ChangeCategory` and `DeleteCategory` with their routes, as SP-008 Behavior 0 to 3a: unique normalized names, fixed commitment only on spending, the protected system category ("Por categorizar" only), change of kind with the mark cleared on leaving `spending`, deletion with a receiving category in one unit of work, with no re-evaluation of the moved transactions, deleted rules returned; movements received by "Por categorizar" become `default`, also those set by hand. `GET /rules` exists since T-058.
- The events of the three operations in `platform/logging.rs`: identifiers and counts, never a name.

## Contracts and boundaries

- The contract is there since T-081 and does not change. Fills: `POST /api/categories`, `PATCH /api/categories/{id}`, `DELETE /api/categories/{id}?move_to=`; schemas `CategoryInput`, `CategoryChange`, `CategoryDeletion`.
- Works in `categorization` (new modules, `http.rs`, `store.rs`) and in its own lines of `platform/logging.rs`, which T-064 and T-035 also write. Nothing in `reporting`.
- Names are cleaned of invisible characters as those of accounts (SP-015 Behavior 4). No migration.
- The same dev-backend goes on to T-078.

## Acceptance criteria covered

S-004/AC-1 to AC-6, AC-11 (API side); SP-008/TC-3.

## Required tests

- Unit: category invariants.
- Business: one per criterion; AC-4 on the summary before and after; AC-5 with manual and rule-assigned transactions and two rules, one of the moved transactions matching a remaining rule, with "Por categorizar" and with another category as the receiver; AC-11 on the summary before and after, for a starting and an own category; TC-3, with a real renaming.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — done.** The three operations as SP-008 Behavior 0 to 3a; the contract did not change.

- New `core/categorization/manage.rs` (`CreateCategory`, `ChangeCategory`, `DeleteCategory`); the invariants of name, kind and mark in `category.rs`; ports in `use_cases.rs` and `assignment.rs`; `categorization/store.rs`, `http.rs`; in `logging.rs` the events `category_created`, `category_changed`, `category_deleted`, with identifiers and counts.
- A deletion is one unit of work: movements first, then the rules, then the category. Nothing is evaluated.
- `fixed_commitment: false` on a category that is not spending is accepted and changes nothing: it is what it already is.
- Deleting "Pagamento do cartão de crédito" also ends the note about card payments, because its rules go with it. The spec speaks only of a new name and a new kind.

**Tests**, each seen to fail first against the routes of T-081, except AC-1, which only reads what already existed:
- `sp008_categories.rs` (AC-1 to AC-6, AC-11, another owner, a failure in the middle, the log); TC-3 with a real renaming in `sp019_card_payments.rs`; unit tests in `category.rs`.
- `sp008_model.rs`: 160 random actions in 4 seeds (import, create, rename, kind, mark, delete, correct, and rules created, changed, deleted). After each one, every category, rule and movement, the lists by category and by total, the summary of everything, of each account and of each month, and the evolution, alone and by category, equal a model added up apart, and no cent is lost. Shown to fail with two faults put in on purpose: movements by hand kept `manual` in "Por categorizar", and the mark kept on another kind.

**Run on a copy of the shared tree at 13:55 UTC, with the others' work in it:** `cargo llvm-cov --workspace --fail-under-lines 80`, with `BANK_CLASSIFIER_SAMPLES_DIR`: 559 passed (115 core, 94 app, 350 business, the `real_samples` test among them), 0 failed, 1 ignored (it writes the contract), 98.89 % of lines. `sh scripts/secret-scan` passed. Clippy and format: nothing in the files of this task; what stopped them then was in files still being written by others (`sp020_behind.rs`; `datacontrol/http.rs`, `platform/store.rs`, `core/importing/mod.rs`).

**Exercised** in the release program on a temporary folder: create, taken name, new kind, protected category, deletion of a starting category, which is still gone after a restart; no name in the log.

**One slip:** at about 13:36 to 13:42 UTC the faults above were put in the shared tree and not in the copy, because a command to copy had failed. The files were restored and checked. A failure seen by others in `sp008_*` in those minutes came from it.

**Not verified:** Windows and macOS (GitHub runs them). · **Skipped or deviated:** `web/` not touched, by the brief: `schema.gen.ts` and the three functions of `api/client.ts` are for the front end. · **Only the user can do:** none.

**2026-12-27, QA of cycle 09, finding 4:** the rules of a deleted category go with its movements, unless `rules=delete`. Told, with its tests, in the notes of T-081.
