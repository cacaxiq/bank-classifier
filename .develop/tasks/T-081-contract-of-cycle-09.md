---
id: T-081
title: Contract of cycle 09
spec: SP-020
story:
owner: dev-backend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-081 Contract of cycle 09

Spec: [[SP-020-months-that-look-complete]]

## What to do

First of the cycle: the front end waits for it. The contract, from the code, and then the generated types (`pnpm --dir web api:types`):
- SP-020 Behavior 3: `accounts_behind` in `Summary` and `Evolution`, schema `AccountBehind`.
- SP-008: `createCategory`, `changeCategory`, `deleteCategory`; `CategoryInput`, `CategoryChange`, `CategoryDeletion`; `name_taken` and `category_protected`; `RulePreview.released_count`; `left_by_hand` in `RuleOutcome` and `RuleDeletion`.
- The routes behind the protection that exists, with their parameters checked. **Until T-082, T-022 and T-078:** `accounts_behind` is empty; the three operations store nothing and answer `404 not_found`; `released_count` is 0 whenever there is a `rule_id`; `left_by_hand` is absent.
- Say in the notes "the contract is ready", with what the front end needs to know.

## Contracts and boundaries

- The three routes of SP-014 are **not** here: T-035 adds them, so that SP-014 can pass to the next cycle whole.
- Works in the contract, `platform/http.rs`, `platform/contract.rs`, `reporting/http.rs`, `categorization/http.rs`, `categorization/rules_http.rs`. In `web/`, only `schema.gen.ts` and the functions of `api/client.ts` for the three operations.
- Leaves `reporting/http.rs` to T-082, and `categorization` to T-022, when it ends. No migration.

## Acceptance criteria covered

None alone: the base of SP-020 and SP-008.

## Required tests

- Contract test; the new routes without the token and from another origin; each value that is not accepted (`422`); no free text in a query parameter.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — the contract is ready.** `contracts/openapi.yaml` has everything of SP-020 and SP-008; the three routes of SP-014 are not there (T-035).

**`web/` was not touched**, by the brief of the orchestrator: whoever needs the types runs `pnpm --dir web api:types` and writes the three functions in `api/client.ts`.

What the front end needs to know:

- `Summary.accounts_behind` and `Evolution.accounts_behind`: always there. Empty until T-082.
- `createCategory` answers `201` with the `Category`. `changeCategory` takes any of `name`, `kind`, `fixed_commitment`, not `null`. `deleteCategory` needs `move_to` (`422` without it).
- Input kinds are `ChosenCategoryKind`: `income`, `spending`, `internal_transfer`. `CategoryKind`, with `uncategorized`, is only for answers.
- `409 name_taken` on creating and renaming; `409 category_protected` on the kind and the deletion of "Por categorizar"; `422 validation_failed` for a name that is empty or over 60 characters, for `fixed_commitment: true` with a kind other than spending, and for a `move_to` that is unknown or the category itself; `404` for a category that does not exist.
- `CategoryDeletion.deleted_rules` are whole `Rule`s, as they were before the deletion.
- `RulePreview.released_count`: always there with `rule_id`, absent without it.
- `RuleOutcome.left_by_hand` and `RuleDeletion.left_by_hand` (`LeftByHand`): absent when there are none. They do not carry the category: it is the one the rule had **before**, which the screen already has in its `Rule`.

**Until T-022, T-078 and T-082:** the three operations check what they get, store nothing and answer `404 not_found`; `released_count` is 0; `left_by_hand` is absent; `accounts_behind` is empty.

Files: the contract; `platform/http.rs`, `contract.rs`, one line each in `logging.rs` and `refusal_text.rs` (cause `category_protected`); `reporting/http.rs`; `categorization/http.rs`, `rules_http.rs`; `core/categorization/category.rs` (what is checked without the store); tests `sp020_contract.rs`, and four expected answers with the new field.

**Later the same day:** the answers that were fixed are real since T-022 and T-078. The contract of these operations did not change after the note above.

**Tests:** `sp020_contract.rs`; the nine that failed first are now green, in the run told in T-022.

**Not verified:** none. · **Skipped or deviated:** the generated types and `api/client.ts` were left to the front end. · **Only the user can do:** none.

**2026-12-27, after QA findings 2, 3 and 4 — the contract is ready again.** By decision of the orchestrator. What the front end needs to know:

- `deleteCategory` has the optional parameter `rules`: `move` (when absent) or `delete`. `CategoryDeletion.moved_rules` is how many rules give the receiving category now; `deleted_rules` has only those that were deleted. Into "Por categorizar" they are always deleted.
- `Evolution.months_before_card`: always there, the months to mark because a card begins later, the one where it begins included when it begins on day 8 or later. It replaces the rule in `partial.ts` (`firstDays.some(...)` and `beginsLate`), which now marks a month only when it is in this list. Empty when an account is asked.
- `accounts_behind` keeps its form; fewer accounts are in it. **In end-to-end tests** every import is made today, so an account that is 7 to 35 days behind is told only when the others were imported on a later day; over 35 days it is told as before.

**Done, the same day:** the answers are real. The contract did not change after this note.

**What the calculation says, for the specs** (`core/reporting/accounts_behind.rs`, `before_card.rs`, `core/categorization/manage.rs`):

1. *Finding 2.* An account is not behind when its latest import is of the same day (UTC) as the latest one of the accounts ahead of it, or later, and it stopped at most 35 days before the last of them. "Ahead" are only those that make it stop, with movements 7 days or more after it: one that ended 3 days later says nothing by being imported again. An import that added nothing counts; one that was deleted does not.
2. *Finding 3.* With two or more cards **with movements**, a month before a card begins is marked only when a bill without its other side was paid in it or up to 50 days after its end, the number of Behavior 1. **Narrower than "in or after":** otherwise one bill of October that no card has would mark January to June again, which is this same finding. A bill whose other side can still come (less than 15 days before the last movement of the cards, SP-019) does not count. The month where the card begins follows the same rule. With one card nothing changes; an empty second card does not count.
3. *Finding 4.* Rules that move keep their identity, age and order, and the movements they decided go on being decided by them (source `rule`), so nothing is evaluated and nothing changes in the next import. With `rules=delete` it is as before. A consequence: joining "Pagamento do cartão de crédito" to another category of internal transfers keeps the note about card payments, because its starting rules go there.

**Accepted:** two files of different dates imported on the same day are taken as equally new, up to 35 days; between midnight and 1:00 in summer the day in UTC is the one before.

**Tests**, each seen to fail first: `sp020_model.rs`, 400 random calendars (one to three checking accounts, cards, some empty, bills with and without their other side, a leap year) through the API against the same said day by day; `sp020_behind.rs` (the cases of QA, 35 and 36 days, 14 and 15 days, one card); a unit test in `accounts_behind.rs`; `sp008_model.rs` and `sp008_categories.rs` for the rules, also with a failure in the middle. Eight faults put in on purpose, in a copy, are each found; one was not at first, and the calendars were made harder. In `sp020_behind.rs` every account is now imported on the day of its last movement, because the day counts; what the older tests expect did not change.

**Run on a copy of the shared tree:** `cargo llvm-cov` with the private samples: 576 passed (116 core, 98 app, 362 business), 0 failed, 1 ignored, 98.88 % of lines. `real_samples`: 0 accounts behind; 8 of 12 months before the only card, as before. Format clean; clippy stopped only at `sp014_journal.rs:291`, of SP-014.

**Not verified:** Windows and macOS; the screens, which still have to use `months_before_card` and offer `rules`. · **Skipped or deviated:** point 2, narrower than asked. · **Only the user can do:** none.

**2026-12-27, later — a card that was replaced is not behind.** The contract did not change. In `accounts_behind.rs`: a card that stopped is not told when another card has its first movement from 35 days before to 35 days after the last one of this, and goes on after it; unless a bill that no card has was paid after that last movement. A bill whose other side can still come (SP-019, 15 days) does not count here: otherwise the newest bill of the new card would bring the warning back every month.

**Accepted:** a card with only a few weeks of movements, forgotten, beside another that begins in the same weeks, is taken as replaced until one of its bills is 15 days old without its other side.

**Tests**, seen to fail first: `sp020_behind.rs` (35 and 36 days on both sides, 46 and 80 days later, two cards in use together, bills before, after and recent); `sp020_model.rs` has now 800 calendars, with replaced cards (33 seen) and cards told while another goes on (77 seen). Four faults put in on purpose, in a copy, are found by the tests; 36 days in place of 35 only by those of `sp020_behind.rs`.

**Run on a copy of the shared tree:** `cargo llvm-cov` with the private samples: 577 passed (116 core, 98 app, 363 business), 0 failed, 1 ignored, 98.88 % of lines; clippy and format clean. `real_samples`: 0 accounts behind, 8 of 12 months before the only card, as before.

**Not verified:** Windows and macOS. · **Skipped or deviated:** the recent bill, above. · **Only the user can do:** none.
