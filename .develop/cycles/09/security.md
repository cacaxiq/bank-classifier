# Security — cycle 09

Date: 2026-12-27. Specs: [[SP-020-months-that-look-complete]], version 2, [[SP-008-manage-categories]], version 9, [[SP-014-delete-an-import-an-account-or-all-data]], version 10. One report for the three. Earlier findings: `cycles/08/security.md`; numbering continues at C23.

## Scope

Cycle: the staged diff (165 files). The staged files were exported to a private copy, built there (release) and run on temporary data folders and a temporary home, with invented data only. The real samples and the default data folder were not opened. At 15:15 UTC the staged diff was still the one tested. Changes made meanwhile in the working folder and not staged (`AccountsScreen.tsx`, `FirstRunScreen.tsx`, `HomeScreen.tsx` and tests) were not reviewed.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty: **it gave no findings and proves nothing here**. Its method and the checklist of the role were applied by hand, without its sub-tasks.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 966 staged, 4 changed, 2 untracked, 1953 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; advisories, licences and sources ok; npm none |

No manifest or lock file is in the diff: no new dependency.

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C23 | high | `backend/app/src/platform/store.rs:185` (`check_with_its_journal`) | A journal left by a killed process is taken as belonging to the store whenever the result passes `quick_check`. An earlier backup of the same store often passes, and the pages of the later store are then written over it, with no warning. Same defect as finding 1 of `review.md` (board 68), reproduced here independently with other tests. | No attacker is needed. **Reproduced**: (a) killed while deleting an account, one page damaged, start refused; only the store file replaced by a backup, as the text of `store_damaged` says: it starts, and the backup is overwritten, with 200 movements that were not in it. (b) "Delete everything" killed while the store is rewritten, then a backup of 600 movements put back: it starts with **no account and no movement**, and the file of the backup is empty. If she moved her only backup there, everything is lost. | Undo a journal only when it is proven to be of this store (the review proposes the change counter of the first page), otherwise set it aside. Tests with an earlier backup of the **same** store, for a kill during each deletion and during the rewriting. | dev-database |
| C24 | medium | `backend/app/src/platform/store.rs:158` (`create`) | With a journal and no store, the new store receives the old journal. Same as finding 2 of the review (board 69), reproduced. | Killed during an import, store file taken away: every start is refused with `store_damaged`, and the "new" store holds descriptions of the one she removed (6 in the test). She cannot get out without deleting the journal by hand. | Remove the journal before the new store takes its name; test with the real process. | dev-database |
| C25 | low | `backend/app/src/platform/files.rs:64` (`make_owner_only`), called by `keep_for_the_owner` | It follows links. Earlier than this cycle, but Behavior 7 now takes back a folder that was open to others, and says that what they left there is not looked for. | While the folder is open, another account leaves a link named `bank-classifier.sqlite.before-migration` or `-journal` to a file of hers. **Reproduced**: at the next start that file went from 755 to 600. Its content is not read or changed. With the `-journal` link the start is also refused. | Do not change permissions through a link for the copy and the journal (`symlink_metadata`, regular files only). | dev-backend |

### Observations, not findings

- **Pages left open.** After "delete everything" in one page, the other open pages still show movements, accounts and rules until they are loaded again (254 occurrences in "Movimentos"). Their next request finds nothing. A sentence in "Definições" asking to close them would be enough.
- **A damaged journal beside a half-written store.** 40 of 40 copies with one bit changed or cut short were accepted; many kept part of the change that was being undone. It is how SQLite treats a journal, and it takes two faults at once. `quick_check` also does not compare the indexes with the tables.
- **The guide** is not in the diff (T-084). It must say to put back the whole folder, not one file, until C23 is closed.
- **The folder's path** holds the name of the computer's account. It goes only to who holds the token and is not in the log; a picture of "Definições" shows it.

## What was exercised

### Who can ask for a deletion

`POST /api/data/deletion`, `DELETE /api/accounts/{id}`, `DELETE`, `PATCH` and `POST` on categories, `GET /api/settings/storage`:

| Test | Result |
|---|---|
| No token, wrong token, another scheme, token in the query | 401 |
| `Host` foreign, without port, with a suffix, of another port | 403 |
| `Origin` absent, `null`, foreign, `https`, of another port, with a suffix, with a valid token | 403 on the five that change data |
| 8 other methods and `X-HTTP-Method-Override` | 404 |
| 20 bodies on the deletion (`false`, `"true"`, `1`, repeated or extra member, 9 000 nested lists) | 422; 413 over 16 kB |
| Other content types | 415 |
| 12 identifiers on the account (SQL, zero byte, path, `*`, that of a category) | 404 |

The store had the same content after all of them. From a real page of another site in Chromium: `fetch` with and without the token, `no-cors`, `sendBeacon` and a posted form deleted nothing; the page cannot be put in a frame.

**At the same time.** Six deletions of one account: one 200, five 404. Eight rounds of two "delete everything" with two imports, a deletion of the account, readings and a new category: only 200, 201, 204 and 404. Integrity, foreign keys and assignments clean.

**The word.** `eliminar`, with a space, cut short, and with a Cyrillic letter: the button stays disabled. Enter in the field deletes nothing.

### What is left

| Place | After "delete everything" |
|---|---|
| Store, journal, copy and `.partial` | 0 markers of account, file, description, category and rule; the copy and the journal are gone |
| The two logs of a window, and the captured output | 0 markers, no token, no folder; events, identifiers and counts |
| Session files | hold only the address, token and version; removed at the stop |
| Browser profile on disk | 0 markers, no token found, no folder; session storage has the token only, local storage and cookies empty |

After deleting one account, only the texts of rules stay, as the dialog says. If the copy cannot be removed: 500 and nothing deleted. With the store unable to grow: 500, nothing deleted, and the next attempt leaves 0.

**Killed at a chosen system call** (`strace`): 27 points of "delete everything", all of which killed it, and 18 of an account, of which 15 did. After the next start the data was whole or gone, never half; when gone, 0 markers. The copy may already be gone when the data is not (version 10 of the spec). This holds when the store is not exchanged meanwhile: see C23.

### A damaged or crafted store

216 stores: each of the 109 pages with random bytes, 44 of them also with zeros, single bits changed, header bytes, 11 lengths, a text file.

- 182 refused, code 2, **byte for byte the same**, with the earlier copy untouched. 34 started: 29 unchanged and answering, 3 unchanged with a 500 on one route, 2 changed as designed (bytes after the end cut; the rewriting setting).
- No panic, and no content, path or SQL in an answer or in the log. In a window: the text of Behavior 6, the folder and the code.
- A pipe or a folder in place of the store: refused. A journal that names another file for SQLite to delete: that file stayed.
- The store as a link: followed, and "delete everything" cleans the file it leads to. Links in place of the session files and the log are replaced, and what they lead to is not touched. The exception is C25.

### The data folder

Default folder at 755, 777, 1777, 750, 770 and 2775: 700 afterwards, parents, subfolders and other files unchanged. 711, 700 and 500 stay. A link, a chosen folder, and the default path given by the setting stay as they were; the warning is given for the first two (the third was checked only for its permissions).

### Categories

60 characters accepted, 61 refused. Invisible and direction characters are removed; empty, only accents or only invisible: 422. Case, accents, decomposed letters and variation selectors: 409. Cyrillic and full-width look-alikes are accepted as other names: only the person writes them, so not a finding. The system category keeps its kind and is not deleted. A category or account of a second owner, written by hand: 404 or 422, and "delete everything" left it alone.

HTML, `{count} {name}` and direction characters in names of categories, accounts, descriptions and rules, in seven screens and in the dialogs: all as text. No element, dialog, outside request or policy violation. The new events carry identifiers and counts only.

### Screenshots

The 8 images are of the gallery: the values checked are in `web/gallery/` (`1 388`, `1 036`, `2026-01-24`), and the path is `/Users/pessoa-inventada`. Brands are real, movements invented. No account number, holder, token or metadata. **No personal data found.**

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C10 (low) | **open**, planned in SP-005 (T-051) | `backend/core/src/importing/table.rs` is not in the diff. One invented file with usual headers was read well; the failing case was not repeated |
| C14 (low) | **closed**, also for an account and for everything | The copy goes first; nothing is deleted when it cannot |
| C15 (low) | **closed** still | Killed before the cut in both deletions: 0 markers of what was deleted after the next start |
| C22 (low) | **closed** | Dates of year 1 and 9999 are left out (2 rejected, 1 added); one month in "Evolução" |
| Board 57 (low) | **closed** on Linux | The data folder, above. Not tested on a Mac |
| Board 16 (medium) | open, not of this cycle | Not tested again |

## Not verified

- Windows and macOS, Firefox and WebKit. Loss of power: only a killed process was tested.
- An access list (ACL) on the folder, which the check of permissions does not see.
- Another real account of the computer: the links were made by the same account.
- Personal data by comparison with the real files: they were not opened, as instructed.
- The fix proposed for C23.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- `review.md` appeared during this audit and was read; C23 and C24 were then reproduced with tests of this audit.
- The copy, profiles and data folders, all invented, stay in `/tmp/sec09.yBzCCf`. The programs started here were stopped.

## Only the user can do

- None.

## Verdict

3 new findings: 1 high (C23), 1 medium (C24), 1 low (C25). C23 reaches `security.block_on: high`. Who can ask for a deletion, and what a completed one leaves, are right.

First look: rejected. The verdict in force is the last line of this file.

## Second look

2026-12-27, 16:26 UTC. Only what was asked: C23, C24, C25, the rule for the journal, the texts, the other open windows and the new images. The staged files were built (release) in a second private copy and were still the same at the end. The other changes since the first look (rules that move with a category, the rule for an account behind) were **not** reviewed here. Secret scan and dependency audit repeated: exit 0; no manifest or lock file in the diff.

### The three findings

| # | State | Evidence |
|---|---|---|
| C23 | **closed**, but for a store that is a link (C26) | 81 journals from processes killed at chosen system calls, in the deletion of everything, of an account, an import and a new category. With an **earlier backup of the same store** put back: 81 of 81 open with the content of the backup. With their own store: 81 of 81 whole, before or after the change, never between. 31 more, killed during the start or the rewriting: the same |
| C24 | **closed** | The same 81 journals without a store: all start empty, 0 markers in the folder |
| C25 | **closed** | Links in place of the journal, the copy, the `.partial` and the store: what they lead to keeps 755 and its content |

### The rule: whose journal it is

- **An old one passing as proven**: not obtained. It needs the same run (30 random bits, new at each start) and the same count of changes, and in one run that is the same state.
- **A crafted one**: who can write a journal with the right run can already write the store, so it gives nothing new. A journal that names one more file is refused.
- **A true one thrown away with data in it**: not obtained with the store in its place. What was removed as not needed had never been used, or was of another store. Two cases remain by design: a store without a run and with another count, and a store **taken away alone**, whose journal goes at the next start. If that store was half written, it can then not be finished. The texts ask for the whole folder.
- **Altered**: cut short 20 times, and 8 of 11 odd forms (no records, impossible sizes, text): `journal_uncertain`, both files byte for byte the same. Empty or only zeros: removed, the store opens. With "up to the end" as the number of records, a form SQLite uses: undone, rightly. Of 20 with one bit changed, all 20 passed: SQLite's sum looks at one byte in 200, so "every record intact" in the spec promises more than it can. Observation, not a finding: it takes a kill and a damaged disk at once.
- **A damaged store with its true journal**: refused, both the same.
- **What stays of a foreign one**: nothing in the folder; the trial copy goes too. Its blocks on the disk are the residual risk already accepted (architecture 7.4). It is removed only after the store is found whole.

### Texts

`journal_uncertain` and `store_damaged` show the text, the folder and the code; the log has the code only, and `journal_not_needed` as a warning. No content. The advice was followed: a journal left by the build of the first look, which marks no run, is refused; that build finishes it; the new one then opens with everything. Changing the whole folder is the right advice.

For T-084: the guide says never to go back to an earlier version, and `journal_uncertain` asks for it once. The two must agree.

### Other open windows

After "delete everything" in one page, six others stay as they were until touched. With one click that asks something of the program, "Evolução", "Relatório" and "Contas" go to the first run, and "Regras" and "Histórico" to an empty list: 0 markers. A page where nobody does anything, or where only the link of the same screen is pressed, still shows the old data (254 occurrences in "Movimentos") until it is loaded again. Observation, as before. Profile on disk: 0 markers. HTML in names, the page of another site and the word to type: as in the first look.

### New finding

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C26 | low | `backend/app/src/platform/store.rs:32` (`open`), `settle_the_journal` | When `bank-classifier.sqlite` itself is a link, SQLite keeps the journal beside the real file, and the program looks for it beside the link. The check does not happen, and C23 is still there. **Reproduced**: killed while deleting an account, a backup of 900 movements put in place of the real file: it opens with 200 more, without a warning. | Only for who linked the store file by hand, which nothing in the product suggests. A folder that is a link is a different case, where the names agree. | Resolve the link once, before the journal, the copy and the permissions are looked for; or refuse a store that is a link. | dev-database |

### Images

Two changed and three new (`qa-*.png`), looked at one by one. The changed ones are of the gallery, with a new sentence. Those of QA have round, invented values and "Cartão inventado", and `qa.md` says how they were made. No account number, holder, token or metadata. **No personal data found.**

### Not verified

- Loss of power, Windows, macOS, Firefox and WebKit.
- The published program of cycle 08 as "the earlier version": the build of the first look took its place.
- The 6 000 forced stops the spec speaks of: not repeated; the tests here are others.

### Skipped or deviated

- `security-review` was not invoked again: it does not see staged work.
- The verdict line of the first look was replaced by a sentence, so that the file has only one.
- Temporary data, all invented, stays in `/tmp/sec09.yBzCCf`. The programs started here were stopped.

### Only the user can do

- None.

### Verdict of the second look

C23, C24 and C25 closed. Open: C26 (new) and C10 (planned in SP-005), both low. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
