---
id: T-078
title: What a rule lets go and leaves behind
spec: SP-008
story: S-004
owner: dev-backend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-022]
date: 2026-12-27
---

# T-078 What a rule lets go and leaves behind

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

SP-008 Behavior 5, test-first: `released_count` in the preview of a change; `left_by_hand` in the answer of a change and of a deletion.

## Contracts and boundaries

- Works in `core/categorization/change.rs` and `correction.rs`, `categorization/rules_http.rs`. The contract is there since T-081.
- What was set by hand does not change. No migration.

## Acceptance criteria covered

SP-008/TC-1, TC-2 (API side).

## Required tests

- Unit and business: TC-1 as a property over generated rules and movements (the number equals what the change lets go); TC-2 with a category changed, a text narrowed, a text widened, a direction changed, a deletion.
- The time of a change and of a deletion with 20 000 movements, reported.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — done.** SP-008 Behavior 5; the contract did not change.

- `released_count` in `PreviewRule` (`correction.rs`), `left_by_hand` in `ChangeRule` and `DeleteRule` (`change.rs`), the calculation in `LeftByHand` (`reevaluation.rs`), and `rules_http.rs`.
- "No longer takes them" looks at the text and the direction of the rule, not at older rules. What an older rule holds back is not told as left by hand.

**Tests**, seen to fail first against the fixed answers of T-081: `sp008_rules.rs` (TC-1 with narrower, wider and other texts and directions; TC-2 with the category, a narrower text, a wider text, the direction and a deletion; five examples at most); TC-1 and TC-2 as a property in `sp008_model.rs`, over generated rules and movements; unit tests in `reevaluation.rs` and `change.rs`.

**Times**, release build, 20 000 movements, 5 000 decided by the rule and 5 000 by hand, on a machine busy with other builds (`sp008_performance.rs`): preview of a change 151 ms, change 419 ms, deletion of the rule 190 ms; new kind of a category 12 ms, deletion of a category with 10 000 movements 60 ms.

**Run on a copy of the shared tree at 13:55 UTC, with the others' work in it:** `cargo llvm-cov --workspace --fail-under-lines 80`, with `BANK_CLASSIFIER_SAMPLES_DIR`: 559 passed (115 core, 94 app, 350 business, the `real_samples` test among them), 0 failed, 1 ignored (it writes the contract), 98.89 % of lines. `sh scripts/secret-scan` passed. Clippy and format: nothing in the files of this task; what stopped them then was in files still being written by others (`sp020_behind.rs`; `datacontrol/http.rs`, `platform/store.rs`, `core/importing/mod.rs`).

**Not verified:** Windows and macOS (GitHub runs them). · **Skipped or deviated:** none. · **Only the user can do:** none.
