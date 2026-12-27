# The last gate — cycle 10

T-092, SP-022 Behavior 6 to 9. Written on 2026-12-27 by QA, who had not built or checked this product before.

**Delivered version:** `2026-12-27-b1eeca8`, run 52180550106 of `program.yml`. After it, on 1cb9578, only a test changed.

**What ran where.** "The run" is that run on GitHub, on the very file that is delivered: Windows and the Intel Mac in attempt 1, the Apple Mac in attempt 2, which repeated only that job on the same built file. The three logs were read, and that of the Apple Mac in attempt 1. "Here" is the Linux machine of the team: a release build of the same commit, made by QA from `git archive b1eeca8` in a temporary folder with its own target, because the files for Windows and Mac cannot run on it. Between cab5eb6, which `scripts/pipeline` published, and b1eeca8 only two tests differ outside the records (`web/e2e/place.spec.ts`, `web/measured/checks.spec.ts`; `git diff --stat`).

| Line | State |
|---|---|
| 1 Every criterion | **met**, with what is said below; SP-017 can now be marked accepted |
| 2 Opens by double click | **met**: all green, SHA-256 equal; QA could not download the files from this machine |
| 3 J1 to J6 | **met** on the three systems and here, with and without a network, and by the two readers of line 7 |
| 4 The figures | **met** |
| 5 The limits | **met** |
| 6 Nothing above low | **met** |
| 7 The gate and the guide | **met**; `sh scripts/pipeline` on the closing commit is still to be run, after this report |
| 8 The owner | the steps are written; only the owner can answer |

## 1. Every criterion

- **Who:** QA, here; the run.
- **Command:** `node scripts/criteria-check.mjs`; the suites below; a script of QA that takes from the three logs each test that passed, by its name, and puts it beside the criterion it names.
- **Result:** 86 of 86 have a test that names them, and every one of those tests passed. Taking `S-001/AC-11` out of its test, in the copy, gives "FAIL S-001/AC-11 has no test that names it", 85 of 86.
- **Every spec accepted:** 20 of 22. SP-022 is this one. SP-017 is "in progress"; the green run it waited for exists.

| Suite of b1eeca8 | Windows | Apple Mac | Intel Mac | Here |
|---|---|---|---|---|
| Rust | 604 passed | 711 passed | 711 passed | 718 passed |
| Interface | 731 passed, 1 expected to fail | the same | the same | the same |
| End to end, Chromium | 148 passed | 148 passed (attempt 1: 1 failed, line 2) | 148 passed | 148 passed |
| End to end, Firefox | 148 passed | 148 passed | 148 passed | not installed |
| End to end, WebKit | does not exist there | 148 passed | 148 passed | not installed |
| Format, clippy, lint, types, workflow, gallery (42) | — | — | — | all passed |

Rust ignores 2 tests everywhere: they write the fixtures. Windows runs 107 fewer than the Macs, because they are only for Unix.

**How the tests were read.** Each criterion against its business test in Rust and, where there is one, its test on the screen. The unit tests of the interface that also name a criterion passed but were not read one by one.

In the table: **On** is where the Rust test passed (W Windows, A Apple Mac, I Intel Mac, L here). **Runs of 8** counts the machine and engine pairs of the run in which the test on the screen passed (2 on Windows, 3 on each Mac); all passed here too, in Chromium.

| Criterion | Business or unit test (Rust) | On | On the screen (`web/e2e`) | Runs of 8 | Proves it? |
|---|---|---|---|---|---|
| S-001/AC-1 | `s001_ac1_the_first_account_is_created_by_giving_it_a_name` | WAIL | `first-account.spec.ts` | 8 | Names it; proves the first screens. That **every** text is Portuguese of Portugal no test says: the texts are in one file (`pt-PT.ts`), where a search by QA for some 25 Brazilian and English words found none |
| S-001/AC-2 | `s001_ac2_a_file_with_unknown_names_shows_its_rows_and_asks_for_the_columns` | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-3 | `s001_ac3_every_row_becomes_one_transaction` and 2 more | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-4 | `s001_ac4_ac5_an_imported_file_arrives_categorized_by_the_starting_rules` | WAIL | `journey.spec.ts` | 8 | Yes |
| S-001/AC-5 | `s001_ac4_ac5_an_imported_file_arrives_categorized_by_the_starting_rules` | WAIL | `journey.spec.ts` | 8 | Yes |
| S-001/AC-6 | `s001_ac6_the_figures_equal_the_file_to_the_cent` and 1 more | WAIL | `journey.spec.ts` | 8 | Yes |
| S-001/AC-7 | `s001_ac7_unreadable_rows_are_left_out_and_told_with_the_reason` and 1 more | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-8 | `s001_ac8_a_file_that_is_no_csv_is_refused_and_nothing_is_stored` and 2 more | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-9 | `s001_ac9_accents_in_windows_1252_are_intact` and 1 more | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-10 | — | — | `journey.spec.ts` | 8 | Names it, and proves it of the page only. Of the program: SP-022/TC-3 and the run without a network (line 3) |
| S-001/AC-11 | `s001_ac11_no_copy_of_the_file_is_left_and_the_log_tells_nothing_of_it` | AIL | — | — | Yes, on Mac and Linux. **Not run on Windows** (finding 1) |
| S-001/AC-12 | `s001_ac12_the_real_structure_is_read_without_indicating_anything` and 3 more | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-13 | `s001_ac13_the_columns_are_proposed_and_each_can_be_changed` and 1 more | WAIL | `import.spec.ts` | 8 | Yes |
| S-001/AC-14 | `s001_ac14_the_account_data_and_the_balances_stay_in_the_file` and 1 more | AIL | `import.spec.ts` | 8 | Yes; the part of the store and the log not on Windows |
| S-002/AC-1 | `s002_ac1_an_excel_file_of_either_format_is_read_like_a_csv` and 2 more | WAIL | `formats.spec.ts` | 8 | Yes |
| S-002/AC-2 | `s002_ac2_the_header_is_proposed_below_the_title_and_another_can_be_chosen` and 2 more | WAIL | `formats.spec.ts` | 8 | Yes |
| S-002/AC-3 | `s002_ac3_a_debit_is_money_out_and_a_credit_is_money_in` and 2 more | WAIL | `formats.spec.ts` | 8 | Yes |
| S-002/AC-4 | `s002_ac4_the_next_file_is_read_with_the_remembered_mapping` | WAIL | `mapping.spec.ts` | 8 | Yes |
| S-002/AC-5 | `s002_ac5_a_changed_layout_is_told_and_mapped_again` and 1 more | WAIL | `mapping.spec.ts` | 8 | Yes |
| S-002/AC-6 | `s002_ac6_movements_already_imported_are_skipped_and_told` | WAIL | `journey.spec.ts` | 8 | Yes |
| S-002/AC-7 | `s002_ac7_ac11_equal_movements_are_compared_by_count` | WAIL | — | — | Yes |
| S-002/AC-8 | `s002_ac8_the_separator_the_date_and_the_decimals_are_those_of_the_file` and 5 more | WAIL | — | — | Yes |
| S-002/AC-9 | `s002_ac9_nothing_in_a_workbook_is_run_calculated_or_fetched` and 2 more | WAIL | — | — | Yes |
| S-002/AC-10 | `s002_ac10_the_history_tells_each_import_and_its_counts` | WAIL | `history.spec.ts` | 8 | Yes |
| S-002/AC-11 | `s002_ac7_ac11_equal_movements_are_compared_by_count` | WAIL | — | — | Yes |
| S-002/AC-12 | `s002_ac12_overlapping_files_give_each_movement_once_in_any_order` | WAIL | — | — | Yes |
| S-003/AC-1 | `s003_ac1_a_corrected_category_shows_at_once_in_the_list_and_the_totals` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-2 | `s003_ac2_the_proposal_says_what_the_rule_would_match_and_take` and 1 more | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-3 | `s003_ac3_a_confirmed_rule_takes_the_other_matching_movements` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-4 | `s003_ac4_a_later_import_arrives_in_the_category_of_the_rule` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-5 | `s003_ac5_without_confirming_only_the_one_movement_is_changed` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-6 | `s003_ac6_what_was_set_by_hand_is_not_changed_by_a_rule` | WAIL | `correction.spec.ts` | 8 | The tests that name it cover the creation of a rule. The change and the deletion: `sp010_tc1…`, which does not name it |
| S-003/AC-7 | `s003_ac7_the_older_rule_wins_over_a_longer_text` and 2 more | WAIL | — | — | Yes |
| S-003/AC-8 | `s003_ac8_a_rule_with_fewer_than_3_characters_is_not_created` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-9 | `s003_ac9_a_rule_is_proposed_for_the_direction_of_the_movement` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-10 | `s003_ac10_what_an_older_rule_keeps_is_told_and_does_not_count` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-11 | `s003_ac11_a_corrected_movement_keeps_its_category_when_the_rule_is_held_back` | WAIL | `correction.spec.ts` | 8 | Yes |
| S-003/AC-12 | `s003_ac12_a_movement_without_a_category_is_left_to_the_later_rules` and 2 more | WAIL | `correction.spec.ts` | 8 | Yes |
| S-004/AC-1 | `s004_ac1_every_category_is_listed_with_its_kind_its_mark_and_its_count` | WAIL | `categories.spec.ts` | 8 | Yes |
| S-004/AC-2 | `s004_ac2_a_category_created_is_used_like_any_other` and 1 more | WAIL | `categories.spec.ts` | 8 | Yes |
| S-004/AC-3 | `s004_ac3_a_new_name_shows_in_every_movement_rule_and_report` and 1 more | WAIL | `categories.spec.ts` | 8 | Yes |
| S-004/AC-4 | `s004_ac4_the_mark_moves_the_category_between_the_two_parts_of_spending` and 4 more | WAIL | `categories.spec.ts` | 8 | Yes |
| S-004/AC-5 | `s004_ac5_all_that_a_deleted_category_has_goes_to_the_one_chosen` and 4 more | WAIL | `categories.spec.ts` | 8 | Yes |
| S-004/AC-6 | `s004_ac6_the_uncategorized_category_keeps_its_kind_and_stays` and 2 more | WAIL | `categories.spec.ts` | 8 | Yes |
| S-004/AC-7 | `s004_ac7_every_rule_is_listed_the_oldest_first_with_what_it_decides` | WAIL | `rules.spec.ts` | 8 | Yes |
| S-004/AC-8 | `s004_ac8_a_changed_rule_gives_back_and_takes_and_says_what_is_held_back` and 4 more | WAIL | `rules.spec.ts` | 8 | Yes |
| S-004/AC-9 | `s004_ac9_what_a_deleted_rule_decided_goes_to_the_next_that_matches` and 2 more | WAIL | `rules.spec.ts` | 8 | Yes |
| S-004/AC-10 | `s004_ac10_a_rule_created_directly_is_like_one_from_a_correction` | WAIL | `rules.spec.ts` | 8 | Yes |
| S-004/AC-11 | `s004_ac11_a_new_kind_counts_everywhere_and_moves_nothing` and 3 more | WAIL | `categories.spec.ts` | 8 | Yes |
| S-005/AC-1 | `s005_ac1_accounts_of_both_types_keep_their_own_files_and_mapping` | WAIL | `accounts.spec.ts` | 8 | Yes |
| S-005/AC-2 | `s005_ac2_the_sign_is_proposed_shown_changed_and_remembered` and 1 more | WAIL | `mapping.spec.ts` | 8 | Yes |
| S-005/AC-3 | `s005_ac3_the_bill_paid_from_the_checking_account_is_an_internal_transfer` | WAIL | — | — | Yes |
| S-005/AC-4 | `s005_ac4_ac5_purchases_count_and_neither_side_of_the_bill_does` | WAIL | — | — | Yes |
| S-005/AC-5 | `s005_ac4_ac5_purchases_count_and_neither_side_of_the_bill_does` | WAIL | — | — | Yes |
| S-005/AC-6 | `s005_ac6_a_transfer_between_own_accounts_changes_no_total` | WAIL | — | — | Yes |
| S-005/AC-7 | — | — | `accounts.spec.ts` | 8 | Names it; the total shown apart is compared only in `journey.spec.ts` and in the test of AC-4 |
| S-005/AC-8 | `s005_ac8_a_refund_on_the_card_reduces_the_spending_of_its_category` | WAIL | — | — | Yes |
| S-005/AC-9 | `s005_ac9_the_list_and_the_totals_are_of_all_accounts_or_of_one` | WAIL | `accounts.spec.ts` | 8 | Yes |
| S-006/AC-1 | `s006_ac1_descriptions_that_differ_only_in_numbers_and_case_are_one_group` and 1 more | WAIL | `groups.spec.ts` | 8 | Yes |
| S-006/AC-2 | `s006_ac2_each_group_has_its_figures_and_its_category_the_largest_first` and 1 more | WAIL | `groups.spec.ts` | 8 | Yes |
| S-006/AC-3 | `s006_ac3_the_groups_are_of_the_period_the_account_and_the_direction` | WAIL | `groups.spec.ts` | 8 | Yes |
| S-006/AC-4 | `s006_ac4_the_list_of_a_group_has_its_whole_descriptions_and_its_total` | WAIL | `groups.spec.ts` | 8 | Yes |
| S-006/AC-5 | `s006_ac5_internal_transfers_are_in_no_group` | WAIL | `groups.spec.ts` | 8 | Yes |
| S-006/AC-6 | `s006_ac6_what_occurs_once_is_a_group_of_one` | WAIL | `groups.spec.ts` | 8 | Yes |
| S-006/AC-7 | `s006_ac7_a_rule_with_the_text_of_the_group_takes_all_of_it` and 1 more | WAIL | `groups.spec.ts` | 8 | Yes |
| S-007/AC-1 | `s007_ac1_the_months_with_data_are_listed_the_newest_first` | WAIL | `reports.spec.ts`, `year.spec.ts` | 8 | Yes |
| S-007/AC-2 | `s007_ac2_ac5_the_report_of_march_has_the_figures_of_the_story` | WAIL | `reports.spec.ts`, `year.spec.ts` | 8 | Yes |
| S-007/AC-3 | `s007_ac2_ac5_the_report_of_march_has_the_figures_of_the_story` | WAIL | `reports.spec.ts` | 8 | The table, yes. That the bars follow the figures no test says (finding 2); measured by QA, right |
| S-007/AC-4 | `s007_ac2_ac5_the_report_of_march_has_the_figures_of_the_story` | WAIL | `reports.spec.ts` | 8 | Yes |
| S-007/AC-5 | `s007_ac2_ac5_the_report_of_march_has_the_figures_of_the_story` | WAIL | `reports.spec.ts` | 8 | Yes |
| S-007/AC-6 | `s007_ac6_descriptions_that_differ_only_in_numbers_are_one_group` | WAIL | `reports.spec.ts` | 8 | Yes |
| S-007/AC-7 | — | — | `reports.spec.ts` | 8 | Yes |
| S-007/AC-8 | `s007_ac8_every_figure_equals_the_movements_behind_it` and 1 more | WAIL | `reports.spec.ts`, `year.spec.ts` | 8 | Yes |
| S-007/AC-9 | `s007_ac9_ac12_the_last_twelve_months_of_all_accounts_or_of_one` and 2 more | WAIL | `reports.spec.ts`, `year.spec.ts` | 8 | Yes |
| S-007/AC-10 | `s007_ac10_a_category_is_followed_with_its_changes` and 1 more | WAIL | `reports.spec.ts`, `year.spec.ts` | 8 | Yes |
| S-007/AC-11 | `s007_ac9_ac11_a_short_history_begins_with_its_first_month_and_has_no_gap` and 1 more | WAIL | `reports.spec.ts` | 8 | Yes |
| S-007/AC-12 | `s007_ac9_ac12_the_last_twelve_months_of_all_accounts_or_of_one` and 1 more | WAIL | `reports.spec.ts`, `year.spec.ts` | 8 | Yes |
| S-007/AC-13 | — | — | `every-screen.spec.ts`, `reports.spec.ts`, `year.spec.ts` | 8 | By keyboard and by the accessibility tree; **no real screen reader** |
| S-008/AC-1 | `s008_ac1_an_import_is_removed_with_its_movements_and_nothing_else` and 1 more | WAIL | `history.spec.ts` | 8 | Yes |
| S-008/AC-2 | `s008_ac2_the_same_file_enters_again_as_new` | WAIL | `history.spec.ts` | 8 | Yes |
| S-008/AC-3 | — | — | `history.spec.ts` | 8 | Yes |
| S-008/AC-4 | `sp014_everything_is_deleted_only_when_it_is_confirmed` | WAIL | `deletion.spec.ts` | 8 | Yes |
| S-008/AC-5 | `s008_ac5_ac6_after_everything_is_deleted_it_is_a_first_start_without_a_trace` and 1 more | AIL | `deletion.spec.ts` | 8 | Yes; on Windows by the screen only |
| S-008/AC-6 | `s008_ac5_ac6_after_everything_is_deleted_it_is_a_first_start_without_a_trace` | AIL | — | — | Yes, on Mac and Linux. **Not run on Windows** (finding 1) |
| S-008/AC-7 | `s008_ac7_the_folder_is_told_and_who_can_read_it` | AIL | `deletion.spec.ts` | 8 | Yes; on Windows by the screen only |
| S-008/AC-8 | `s008_ac8_an_account_goes_with_what_is_in_it_and_nothing_else` | AIL | `deletion.spec.ts` | 8 | Yes; on Windows by the screen only |

**What the reading says.** 74 criteria are proved by the tests that name them, on every machine. For the other 12 the last column says what is missing. In none of them was the product found wrong; what stays open is in "Not verified". S-007/AC-13 is met as the plan accepts it.

## 2. Opens by double click

- **Who:** infra wrote it; QA read it.
- **Command:** `gh run view 52180550106`; the logs of the three machines and of the job that offers the files; the artifacts and their digests from the API of GitHub.
- **Result:** green, and all equal.

| | Windows | Apple Mac (attempt 2) | Intel Mac |
|---|---|---|---|
| The file is the one that was built (SHA-256) | yes | yes | yes |
| Opened as a person opens it (`check-program`) | 13 passed, 0 not verified | 11 passed, 0 not verified | 11 passed, 0 not verified |
| Version in the window | 2026-12-27-b1eeca8 | the same | the same |
| Suites | all green | all green | all green |
| Measures met | 17 of 17 | 17 of 17 | 17 of 17 |

| File offered | SHA-256 of the build, of the last job and of the artifact in GitHub |
|---|---|
| `Classificador-Bancario.exe` | `87b37419b10468df90aaaf1e71865fa05eb0bb266c3f817b667bbc3a55c66c16`, the three equal |
| `Classificador-Bancario-Mac.zip` | `070f2422a4457d53c8a2ffb443e1e9bd631df4e243887258d8da4025781b2d63`, the three equal |

- **The files were not downloaded by QA.** The network of this machine refuses the host where GitHub keeps them. The equality is by the digest that GitHub gives for each file, and the version by the window of the file with that digest, opened on the three machines. The first real download is step 1 of line 8.
- The only words "not verified" in the logs are one, on each machine: the data of an earlier commit (see "Not verified").
- The page with the summary was not opened; the same lines were read in the logs that write it.
- The address in section 1 of the guide lists this run first.

**Attempt 1.** One test failed on the Apple Mac, in Chromium. The gate worked: no file with the name of the program was offered, only the two `por-testar`.

**The failure, judged.** `incomplete-months.spec.ts`, axe `scrollable-region-focusable`, one element. The explanation holds:
- `MonthColumns` gives the chart its width from a measure made after the window changes (`ResizeObserver`), and gives the keyboard a stop only when that measure says that it scrolls. Between the two the old drawing scrolls and has no stop.
- Seen here on the real program, going from 1280 to 320 px 15 times, five at each of three speeds (normal, 6 and 20 times slower): the state exists at the resize and in the frame that follows, 5 ms at most, and is gone in the next one. It never stayed. No person can meet it.
- The failure itself was not reproduced here.
- The correction (1cb9578) does not weaken the check. With a chart made to scroll for ever without a stop, the old check fails and the new one fails too. With the new one, `incomplete-months`, `every-screen` and `reports` passed twice (60 tests).

Attempt 2 has the old test, and it passed. Until 1cb9578 is on `main`, the same moment can stop a run again: that would be the test and not the program.

## 3. Journeys J1 to J6

- **Who:** the run; QA here, once with the network and once without.
- **Command:** `pnpm --dir web measured`, with `BANK_CLASSIFIER_E2E_PROGRAM`; the second time inside `unshare --net` with only the loopback raised. There `curl` could reach neither a name nor an address.
- **Result:** all met. In brackets, the time of the program and the browser alone; the rest is 5 s for each action of the person, an estimate.

| Journey | Target | Windows | Apple Mac | Intel Mac | Here | Here, no network |
|---|---|---|---|---|---|---|
| J1 first time, 14 actions | under 300 s | 71.7 s (1.7) | 71.8 s (1.8) | 73.4 s (3.4) | 71.1 s (1.1) | 71.1 s (1.1) |
| J2 every month, 6 actions | under 60 s | 30.7 s (0.7) | 31.3 s (1.3) | 31.3 s (1.3) | 30.5 s (0.5) | 30.6 s (0.6) |
| J3 the card | to the cent | 30 figures equal | 30 | 30 | 30 | 30 |
| J4 the report | to the cent | 103 equal | 103 | 103 | 103 | 103 |
| J5 tidying up | to the cent | 74 equal | 74 | 74 | 74 | 74 |
| J6 leaving | nothing left | 0 of 58 texts | 0 of 58 | 0 of 58 | 0 of 58 | 0 of 58 |

J1 and J2 also compare 16 and 12 figures. On the hosted machines "without the network" is proved by looking at the connections (line 5), and not by taking the network away.

The two readers of line 7 did them too, by the guide.

## 4. The figures

- **Who:** QA, only here, on the release build.
- **Command:** a script of QA outside the repository, on temporary data folders. It reads the files by itself, sends them to the program, and prints counts and yes or no. It shares no code with the product. The categories, the groups and the months are worked out again from the starting rules as data and from the text of the specs.
- **Result: no difference.**

| Check | Result |
|---|---|
| Rows in the five files | 45, 114, 120, 197, 67; left out by the program: 0 |
| My reading lost no row | the chain of balances is right in the four files that have one |
| Movements, each once | 465 by the balances, which the program does not use; 465 in the program; 0 missing, 0 too many |
| In another category than the starting rules give | 0 |
| Income, spending, difference, each category, transfers, each group, evolution; 12 months and everything; both accounts and each one | 1 576 figures, 0 different |
| The files in the opposite order | the same: 465 and 0 of 1 576 different |
| Asked or warned while importing | nothing |
| The five imported again | 0 added |
| Descriptions left after "delete everything" | 3 of 233, and the same 3 are in a program never used: they are texts of the starting rules |
| Descriptions in what the program wrote | 0 of 233 |

**Seen to fail.** With one cent changed in one movement of my reading: 1 movement missing and 18 figures different, in the month, the category, the group and the evolution. The same with one movement of the card.

The temporary folders were deleted, and checked to be gone. The files were read only through the API of the program, and not on the screen.

## 5. The limits

- **Who:** the run; QA here.
- **Command:** `pnpm --dir web measured`, as in line 3; `pnpm --dir web e2e`; `sh scripts/secret-scan`; two scripts of QA outside the repository.
- **Result:** every target met, axe clean, no personal data found.

| Measure (the slowest of 3 for a screen) | Target | Windows | Apple Mac | Intel Mac | Here | Here, no network |
|---|---|---|---|---|---|---|
| 5 000 rows in CSV, beside 20 000 | under 10 s | 1.58 s | 0.74 s | 1.29 s | 0.42 s | 0.44 s |
| 5 000 rows in Excel, beside 20 000 | under 10 s | 1.47 s | 0.72 s | 1.21 s | 0.32 s | 0.33 s |
| "Movimentos", 20 000 | under 2 s | 1.10 s | 0.99 s | **1.63 s** | 0.45 s | 0.59 s |
| "Relatório" | under 2 s | 0.59 s | 0.66 s | 0.92 s | 0.27 s | 0.27 s |
| "Evolução", 24 months | under 2 s | 0.60 s | 0.47 s | 0.71 s | 0.25 s | 0.25 s |
| "Evolução", 60 months | under 2 s | 0.60 s | 0.56 s | 0.92 s | 0.25 s | 0.25 s |
| "Grupos", everything | under 2 s | 0.63 s | 0.83 s | 0.99 s | 0.32 s | 0.30 s |
| Requests of the page elsewhere | none | 0 of 125 | 0 of 125 | 0 of 125 | 0 of 125 | 0 of 125 |
| Connections of the program | only 127.0.0.1 | yes, 6 looks | yes, 11 | yes, 13 | yes, 7 | yes, 7 |
| Private texts in output and log | none | 0 of 295 | 0 of 295 | 0 of 295 | 0 of 295 | 0 of 295 |

- **The checks were seen to fail.** A process that listens for other computers, one that connects elsewhere, and a text and an amount that are there, are all told (`web/measured/checks.spec.ts`). Without a network the one that connects elsewhere is skipped: nothing can.
- **Axe:** every entry of the navigation, five details, the first run and the three steps of "Importar", light and dark, 1280 and 320 px (`every-screen.spec.ts`): no violation, here and in the 8 engine runs. The one failure of attempt 1 is in line 2.
- **Personal data in the repository.** 229 descriptions, 180 pieces of them that can be a name or a shop, 53 numbers of six digits or more and 17 texts around the table were looked for in all 3 075 objects of the history, in the working folder and in the logs of the runs, without regard to case or accents, in UTF-8 and UTF-16.
  - Seen to fail: one planted of each kind was found, in both encodings.
  - Numbers: 0. Names of persons: 0. In the logs: 0.
  - Equal, and not personal: 2 descriptions and 6 pieces, all bank wording or names of companies, and 12 texts of the bank's own layout. They were classified by script, by lists of words and without being shown. One, a single word, is in no list; it is only in `pitch.md`, written before the files arrived.
- `sh scripts/secret-scan`: passed, with this report in the folder.

## 6. Nothing above low

- **Who:** QA.
- **Command:** `.develop/board/findings.txt`; the reports of the ten cycles; the tables of `plan.md`.
- **Result: met.** Of 88 findings none is open. 88, medium, came from the first reader of the guide and was open when this gate began (line 7).
- The six high ones are closed. Each medium or high of the reports was followed to its line on the board or in the plan.
- Every report of the ten cycles ends approved, passed or published.
- The low ones of cycle 10 that stay (QA 7, 8 and 9, C28, C29) are in "Accepted, low, and why". The findings of this gate are below.

## 7. The gate and the guide

- **Who:** the orchestrator (pipeline, readers); infra (guide); QA.
- **The gate:** `deploy.md` has cab5eb6, published, every step 0. The commits after it change only tests, and the guide is not committed yet. QA ran every `verify` step in a clean copy:
  - on b1eeca8: build, format, clippy, lint, types, criteria, Rust, interface, end to end, measured, gallery;
  - on 1cb9578 with the final guide and this report: interface build, coverage of Rust and of the interface (both over their limits), lint and types of the interface, end to end (148 passed), `secret-scan-test`, `workflow-test`, `secret-scan`, dependency audit. All 0.
  - **Still to do, and only after this report:** the commit with the guide, and `sh scripts/pipeline` on it, which publishes. If it fails, line 7 is open again.
- **README and guide against the program:** nothing "ainda não" or "still to come". Every name of a screen, button, list or message that the guide quotes was looked for in the texts of the program: all are there. What is not there belongs to Windows, macOS and GitHub. What README says it does, it does (lines 1 to 5); one sentence in finding 6.
- **The readers**, as the orchestrator told it; QA did not see their reports. Each was a new agent with only the guide, the program and three invented files.
  - The first did everything, with the figures of January and February equal to the files to the cent. It guessed in ten places. The worst: a category that the program itself gave wrong, where a new rule decides nothing because the older one wins (board 88).
  - The second, on the corrected guide, did everything too, figures equal again, and found eight more places. On the final guide nothing stopped it: six are solved, one only in the text, one small one stays ("Mapear" and "cabeçalho" are the words of the buttons).
- **What no reader had seen, tried by QA on the program:**
  - "A regra apanha outras lojas que estavam certas?", step by step on the screen, with two shops called CAFE… and one of them wrong twice. A text with "COMPRA" shows 0, as the guide says; the right one lists its movements; after the first save the others are without a category; after the second each shop is in its own, also in the next file imported. One surprise: finding 7.
  - The folder that others can read: opened to all by hand, it is closed again (700) by the next start.

## 8. The owner

- **Who:** only the owner.
- **Result:** waits. To be sent as it is, when lines 1 to 7 are met:

> O programa está pronto. Falta só a sua palavra. É uma vez, e leva pouco tempo:
>
> 1. **Mude para a versão nova** (2026-12-27-b1eeca8). Siga o ponto 6 do guia: feche o programa, copie os seus dados, e só depois descarregue e abra a versão nova.
> 2. **Importe os ficheiros do banco**, da conta à ordem e do cartão, até ao mesmo dia. Depois abra «Relatório» e veja um mês.
> 3. **Diga-nos o que o fez parar**, ou que nada o fez parar. Não envie extratos nem imagens com os seus movimentos.
>
> E uma pergunta: podemos apagar as cópias dos seus ficheiros do banco que nos deu para os testes? Já não são precisas. Só as apagamos se disser que sim.

**Their answer:** <!-- copied here -->

## Findings

None above low. No figure was found wrong, and nothing was lost.

| # | Severity | Destination | What |
|---|---|---|---|
| 1 | low | orchestrator (plan) | **Two criteria have no test on Windows.** The only tests that name S-001/AC-11 (no copy of the file, nothing in the log) and S-008/AC-6 (nothing left after deleting everything) are in files for Unix only. On Windows there is J6 (0 of 58 names and descriptions left) and the search in output and log (0 of 295). Not looked at there: the temporary folder, and amounts left in the data file. To be accepted in the plan |
| 2 | low | dev-frontend, "Next" | **No test would see a wrong bar** in "Relatório" (S-007/AC-3, "as a chart"): the gallery measures the room of the bar and not the bar. Measured here on invented data: right in the four tables (171,84 of 659,10 gives 26,1%) |
| 3 | low | dev-backend, dev-frontend, "Next" | **Tests that name a criterion and prove part of it:** S-001/AC-1, S-001/AC-10, S-003/AC-6 and S-005/AC-7. The rest is proved by tests with another name, or was seen by QA (table of line 1) |
| 4 | low | infra, "Next" | The connections are looked at once each second (on Windows 6 times in the whole journey): one shorter than that would not be seen. Here the run without a network closes the doubt; on Windows and Mac nothing does |
| 5 | low | orchestrator | **Records behind the facts:** the eight stories are "pending"; `state.md` names the run of d8f3ed4; SP-017 is still "in progress" |
| 6 | low | infra | `README.md` says that no description of the real files was copied here. Two are equal to texts of the repository, both only bank wording. "Nothing that says who, where or how much" would be exact |
| 7 | low | infra, "Next" | **After the last step of that recipe the program warns:** 2 movements were not changed, and to change them "altere ou elimine a regra mais antiga". Whoever follows it undoes what was just done. All is right already; one sentence in the guide would say so |

## Not verified

SP-022 Behavior 9, corrected by what was seen:
- **A real screen reader.** Keyboard and accessibility tree only; nobody heard it.
- **How long a person takes** in J1 and J2: 5 s for each action is an estimate.
- **Excel files of a real bank, any file of another bank, and real files with separate debit and credit columns.**
- **The owner's real files on Windows or on a Mac**, and, in this gate, on the screen.
- **The change from 2026-12-27-120b005 on Windows and on a Mac.** The run says it itself: "one of an earlier commit is not verified here". On Linux QA of cycle 10 proved it; it was not repeated.
- **The names of the buttons in Portuguese** of Windows and macOS; a computer with Smart App Control on; versions of macOS other than those of the runners.
- **Loss of power while writing:** only killed processes.

Added by this gate:
- On Windows: the temporary folder after an import, and amounts left after deleting everything (finding 1).
- A run without any network on Windows and on a Mac.
- Safari and Edge themselves: the engines were those of the test tool.
- Images in the history were not searched for text; security looked at those of cycle 10.
- The files for Windows and Mac were neither downloaded nor opened by QA: only the logs and the digests were read.

## Skipped or deviated

- The unit tests of the interface that name a criterion were run and not read one by one.
- The two files were not downloaded, as SP-022 asks in line 2: the network here does not allow it.
- No screenshot was added: the two that were looked at show nothing new.
- The pipeline was not run by QA: it publishes, and that is of the orchestrator.

## Only the user can do

- The three steps and the answer of line 8.

## Verdict

Lines 1 to 7 are met, with the pipeline on the closing commit as the only step after this report. Line 8 waits for the owner and does not hold the team: the state is "finished, waiting for the word of the owner". Nothing above low was found.

VERDICT: APPROVED
