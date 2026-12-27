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

VERDICT: REJECTED
