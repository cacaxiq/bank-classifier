# Security — cycle 04

Date: 2026-12-27. Spec: [[SP-004-categorize-on-import-and-totals-by-category]], version 5. Earlier findings: `cycles/03/security.md` (C5, C6, C7, C9, C10); numbering continues at C11.

## Scope

Cycle: the staged diff (101 files) on top of `b5db2b2`. The product was built (release) in a private copy and run on temporary data folders and free ports. Only invented data was used; the real samples were not opened.

While this check ran, corrections to the interface arrived in the working folder, not staged (`ImportScreen`, `ColumnsStep`, `TransactionsScreen`, `SummaryPanel`, `Shell`, messages, styles, tests). They were read, and the interface was rebuilt and the browser test repeated with them as they were at 04:06 UTC. The product code of the back end did not change. Anything later is not covered.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty and **it gave no findings and proves nothing here**. Its method was applied by hand, with the role's checklist and tests on the running product.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 513 staged, 27 changed, 12 untracked, 766 files of the history |
| dependencies | `sh scripts/dependency-audit` | passed; advisories, licences and sources ok; npm (high and above) none. Known warning: `chrono`, only through the test library `axum-test` |

No manifest or lock file is in the diff: no new dependency.

## What was exercised

| Test | Result |
|---|---|
| `GET /api/transactions` and `/api/reports/summary`: no token, wrong token, token in the query | 401 |
| Foreign `Host`, another port | 403 |
| Foreign `Origin` with a valid token | 200 without any cross-origin header, as ADR 0007 decides for reads: a page of another origin has no token and could not read the answer |
| Path variants (final `/`, upper case, double `/`, encoded letter) without a token | 401 or the static page; never data |
| POST, PUT, DELETE, OPTIONS | 404 |
| Answer headers of both | policy, `nosniff`, `no-store`, `no-referrer`, `DENY`, same-origin resource policy |
| 28 invalid queries on each route: SQL in every text parameter, months, repeated and unknown names, `owner_id`, limit 0, 201, -1 and over 32 bits, invalid UTF-8 | 422 every time; the answer repeats nothing of what was sent |
| Limits | page 1 to 200, 50 by default; offset 4294967295 gives an empty page; address of 200 kB gives 414 |
| Money in without confirmation: part absent, `false`, `TRUE`, `1`, empty, `truex`, `true ` with a space, repeated, other name, in the query; zeros and unreadable rows added; `positive_is_spending` | 409 or 422 every time, and nothing stored. Only the exact `true` imports |
| The same in the interface: forced and scripted clicks, Enter on the box, box unticked and button clicked in the same instant, column changed after ticking | no import request was sent; changing a column clears the box |
| 10 hostile descriptions (HTML, script, SVG, `javascript:`, formula, direction characters, closing table tags), imported and shown in "Movimentos" with both page buttons; account named with HTML | 0 dialogs, 0 elements injected, no console message, no request to another address, no direction character outside `<bdi>` |
| Browser storage after that | only the token, in the session storage; no local storage, cache, database, cookie or service worker. Addresses carry only `limit` and `offset` |
| Logs of every run | no description, account name, file name, query value or token; standard error empty |
| Files | folder 700, store 600; session files removed at the stop |

**SQL.** Read in the code: values are always bound parameters. What `format!` joins is text of the program (`reporting/store.rs`: fixed conditions, and kinds and directions from enumerations). Every query is limited to the owner, the duplicate lookup also to the account.

**Cost.** With 20 000 transactions the list takes 0.14 s and the summary 0.06 s. See the observation for larger stores.

| Hostile import | Result |
|---|---|
| Four files of 49 999 rows into one account; the first one again | 2.0 to 2.6 s each; 1.5 s, none added |
| 5 000 rows with descriptions of almost 2 000 characters | 0.7 s |

### Screenshots

The 25 staged images were looked at, and the 12 that review and QA added meanwhile. Names say "INVENTADO" or come from the stories and the test sources ("CAFE CENTRAL", "EMPRESA X", "COMPRA 4821", "Conta à ordem CGD"). No account number, holder, token or address. The staged images have no metadata. **No personal data found.**

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C5 (low) | **closed** | `guard-commit.sh:37` now runs the project's scan. In a throw-away clone the untouched tree passed (exit 0) and the guard stopped (exit 2) an invented IBAN, staged or only untracked; a statement-shaped file, in UTF-8 and in UTF-16; and a `.csv`. `DEVELOP_HOOKS=off` turns it off by design. It depends on being run as `AGENTS.md:13` says: no git hook is installed |
| C6 (low) | **open** | `backend/core/src/importing/account.rs` unchanged. What is shown is isolated, in the new screen too. Planned in SP-015 |
| C7 (low) | **open** | `backend/app/src/platform/store.rs:28`: the opening of the store is unchanged. Planned in SP-015 |
| C9 (low) | **closed** | `.gitleaks.toml`: `condition = "AND"` with 9 exact values. In the clone, the usual 16-digit Visa test number was refused in both board pages, an allowed value was refused in another file, and the real pages pass. The exception still names both pages; they are now identical, so both need the same values |
| C10 (low) | **open** | `backend/core/src/importing/table.rs` unchanged. Planned in SP-005 (Behavior 4a, T-051) |

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C11 | low | `backend/app/src/reporting/store.rs:28` and `:73`; cause in `backend/core/src/importing/row.rs:9` | An amount may have 12 digits before the decimals, and the sums are 64-bit. When they overflow, the store refuses the sum. **Reproduced**: after two imports of 49 990 rows of `-999999999999,99`, the list and the summary answer `500 unexpected_error` at every request without an account filter, which is what the screen sends. | Someone gets the person to import two crafted files, or a broken export has such numbers. "Movimentos" then stops working for all accounts, and nothing undoes it before SP-014. No data is exposed or lost, and real amounts are far from this. | Accept at most 9 digits before the decimals, and reject the row as `amount_unreadable` above that: tens of millions of rows would then be needed. Add a test. It fits SP-005 or SP-015. | dev-backend |

### Observations, not findings

- **Cost of the list on a large store.** With 210 000 transactions, ten times the target, a page takes 2.2 to 2.9 s whatever its size, because every request counts, sums and sorts all the rows. The store has one connection, so requests wait for each other: with 8 at once the last took 22 s, and `/api/health` waited as long. The correction not yet staged asks for the list three times per visit (`readPeriod`), which multiplies this. Only the holder of the token can cause it. To be bounded before publication (architecture 7.5).
- **The interface sent `mostlyMoneyIn` as the confirmation** in the staged version (`ColumnsStep.tsx:133`). It could not be exploited, because the button is off until the box is ticked. The version in the folder sends `confirmed`, which is right; it must be staged.

## Not verified

- Personal data by comparison with the real files: they were not opened, as instructed. The judgement on the images rests on their content and on the test sources.
- Firefox and WebKit; macOS and Windows.
- Moderate and low npm advisories: the approved command reports from high up.
- Changes made to the working folder after 04:06 UTC.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record. It is older than the corrections in the folder.
- The temporary copies and data folders, all with invented data, were left under the session's scratch folder: a safety check refused one removal, and it was not tried again.

## Only the user can do

- None.

## Verdict

1 new finding: 0 critical, 0 high, 0 medium, 1 low. From earlier cycles: C5 and C9 closed; C6, C7 and C10 open, all low and planned. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
