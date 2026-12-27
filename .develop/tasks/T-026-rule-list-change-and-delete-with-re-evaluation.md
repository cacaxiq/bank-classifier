---
id: T-026
title: Rule change and delete with re-evaluation
spec: SP-010
story: S-004
owner: dev-backend
status: done
depends_on: [T-058]
date: 2026-12-26
---

# T-026 Rule change and delete with re-evaluation

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

- `ChangeRule` and `DeleteRule` with the re-evaluation of SP-010 Behavior 3 and 4: the oldest matching rule decides, a changed rule keeps its `sequence`, `held_back` in the answer of a change. A deleted rule is removed after its transactions were given to others.
- The optional `rule_id` of the preview (Behavior 2).
- "Por categorizar" gives the movement back to the rules (Behavior 8, [[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]]): source `default` on that choice, and the policy protects `manual` only together with a category.
- Invisible characters in rule texts, in the proposal and in `normalize` (Behavior 10).

## Contracts and boundaries

- Fills the routes of T-058. Works in `categorization` (`core` and `app`), `core/shared/text.rs` and, if a lookup is missing, `app/importing/store.rs`, once T-059 has finished with it. Does not touch `reporting` (T-060).
- `sp006_rules.rs` expects a correction to "Por categorizar" to be `manual`: that test changes, because the criterion is new. No other test of SP-006 should need to.

## Acceptance criteria covered

S-004/AC-8, AC-9, AC-10, S-003/AC-12 (API side); SP-010/TC-1, TC-2, TC-3 (API side), TC-6.

## Required tests

- Unit: re-evaluation after a change and after a deletion; sequence kept; preview with `rule_id`; the policy with `manual` and no category; texts with invisible characters.
- Business: one per criterion, AC-8 and AC-10 with and without a held-back result; the preview of a change equals what the change does; the case of QA in "Tests" of the spec; a movement left `manual` in "Por categorizar" by an earlier version is taken by a new rule. Change and deletion of a rule that decides 2 000 of 20 000 transactions, with 200 rules: time, release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `ChangeRule` and `DeleteRule` in `core/categorization/change.rs` (new); `rule_id` in `PreviewRule`. Routes in `rules_http.rs`.
- Behavior 8: `CorrectCategory` stores `default` for the uncategorized category, and `open_to_rules` protects `manual` only with a category.
- Behavior 10: `without_invisible` in `core/shared/text.rs`, used by `RuleText`, `rule_text_of` and `normalize`. A rule whose text has nothing left without them, which cycle 05 could store (U+3164 counts as a letter), matches nothing instead of everything.
- `importing/store.rs` was not needed.

### Tests

- Unit: `change.rs` (5) on rules and transactions in memory; the policy in `reevaluation.rs`; `matching.rs`, `rule_text.rs` and `text.rs` for invisible characters.
- Business, `sp010_rules.rs`: AC-7 to AC-10, S-003/AC-12, TC-1, TC-2, TC-3, TC-6, the case of QA, the preview equal to the change, another owner, a failure in the middle, the log.
- **Changed on purpose**, because S-003/AC-12 is new, both in `sp006_rules.rs`: `sp006_the_same_category_chosen_again_is_set_by_hand` and `sp006_there_is_no_rule_to_the_uncategorized_category` expected `manual` for "Por categorizar" and now expect `default`; the second also counts that movement in the preview (2, was 1). In `rule_text.rs`, three U+200B are now too short, not "only punctuation" (TC-6).
- Seen to fail: newer rules holding a change back, what was decided before not evaluated, `manual` kept without a category (both ways), the sequence changed, `normalize` keeping U+200B.
- `cargo llvm-cov --manifest-path backend/Cargo.toml --workspace --fail-under-lines 80`, with the private samples: 72 + 192 + 81 passed, 1 ignored (the writer of the contract file), 0 failed; 98.9% of lines. Clippy with `-D warnings`, format and `scripts/secret-scan` clean.

### Measured

- Release build, real process, 20 000 invented movements, 200 rules, a rule that decides 2 000: create 44 ms, preview of a change 12 ms, change 73 ms, delete 40 ms; correct one movement 14 ms; list of 200 rules 1 ms.
- The shipped release program, four checking exports, 398 movements, share without a category at each step: imported 202 (50.8%); 1 corrected 201 (50.5%); rule created 185 (46.5%); undone 201; created again 185; its category changed 185, 16 changed; its text changed to one that matches nothing 201; back 185; a starting rule that decided 40 deleted 225 (56.5%); the own rule deleted 241 (60.6%); the category taken from the corrected one 242 (60.8%).

### Not verified
- Windows and macOS. The screens.

### Skipped or deviated
- None.

### Only the user can do
- None.

### Changed after review (cycle 06)

- A change that keeps the text now checks that text too. A rule kept by cycle 05 that is too short without its invisible characters answers `422 rule_text_too_short`, which the screen already explains, instead of `500`; with another text it is changed, and it can be deleted. One that is long enough loses the invisible characters at its next change. The contract did not change.
- Tests, seen to fail with 500: `sp010_tc6_an_older_rule_that_is_too_short_now_asks_for_another_text`; and one unit test in `change.rs`. Suite: see T-059.
- Not verified, skipped or deviated, only the user can do: none.
