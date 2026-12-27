# Security — cycle 06

Date: 2026-12-27. Specs: [[SP-010-manage-rules]], version 5, and [[SP-016-import-history-and-delete-an-import]], version 1. One report for both. Earlier findings: `cycles/05/security.md` (C10, C12); numbering continues at C13.

## Scope

Cycle: the staged diff (158 files). The staged files were exported to a private copy, built there (release) and run on temporary data folders and free ports. Only invented data was used; the real samples were not opened. At the end (06:49 UTC) the code in the working folder was the same as the staged code.

## Audit engine

`security-review` was invoked. It compares commits, so its diff was empty and **it gave no findings and proves nothing here**. Its method was applied by hand, with the role's checklist and tests on the running product.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan` | exit 0; 726 staged, 18 changed, 7 untracked, 1171 files of the history |
| dependencies | `sh scripts/dependency-audit` | exit 0; advisories, licences and sources ok; npm none. Known warning: `chrono` unmaintained (RUSTSEC-2026-0543), only through the test library `axum-test` |

No manifest or lock file is in the diff: no new dependency.

## What was exercised

### The routes that destroy data, and the other new ones

`DELETE /api/imports/{id}`, `DELETE` and `PATCH /api/rules/{id}`, `GET /api/imports`, `GET /api/rules`, `order` on `GET /api/transactions`.

| Test | Result |
|---|---|
| No token, wrong token, token in the query | 401 on all |
| `Host` absent, foreign, of another port, with a suffix | 403 on all |
| `Origin` absent, `null`, foreign, `https`, of another port, with a suffix, with a valid token | 403 on the three that change data |
| Preflight from another site | 403, no cross-origin header |
| Other methods, `TRACE`, an invented one, `delete` in lower case, `X-HTTP-Method-Override`, `_method` | 404 |
| `DELETE` on the whole collection | 404 |
| 14 identifiers on each `DELETE`: SQL, zero byte, invalid UTF-8, encoded path, upper case, without hyphens, 5 000 characters, `*` | 404 |
| The id of a rule on imports, and the reverse | 404 |
| 21 bodies on `PATCH`: empty, list, `null` members, repeated member, wrong types, invalid UTF-8, 9 000 nested lists, 17 kB | 422; 413 for the last |
| Other content types on `PATCH` | 415 |
| Wrong `limit`, `offset`, `order`, repeated or unknown parameter | 422 |
| `sequence`, `origin`, `owner_id`, `id`, `created_at` added to `PATCH` | ignored |

The rows of six tables had the same digest after all the refusals.

**From a real page of another site** (Chromium, a page on another local port, by both names): `fetch` with `DELETE`, with and without the token, was stopped by the preflight; `no-cors` requests and a posted form were refused. Nothing was deleted. This was not verified in cycle 05.

**Two requests at once.** Eight deletions of one import: one 200 with the right count, seven 404. Four deletions and four changes of one rule: one 200, seven 404. Five rounds of an import deleted while ten movements were corrected, a rule was created and lists were read: only 200, 201 and 404. Afterwards the integrity and foreign key checks were clean and no movement was without an assignment.

### What remains of what was deleted

| Case, with the real process | Result |
|---|---|
| 14 stores, two marked imports each, of 1 to 4 000 rows and descriptions of 10 to 1 900 characters, among others that stay, after corrections and rule changes | after the deletion, 0 occurrences of the marker (also searched in pieces), of the file names, of the import ids and of a sample of the movement ids, in any file of the folder |
| Journal | 600 while it exists, gone afterwards. Its blocks on the disk are the residual risk that the architecture accepts (7.4) |
| Process killed 0.15 to 0.8 s after the deletion began (4 runs) | the deletion was already complete and nothing was left; none of them hit the middle of a deletion |
| Import that fails or is killed, after an earlier deletion | **content stays: C13** |
| Pre-migration copy beside the store | **content stays: C14** |
| Log and standard error | `import_deleted`, `rule_changed`, `rule_deleted` carry identifiers, counts and duration. No file name, description, rule text, account name or token; standard error empty |

A rule text taken from a description of the deleted import stays. The spec says so and the dialog tells the person.

### File names

- **What is stored**: the name without folders and control characters, at most 255 characters. A path, `../`, a Windows path and 5 000 characters were reduced as expected. The name never reaches the file system.
- **Shown** (Chromium, 1280 and 320 px): 19 names, with markup, SQL, `{when}{file}`, direction and combining characters, 255 emoji, empty. All 19 deletion dialogs were opened at both widths, with the focus on "Cancelar". No element injected, no browser dialog, no direction character outside `<bdi>`, no sideways scroll, no request to another address.
- Addresses never hold a name or the search text; the browser stores only the token.

### Rule texts

Invisible characters are removed on creation; a text of only such characters is `rule_text_too_short`. This closes the observation of cycle 05. A rule of only such characters kept by an earlier version matches nothing (`backend/core/src/categorization/matching.rs:31`, read and unit tested). Hostile texts in the list, the search and the deletion dialog are shown as text. SQL uses bound parameters; the new `format!` calls join constants only.

### Cost

| Store | Result |
|---|---|
| 20 000 usual movements, `most_repeated`, first and last page | 0.06 s (`newest`: 0.07 s) |
| 20 000 descriptions of almost 2 000 characters, made of digits and letters that alternate | 0.31 to 0.42 s |
| 19 200 long descriptions with accents | 0.51 to 0.59 s |
| Eight of these at once | 4.4 s in all, other requests wait meanwhile; peak memory 496 MB |
| Delete an import of 20 000 movements | 0.17 s |
| Change and delete a rule, 20 000 usual movements | 0.24 s and 0.07 s |
| The same with 200 rules that almost match and long descriptions | change 14.5 s, deletion 7.0 s (see the observation) |

### Screenshots

The 72 staged ones, and six of QA that were there at the time, were looked at. Names are invented or come from the stories, the specs and the test sources. No account number, holder, token or address, and no metadata in the files. **No personal data found.**

## Earlier findings

| # | State | Evidence |
|---|---|---|
| C10 (low) | **open** | `backend/core/src/importing/table.rs` is not in the diff. **Reproduced again** with an invented file: the account line is taken as the header, its number is a column name and the balance a sample row. Planned in SP-005 (T-051, pending) |
| C12 (low) | **closed** | `backend/core/src/shared/text.rs:65-66` has both ranges. U+1D173 alone: 422. An existing name with U+1D173, U+1D17A or U+1BCA2: 409. Of the 79 format characters of Unicode outside the tag block and 6 other ignorable ones, the 29 still accepted are Arabic, Syriac, Kaithi and hieroglyphic signs, not on the list of the spec |

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C13 | low | `backend/app/src/platform/store.rs:109` (`connect`) | Once an import was deleted the store has free pages. A later import larger than the memory SQLite gives a connection writes to them before it commits, and undoing it does not clean them. **Reproduced** twice: an import of 14 000 rows that failed because the store could not grow (a size limit set on the process, in place of a full disk; 500, `store_unavailable`) left 1 678 800 occurrences of its marker, and one of 12 000 rows killed half-way left 1 438 800. The history shows no such import, so she cannot delete it. Another import and its deletion, and a restart, left 1 272 600. Without an earlier deletion: 0. | Whoever gets the store file, or a backup of it, reads movements the product says it does not have. The file is owner-only and holds the other movements in clear too, so little is gained; but "deletion is real" (SR-10) does not hold for it. | `cache_spill` off for the whole connection, as the migrations already do (`migrations.rs:110`); an import is at most 10 MB. In plain SQLite with the same settings this left 0 instead of 385 320. Measure the memory. A test: delete, import that fails, search the bytes. A process killed during the commit itself is not covered by this: decide whether to compact the store after such a start. | dev-backend, architect |
| C14 | low | `backend/app/src/importing/store.rs:207` (`delete`); architecture 4.2 | Deleting an import does not touch `<store>.before-migration`, which only "delete all" removes. **Reproduced** with a copy put there by hand: all 50 movements stayed in it, also after a restart. **Not reachable today**: there is only migration 1, so the product never makes the copy. It becomes real with the second migration. | After that update she deletes an import; the copy beside the store still has it, until the next update. SP-016 says "nothing about it is kept", and TC-1 speaks of every file in the folder. | Decide before the second migration: remove the copy when an import is deleted, or after some successful starts, or tell her in the dialog. Add the case to the test of TC-1. | architect, po |

### Observations, not findings

- **Rules on a hostile store.** Changing and deleting a rule cost what creating one did in cycle 05. The limit is already among the conditions before publication (architecture 7.5), which should name these two routes and `most_repeated` too.
- **A file name can be empty or invisible.** It then shows as nothing in the table and as «» in the dialog. A browser does not send such a name for a normal file; date, account and count still identify the import.
- **File names of bank exports may hold an account number.** They are kept because the history needs them (SR-9), are shown only here, and go with the import.

## Not verified

- A process killed in the middle of a deletion: the four attempts came after its end.
- Changing a rule of invisible characters left by an earlier version: read, not run.
- Personal data by comparison with the real files: they were not opened, as instructed. The new test on real samples (`sp003_real_samples.rs`) was read: it prints positions and counts only.
- Firefox and WebKit; macOS and Windows.
- Moderate and low npm advisories: the approved command reports from high up.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).
- The test suites were not run again; `verify.md` was taken as the record.
- The temporary copy and data folders, all with invented data, were left in place, as instructed: `/tmp/sec06.Z3Er4E`.

## Only the user can do

- None.

## Verdict

2 new findings: 0 critical, 0 high, 0 medium, 2 low. From earlier cycles: C12 closed; C10 open, low and planned. Nothing reaches `security.block_on: high`.

First look: approved. The verdict in force is the last line of this file.

## Second look

2026-12-27, 07:49 UTC. Only the fix of C13 and the new screenshots, as asked. The other code that changed since the first look was not reviewed again. The staged files were built (release) in a second private copy and were still the same at the end. "Before" is the executable of the first look. A full disk was simulated with a size limit on the process.

### C13: closed

| Case, always after a deletion | Before | Now |
|---|---|---|
| Import whose commit fails, at six points from the first page to 8 MB | 1 678 800 markers (one point) | 500; 0 markers; the store has its earlier size |
| Import killed at ten moments | 1 438 800 markers | four killed before the end of the commit: 0 markers, not in the history. Six after it: the import is there, whole, and its deletion leaves 0 |
| Deletion whose commit fails | not tested | 500; the import stays in the history; deleting it again leaves 0 |

The store had no free pages after any of them, and its integrity check was clean.

### The rewrite at the first start

Done on a store of the earlier version with 1 617 960 markers in its free pages.

| Case | Result |
|---|---|
| Complete, with umask 0 and the store at 666 | 0 markers; same rows; 27 MB became 11 MB; store and journal 600; no other file in the data or temporary folder, nor among the open files; the journal is gone afterwards |
| Killed while the journal exists (5 moments) | store and journal 600; the next start undoes it, rewrites again and leaves 0 markers, the same rows and no journal |
| Killed after the journal is gone (4 moments) | same rows; two of them kept 1 227 360 markers, also after the next start: **C15** |
| The store cannot be written (2 size limits) | warning `store_unavailable`, the product starts, store unchanged; the next start that can write cleans it. Until then C13 is still there |
| Second start | no rewrite |

### Memory

| Case | Before | Now |
|---|---|---|
| Import of 49 900 rows, 9.9 MB | 69 MB | 122 MB |
| Import of 4 900 rows with 1 990 letters, 9.9 MB | 51 MB | 75 MB |
| Import of 49 900 rows with accents, 9.3 MB | 65 MB | 114 MB |
| Rewrite of a store of 293 MB | - | 599 MB, 1.4 s, once |

Acceptable. The rewrite needs about twice the size of the store in memory; 293 MB is far beyond the use expected.

### New finding

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C15 | low | `backend/app/src/platform/store.rs:138` (`keep_no_free_pages`) | **Comes with this fix.** With `auto_vacuum` SQLite cuts the file after it removes the journal, and does not overwrite what it cuts. A process killed between the two leaves the deleted movements after the end of the store. **Reproduced**: 12 of 12 deletions killed at that moment left about 1 435 000 markers; before the fix, 0 of 12. The window is 5.6 ms for 12 000 movements and 0.5 ms for 30. A restart and a small write did not remove them; a later deletion did. The rewrite has the same window. | As in C13: who gets the store file or a backup reads movements that the product says it deleted. It needs a stop in those milliseconds, and the file is owner-only. | At each start, once SQLite has read the store (so that a journal is already undone), cut the file at `page_count` x `page_size` when it is longer, and sync it. Tried by hand on a store left like that: 0 markers, same rows, integrity clean, the product starts. Add a test with bytes after the end. | dev-backend |

C14 stays open, low and not reachable today. C10 stays open, planned.

### Screenshots

The 53 files written since the first look were looked at (102 in the folder). Same invented names as before, and "CONTINENTE BRAGA" as a rule text. No account number, holder, token or address, and no metadata. **No personal data found.**

### Not verified

- Loss of power: only a killed process was tested. The cut of the file is not synced by SQLite.
- macOS and Windows.

### Skipped or deviated

- The verdict line of the first look was replaced by a sentence, so that the file has only one. Nothing else above was changed.
- The test suites were not run again.

### Only the user can do

- None.

### Verdict of the second look

C13 closed. Open: C10, C14 and C15, all low. Nothing reaches `security.block_on: high`.

VERDICT: APPROVED
