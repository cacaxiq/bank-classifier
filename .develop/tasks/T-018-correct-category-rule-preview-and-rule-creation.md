---
id: T-018
title: Correct a category, rule preview and rule creation
spec: SP-006
story: S-003
owner: dev-backend
status: done
depends_on: [T-052]
date: 2026-12-26
---

# T-018 Correct a category, rule preview and rule creation

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

- `CorrectCategory` (assignment becomes `manual`; returns the rule proposal), `PreviewRule`, `CreateRule` with the re-evaluation policy, as SP-006 Behavior 0 to 5, behind the routes of T-052. A new rule gets the owner's highest `sequence` plus one, in the same unit of work.
- The rule text of a description as a pure function (Behavior 1a), used for the proposal and later by SP-009; cut at 100 characters, and a proposal that is too short has a preview of zeros.
- The policy is a domain service: transactions set by hand are never touched; the others the rule matches are evaluated again against all rules, and the oldest matching rule decides ([[0011-rule-precedence-the-oldest-rule-wins]]).
- The preview breakdown (`match_count`, `applies_count`, `held_back` per older rule) and `held_back` on creation (Behavior 2 and 3). Open point 1 is resolved: the older rule wins.
- Measure TC-5 with a release build and report the times.

## Contracts and boundaries

- Fills the routes of T-052. Works in `categorization` (`core` and `app`) and, for the lookup of transactions by text, in `app/importing/store.rs`. No contract change: a flaw in it goes back to the architect.
- Rule text travels in bodies only.

## Acceptance criteria covered

S-003/AC-1 to AC-11 (API side); SP-006/TC-4, TC-5.

## Required tests

- Unit: re-evaluation policy (both creation orders); preview breakdown; sequence of a new rule; rule text (examples and property of Behavior 1a) and direction.
- Business: one test per criterion AC-1 to AC-11, synthetic descriptions; AC-4 and AC-7 through an import, AC-7 in both creation orders; AC-10 with 12 held-back transactions and with none; TC-4; another owner's transaction and category are `404` and `422`.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `core/categorization/correction.rs` (new): `CorrectCategory`, `PreviewRule`, `CreateRule`. `reevaluation.rs` (new): the policy and the breakdown, pure. `rule_text.rs`: `rule_text_of` (Behavior 1a), for SP-009 too. `matching.rs`: `RuleMatcher::assign`, now shared by the import and the re-evaluation.
- Ports: `AssignmentRepository::replace` and `current`, `TransactionLookup::containing` and `describe`, `CategoryRepository::names`; adapters in `app/categorization/store.rs` and `app/importing/store.rs`.
- `app/categorization/rules_http.rs`: the three routes answer. Log lines `category_corrected` and `rule_created`: identifiers, counts and duration.
- The contract is the one of T-052, unchanged. No migration, no dependency. No file of T-044 or T-045 touched.

### How it behaves where the spec leaves room

- An identifier that is no UUID is unknown: `404` when correcting, `422 validation_failed` for the category of a rule.
- A description that is only an operation and a card number ("COMPRA 4821") is proposed whole, as step 3 of Behavior 1a says.

### Tests

- Unit: `reevaluation.rs` (4), `rule_text.rs` (3 more), `correction.rs` (1). Business: `sp006_rules.rs` (18): AC-1 to AC-11, TC-1 (the numbers), TC-4, another owner, the deleted-category edge of Behavior 3, the log. `sp006_performance.rs`: TC-5.
- Seen to fail with the rule broken: movements set by hand not protected, sequence not the highest plus one, direction ignored, every written assignment counted as changed, owner left out of the lookup. The direction one first passed; `s003_ac9` was extended until it failed.
- `BANK_CLASSIFIER_SAMPLES_DIR=... cargo test`: 60 + 142 + 66 passed, 1 ignored (the writer of the contract file), 0 failed. Clippy with `-D warnings`, format and `scripts/secret-scan` clean. Lines covered: 98.9%.
- The shared tree, with T-044 as it was then: 68 + 142 + 66 passed; clippy clean.
- `pnpm --dir web api:check`: passes, the generated types agree with the contract.

### Measured

- TC-5, release build, real process, 20 000 movements and 200 rules: correction 11 ms, rule that takes 1 999 movements 40 ms (target 2 s each).
- Real files (`real_samples`, release build, four checking exports, 398 movements): one corrected, of a description that repeats 17 times; the rule proposed caught the 16 others, 0 held back. Uncategorized 202 (50.8%) before, 185 (46.5%) after. The movement was chosen for repeating most, so this is the best single rule, not the usual one.
- The shipped release program, with an invented file: import, correction, rule with one held back, summary, stop with exit code 0.

### Not verified
- Windows and macOS. The screens (T-019, T-053, T-054).

### Skipped or deviated
- Two small files outside `categorization` and `importing/store.rs`: `core/reporting` and `app/reporting/store.rs` gained the reading of one transaction, which the answer of the correction needs.
- `real_samples` was extended with the correction and the rule; it prints counts only.

### Only the user can do
- None.

### Changed after review (cycle 05)

- **Proposed text** (`rule_text_of`). The first number with four or more digits ends the operation (digits with no letter between them are one number: a date, a reference in parts). Of what follows, or of everything when there is no such number, the first part without digits that has three or more letters is the name, and is proposed. When it has only three letters, or there is none, the whole description is proposed. Matching did not change.
  - "PAG SERV 20151 / 123 456 VODAFONE" gives "VODAFONE"; "COMPRA 4821 LIDL 123 PORTO" gives "LIDL"; "COMPRA 4821 BAR 12" and "COMPRA 4821" stay whole.
  - Real files, `real_samples`, counts only, always correcting the movement whose proposed text repeats most:

    | | before | now |
    |---|---|---|
    | Corrections to 25%, 10%, 0% uncategorized | 10, 44, 83 | 11, 48, 87 |
    | Rules that caught more than the movement corrected | 23 of 83 | 22 of 87 |
    | Proposals that differ, of the 202 uncategorized movements | | 46 |

  - The trade-off: four more corrections to reach zero, mostly from descriptions with nothing after the number, now kept whole. Proposing the words before the number there gives 11, 45 and 84, but brings back "COMPRA" and "PAG SERV". Taking the longest part instead of the first gives 10, 47 and 86, but proposes "PORTO" for "COMPRA 4821 LIDL 123 PORTO".
  - Known limits: an operation followed by fewer than four digits is not recognised ("PAG SERV 12 VODAFONE" gives "PAG SERV"); a name of four letters can still be inside another word; "COMPRA 4821 BAR" kept whole still matches "COMPRA 4821 BARBEARIA".
- **Examples** in the preview: contract in T-052. `Breakdown` collects them; `TransactionText` now has the description as shown, so the port method `describe` is gone.
- **No rule to the uncategorized category**, told by its kind: no proposal, and creating or previewing one is refused. The corrected movement stays `manual`, as Behavior 1 says; QA also proposed giving it back to the rules, which is for the PO.
- **A rule text without a letter or a digit** is refused. This also refuses three invisible characters (observation of security).
- Tests: `sp006_rules.rs` (3 more), `reevaluation.rs` (1), `rule_text.rs` and `sp006_contract.rs` extended. The table of the rule text in `rule_text.rs` follows the new rule: "UMA DUAS TRES", "TRANSFERENCIA" and "AB 1234 LOJA" were cases of the old one. `real_samples` now measures the corrections above. Seen to fail: three letters accepted alone; the uncategorized category accepted.
- `cargo test --workspace`: 72 + 158 + 70 passed, 1 ignored. The same under `cargo llvm-cov --workspace --fail-under-lines 80`: 99.0% of lines. Clippy with `-D warnings`, format and secret scan clean. TC-5 again: 12 ms and 42 ms.
- Not verified: `web/` end to end with these changes.

### Corrected after the second look (cycle 05)

- `after_operation` looked only at the first number; it now looks for the first one with four or more digits, as Behavior 1a says. "COMPRA 3D SECURE 4821 ZARA PORTO" gives "ZARA PORTO", not "COMPRA". Two cases added to the test, seen to fail with the earlier code.
