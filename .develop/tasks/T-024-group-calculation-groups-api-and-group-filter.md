---
id: T-024
title: Group calculation, groups API and group filter
spec: SP-009
story: S-006
owner: dev-backend
status: done
depends_on: [T-030, T-086, T-087]
date: 2026-12-26
---

# T-024 Group calculation, groups API and group filter

Spec: [[SP-009-group-transactions-by-merchant]] · Story: [[S-006-group-transactions-by-merchant]]

## What to do

- `ListGroups` with the group key of T-030 (SP-012): SP-009 Behavior 2, internal transfers excluded; `rule_text` of each group with the function of SP-006; average and single category.
- The key as SP-009 Behavior 1a changes it, in `core/reporting/groups.rs`, for the summary too.
- The key, `group_id` in `ListTransactions` and `top_spending_groups` exist since T-030.
- The group key never leaves the server. The contract is there since T-086.

## Contracts and boundaries

- Fills `GET /api/reports/groups` and the new fields of `Group`. Works only in `reporting`, after T-087 and by the same agent; does not touch the contract. The rule text comes from the function of Categorization, through what Reporting already uses, not from a copy.

## Acceptance criteria covered

S-006/AC-1 to AC-6 (API side); SP-009/TC-1, TC-2, TC-3.

## Required tests

- Unit: average rounding, single or mixed category; Behavior 1a at its limits, with both ways of writing a payment of services.
- Business: AC-1 to AC-6; a group's list sums to its total; the ten largest groups are those of the summary; no group counts the movements of a deleted import; TC-1; TC-2. Numbers with nine digits are put together by the test (`format!`), never written whole: the secret scan refuses them, and its rule stays as it is. The optional `real_samples` prints how many places there are before and after, as counts.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27.** `GET /reports/groups` is real, and so is every field of `Group`, also in "Onde gastou mais".

- `ListGroups` in `core/reporting/groups.rs`; the ten largest groups of the summary are the beginning of the same list. The list behind a group is `listTransactions` with its `group_id`, the same filters and `counted_as=counted`.
- Behavior 1a, where the text leaves room: (a) with two mobile numbers and no name after them, both are in the key, and the rule text ends at the first; (b) the reference of a payment of services is also read when it is written in three parts of three digits, because otherwise two entities would be one place; a mobile number in parts is not, as the spec says "together"; (c) punctuation left alone also goes from the key when a number is kept, so `MBWAY 05/03 ‹A›` and `MBWAY ‹A›` are one person; (d) the name keeps that punctuation, `COMPRA / ZARA`, because Behavior 2 takes only the digits out of it; (e) `MBWAY ‹A›` and `MBWAY +351‹A›` are two places, because the spec keeps the country.

**Tests**, seen to fail first: `sp009_groups.rs` (S-006/AC-1 to AC-7, API side; a deleted import; TC-2; TC-3); units for every beginning, 8 to 14 digits, a name before and after, both ways of an entity, and 20 000 random descriptions. `sp009_model.rs`: 40 random stores of two accounts, with places known before they are written in 30 ways, corrections by hand and 120 rules created from groups. Groups, pages, lists and the summary are compared with the movements one by one; after each rule every movement must be where "the oldest rule wins and what was set by hand stays" puts it (17 kept by hand, 33 kept by an older rule). Seven faults put in on purpose, in a copy, are each found. The unit test of the ten largest became one of the order; the limit of ten is proved by the business tests.

**Real files, counts only** (`real_samples`; every group equals its list to the cent and every movement that counts is in exactly one):

| | Groups (before 1a) | Movements | In groups of two or more | Same rule text as another group | Name begins as another's |
|---|---|---|---|---|---|
| All accounts, money out | 164 (163) | 400 | 288, 72 % | 4 | 5 |
| All accounts, money in | 20 (20) | 47 | 32, 68 % | 0 | 3 |
| Checking, money out | 127 (126) | 338 | 252, 75 % | 2 | 1 |
| Card, money out | 39 (39) | 62 | 33, 53 % | 0 | 1 |

The last two columns are what a script can tell of a place that appears more than once; whether they are the same place only a person can say.

**For the PO — the rule of a group does not always take the whole group.** On the real files it does in 178 of 184 groups. In the other 6, all of money out, no part of the description is long enough to name the place, so SP-006 Behavior 1a proposes the whole description, with its numbers, and the rule takes only the movements that have the same ones. Five of the six already have a category from a rule, so the screen does not offer it there; one group of 2 movements is offered it and would have 1 of 2 taken. The text of another movement of the group would not help. Built as the spec says; the preview of the dialog tells the number. For 17 of the 184 the rule also takes movements of another group. `COMPRA 77 LOJA AZUL`, with fewer than four digits, proposes `COMPRA`: it is the rule text of SP-006 and not of groups.

**Measured** (TC-3, release, real process, 20 000 movements over 24 months): money out, 2 722 groups, 82 ms; money in, 1 210 groups, 40 ms.

**Also here, asked by the orchestrator:** the race in `sp002_tc10_a_handler_on_a_blocking_thread_does_not_hold_the_stop`. The test took an answer on a second connection as a sign that the request on the first had been read. Each connection has its own task, so on a busy computer the stop could come first, find nothing in progress and end at once, without `stop_deadline_reached`. The handler now writes a file when its thread is blocked and the test waits for it; no limit was raised and what is proved is the same. With 48 copies at a time, three times, the old one failed once in 144 in this way, and the new one never. The comment of `sp012_report.rs` (T-091) is corrected.

**Run** on a copy of the shared tree with the work of T-015, T-016, T-051 and T-088 in it, with the private samples: `cargo llvm-cov --workspace --fail-under-lines 80`: 694 passed (146 core, 122 app, 426 business), 0 failed, 2 ignored (they write files, by hand), 99.04 % of lines. Clippy with warnings as errors and format clean; `sh scripts/secret-scan` passed; `criteria-check` 86 of 86. After it, others changed `process.rs` and `sp014_deletion.rs` of the tests: those two versions were not in this run.

**Not verified:** Windows and macOS; the screens (T-025). `sp002_tc10_half_a_request_does_not_hold_the_stop` and `sp002_tc10_a_second_interrupt_ends_the_wait` rest on the same idea about two connections and were not seen to fail; they were left as they are. · **Skipped or deviated:** none, with the readings (a) to (e) above. · **Only the user can do:** none.

**2026-12-27, after QA of cycle 10 (findings 1 and 2).** Replaces what "For the PO" above says about the rule of a group.

- **The text of a group** (`core/reporting/group_text.rs`), out of its most recent description: of the texts that are in **every** transaction of the place, the one that is in the **fewest** others. All accounts, months and categories of the direction are looked at, as the rule will do, so the text does not change with the filters. Of two in as many: the one after a number of four digits or more, then the one with more letters. Numbers are left out, but for the one that says who was paid (Behavior 1a) and for the whole description where SP-006 already proposes it, when it takes fewer others.
- **When one leaves some out:** the words that begin the description and are in more than a quarter of the other places name an operation. If nothing else is in all of the group ("COMPRA 4821 BP 1", "COMPRA 4822 BP 2"), the whole description is proposed, and `group_left_out_count` says how many stay out. "COMPRA" there would take nearly everything and win over every later rule.
- **From one movement** (`core/categorization/correction.rs`): SP-006 is as it was, but when no number has four digits and the first part is in more than a quarter of the movements of the direction, the part in the fewest is proposed: "COMPRA 77 LOJA AZUL" gives "LOJA AZUL", "LOJA CENTRAL 12 LISBOA" still gives "LOJA CENTRAL". No criterion of S-003 forbids it: AC-2 asks for a text from the description that can be edited. SP-006 Behavior 1a needs this sentence from the architect, and its known limit "PAG SERV 12 VODAFONE" holds only while "PAG SERV" is in a quarter or less.
- **What stays out** (`core/categorization/left_out.rs`, `FindGroup` in Reporting): counted before the rule and, after it, from what the rule really decided.

**Real files, counts only**, all accounts, 184 groups (164 money out, 20 money in):

| | Before | After |
|---|---|---|
| Groups whose rule leaves something out | 6 | 0 |
| Groups whose rule takes others too | 17 | 16 |
| Groups that propose the same rule as another | 4 | 0 |

One group of 3 pays for it: the only text that is in all of it takes 12 movements of another place, where before it took 1 of the 3.

**Tests:** `sp009_model.rs` says the text by trying every sequence of words, and the count of what stays out, over the 40 stores and 120 rules; `report_model.rs` uses the same; the cases of QA in `sp009_groups.rs` and in the units. With the texts of before put back, the tests of the text fail; ten faults put in on purpose, in a copy, are each found. The test of `group_left_out_count` was written together with its code: it was seen to fail only by those faults.

**Run** on a copy of the shared tree: `cargo llvm-cov --workspace --fail-under-lines 80` with the private samples: 710 passed (149 core, 128 app, 433 business), 0 failed, 2 ignored, 99.03 % of lines; clippy and format clean. **Measured** (release, 20 000 movements): groups 195 ms and 97 ms with a page of 200, summary 238 ms.

**Not verified:** Windows and macOS; the screens. · **Skipped or deviated:** the text that only names an operation, above, although it would take the whole group. · **Only the user can do:** none.

**2026-12-27, after the review of cycle 10 — the name of the shop, not the longest word.** Replaces how the text is chosen, above; the counts after a rule and the contract are as they were.

- The text of a group is **the first name after the operation** that is in every transaction of the place. What follows it, a city or "CONTACTLESS", is never preferred, not even when it is in fewer others today: other shops of the same city come later, and the older rule would take them. How many others a text takes now decides one thing only: whether the whole description, where SP-006 proposes it, is better than the name.
- *With a number of four digits or more:* what is before it is the operation, as in SP-006. "COMPRA 1234 FNAC 3 COIMBRA" gives "FNAC".
- *Without one:* the beginning is the shop ("CAFE 12 LISBOA" gives "CAFE", "LIDL 77 CONTACTLESS" gives "LIDL"), unless it is in more than a quarter of the other places; then it is an operation and what follows is the name ("COMPRA 77 LOJA AZUL" gives "LOJA AZUL"). From one movement it is the same rule, now by places and not by movements.
- A name of three letters gives way to the whole description, as in SP-006, when that is in all of the group.

**Known limits.** (a) With no other place in the store, nothing tells an operation from a shop, and the longer part is proposed: "CAFE 12 LISBOA" alone gives "LISBOA". (b) An operation in a quarter of the other places or less, followed by a short number, is still taken for the name, as SP-006 says of "PAG SERV 12 VODAFONE"; and in a very small store a chain in more than a quarter of the places is taken for an operation. (c) A shop of one or two letters is too short for a rule: "COMPRA 1234 H3 COIMBRA" gives "COIMBRA", from one movement too, as SP-006 always did. The dialog shows what the rule takes.

**Real files, counts only**, all accounts, 184 groups: 0 leave something out; 18 take others (16 before this correction, 17 before QA); 4 propose the same rule as another (0 and 4); **6 proposals changed** with this correction, all of money out.

**Tests**, seen to fail first: the cases of the review and others in the unit test; `sp009_model.rs` says the same rule in its own words, has shops with a number and a city, and ends each of the 40 stores with **later months**: other shops of the same cities, paid in the same ways and by the same operations, are taken by no rule made from a group, and more of the same shop is (6 rules put to that test). Seven faults put in on purpose, in a copy, the longest word and the fewest others among them, are each found. The expected answer for a group of one "BAR" is again the whole description.

**Run** on a copy of the shared tree with the private samples: 710 passed (149 core, 128 app, 433 business), 0 failed, 2 ignored, 99.04 % of lines; clippy and format clean.

**Not verified:** Windows and macOS. · **Skipped or deviated:** the description of `Group.rule_text` in the contract still says "the one that takes the fewest other transactions", because the contract was not to change; the words need a correction. · **Only the user can do:** none.

**2026-12-27, three ends after the approval of the reviewer.** (1) The words of `Group.rule_text` in the contract say how the text is chosen now; types generated again, none changed. (2) `sp009_model.rs`: at least 15 again for the six counters, with more corrections by hand, and at least 5 for the later months, apart. (3) The test of what stays out has a movement sent back to "Por categorizar", also as an earlier version kept it ("set by hand"); it fails when `left_out.rs` takes every "set by hand" as protected.

**Corrects what is said above about later months.** With other random stores the model met limit (b): one of 120 rules was "COMPRA", from "COMPRA 77 LOJA AZUL" in a store where 3 of the 15 other places have that word, and it took the later purchases. So "taken by no rule made from a group" holds but for that limit. The model now counts it apart (1 of 120, at most 2 accepted) instead of not meeting it by luck. The code did not change.

**2026-12-27, after the later months of QA — a name of three letters is never alone.** Replaces, above, what is said of names of three letters and of limit (b).

- When the name has three letters, the text is the longest one, of whole words, that is in all of the group, has the name and **goes on after it** ("COMPRA 1234 GAP 3 COIMBRA" and "COMPRA 5521 GAP 3 COIMBRA" give "GAP 3 COIMBRA"); without one, the whole description of the most recent movement, and `group_left_out_count` says what stays out. A text that only has words before the name is not enough: "COMPRA 4821 BAR" would take "COMPRA 4821 BARBEARIA".
- The operation is not proposed in its place: "COMPRA 12 GAP" gives itself, from a group and from one movement.
- **Limit (b) is smaller.** The words before a short number are an operation also when they are what comes before a number of four digits and a name in one other place, however few have them. So "COMPRA 77 LOJA AZUL" gives "LOJA AZUL" as soon as there is one "COMPRA 1234 TALHO". What is left: an operation that nobody writes with a long number, in a quarter of the other places or less.
- Names of four letters or more after a long number, and those QA found right, are chosen as before.

**Real files:** 0 of 184 proposals changed; 0 groups leave something out and 18 take others, as before.

**Tests**, seen to fail first: the cases of QA in the unit test, by the API and from one movement. `sp009_model.rs`, now 80 stores and 240 rules, has names of three letters and, in the later months, longer ones that have them inside ("BARBEIRO", "SINGAPURENSE", "GIRASSOL"): none is taken by a rule of another place, and the case of "COMPRA" of the note above was not met (0 of 240). Each of the six counters is seen at least 15 times, and the later months have their own minimum. Six faults put in on purpose, in a copy, are each found.

**Run** on a copy of the shared tree with the private samples: 718 passed (155 core, 128 app, 435 business), 0 failed, 2 ignored, 99.05 % of lines; clippy and format clean. After it only words of the contract changed.

**Not verified:** Windows and macOS. · **Skipped or deviated:** a longer text must go on after the name, narrower than "contains the name". · **Only the user can do:** none.
