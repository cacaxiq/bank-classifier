# Security — cycle 05

Date: 2026-12-27. Specs: [[SP-006-correct-a-category-and-teach-a-rule]], version 5, and [[SP-015-safe-updates-explained-refusals-and-home-screen]], version 3. One report for both. Earlier findings: `cycles/04/security.md` (C6, C7, C10, C11); numbering continues at C12.

## Scope

Cycle: the staged diff (114 files). The staged files were exported to a private copy, built there (release) and run on temporary data folders and free ports. Only invented data was used; the real samples were not opened. At the end (05:10 UTC) the code in the working folder was the same as the staged code.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty and **it gave no findings and proves nothing here**. Its method was applied by hand, with the role's checklist and tests on the running product.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 593 staged, 19 changed, 954 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; advisories, licences and sources ok; npm none. Known warning: `chrono`, only through the test library `axum-test` |

No manifest or lock file is in the diff: no new dependency.

## What was exercised

### The three new routes

`PUT /api/transactions/{id}/category`, `POST /api/rules`, `POST /api/rules/preview`.

| Test, on each route | Result |
|---|---|
| No token, wrong token, token in the query | 401 |
| `Host` foreign, of another port, or with a suffix | 403 |
| `Origin` absent, `null`, foreign, `https`, of another port | 403, with a valid token too |
| Cross-site preflight | 403, no cross-origin header |
| Content type absent, `text/plain`, form, multipart | 415 |
| Body of 17 kB | 413 |
| Other methods, `TRACE` and an invented one included | 404 |
| 11 bodies: empty, wrong types, repeated field, invalid UTF-8, 9 000 nested lists | 422 |
| Transaction id: SQL, encoded path, zero byte, invalid UTF-8, unknown, upper case | 404 |
| Unknown category | 404 on the correction, 422 on the rule |
| `owner_id`, `sequence`, `origin` and `id` added to a rule | ignored: the rule is `own`, with the next sequence and a new id |

The rows of five tables had the same digest after all the refusals and after the previews.

### Rule text as input

- **SQL**: values are bound parameters; the new `format!` joins only a constant list of columns. Every search is limited to the owner.
- **Wildcards**: matching uses `instr` and `contains`. `%%%`, `___`, `.*.` and `[A-Z]` match nothing; `100%` and `ALGODAO_X` match only themselves.
- **Limits**: under 3 characters `rule_text_too_short`; 101 characters and control characters `validation_failed`.
- **Display** (Chromium): 8 hostile descriptions and 4 hostile rule texts, through the category control, the dialog, the preview and the held-back message, and 2 hostile values in the address. No dialog, no element injected, no request to another address, no direction character outside `<bdi>`; `{category}` as a rule text is not filled in. Only the token is in the browser's storage. The rule field has `autocomplete="off"`. Addresses carry only identifiers, `limit` and `offset`.

| Cost | Result |
|---|---|
| 20 000 usual movements, rule that matches almost all | preview 0.05 s; creation 0.04 s |
| 20 000 descriptions of almost 2 000 characters, text made to be slow to find | correction 0.15 s; preview 0.13 to 0.25 s |
| The same, with 200 more rules that almost match | creation 13.5 s (see the observation) |

### The store

| Case, with the real process | Result |
|---|---|
| Update that fails (300 invented movements) | `migration_failed`; the store is byte for byte the same; its copy is equal and 600; no journal or other file left |
| Store of a newer program | refused, unchanged, no copy made |
| Copy that cannot be made, or is cut at a size limit | `migration_copy_failed`; no partial copy left. An older copy that was there is gone; the store is whole |
| Store 666, copy 644, journal 644 | all 600 after the start |
| Copy of a store in WAL mode put back, all 644 | read correctly; its two extra files are gone after the start; store 600 |

`temp_store` is in memory, and `cache_spill` is off during an update, so that an undone update leaves nothing in free pages.

### Log and terminal

- Eight refusals, captured and in a terminal. Captured: only the log line, with codes. No account name, description, library message or path in any log line.
- The folder path is shown in the terminal only for `store_unavailable`, `migration_copy_failed` and `data_folder_unavailable`, as the spec says, and never in the log.
- `already_running` still shows the address with the token, only in a terminal and only when the folder is closed to others: earlier behavior, which the spec keeps.
- `category_corrected` and `rule_created` carry identifiers, counts and duration. No description, rule text, name, file name or token in the logs; standard error empty.

### Screenshots

All 34 were looked at. Names say "INVENTADO" or come from the stories and test sources. No account number, holder, token or address, and no metadata in the files. **No personal data found.**

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C6 (low) | **closed as specified**; the rest is C12 | U+200B alone gives 422; U+202E is removed; a line break becomes a space; an existing name followed by U+200B gives 409 |
| C7 (low) | **closed** | `backend/app/src/platform/store.rs`, `keep_for_the_owner`: runs before SQLite opens the file; tested above |
| C10 (low) | **open** | Outside this cycle. Planned in SP-005 (T-051) |
| C11 (low) | **closed** | `backend/core/src/importing/row.rs:11`: 10 digits are left out as `amount_unreadable`. Two files of 49 990 rows of `-999.999.999,99`: list and summary answer 200, with the exact sum. Larger amounts already stored stay, as the spec says |

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C12 | low | `backend/core/src/shared/text.rs:40` | The list of invisible characters, which is the one of SP-015 Behavior 4, lacks U+1BCA0 to U+1BCA3 and U+1D173 to U+1D17A. **Reproduced**: U+1D173 alone is accepted as a name (201), and an existing name followed by it is a second account (201, not 409). | Somebody gets the person to paste such a name: two accounts look the same, or one has no visible name, and a statement can go into the wrong one. Very unlikely by accident; nothing is exposed. | Add both ranges to the list in the spec and in `is_invisible`, with a test. It fits SP-008, which will clean category names with the same function. | po, dev-backend |

### Observations, not findings

- **Rule texts are not cleaned.** `backend/core/src/categorization/rule_text.rs:36` refuses control characters only, so three U+200B make a valid rule, and a proposal can carry a hidden character from a description. What is shown is isolated and only the holder of the token can create it; the rule just matches less than it seems to. To be decided in SP-010, where rules are listed and edited.
- **Rule creation on a hostile store.** The 13.5 s above need both crafted files and 200 rules made to almost match. The store has one connection, so other requests wait meanwhile. Rules have no maximum number. Add it to the limits before publication (architecture 7.5).

## Not verified

- A cross-site request from a real page: Chromium stopped the three attempts before they reached the product (no refusal in its log). The server's own refusal was proved with direct requests.
- An update that fails half-way through a large rewrite, in the real process: the product has only migration 1. The code was read; the runner's own tests were taken from `verify.md`.
- Personal data by comparison with the real files: they were not opened, as instructed.
- Firefox and WebKit; macOS and Windows.
- Moderate and low npm advisories: the approved command reports from high up.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- The temporary copy and data folders, all with invented data, were left in place, as instructed.

## Only the user can do

- None.

## Verdict

1 new finding: 0 critical, 0 high, 0 medium, 1 low. From earlier cycles: C6, C7 and C11 closed; C10 open, low and planned. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
