# Review — cycle 02

Scope: SP-002 version 4, tasks T-005 to T-008 and T-038 to T-040. Reviewed: the staged change in `backend/`, `web/`, `contracts/` and `scripts/`, with `.gitignore`, `.gitleaks.toml` and the lines of `config.yml` and `infra.md` that go with it. The full verification was not repeated (`verify.md`: PASSED). Targeted checks ran on a copy of the back end and of the release executable, in a temporary folder.

## Blocking

None.

## Suggestions

Numbers 1 to 3 cannot happen today, because there is only one migration. Close them **before migration 0002 is written**.

1. **`backend/app/src/platform/store.rs:90` with `migrations.rs:80` (dev-database): a later migration that rebuilds a parent table would delete the person's data without an error.** Foreign keys are on when the migrations run, and SQLite ignores `PRAGMA foreign_keys` inside a transaction, so a migration file cannot turn them off. Dropping a table then deletes its rows first, which triggers `ON DELETE CASCADE`.
   - Confirmed with SQLite on schema 0001: create `accounts_new`, copy, drop `accounts`, rename. It commits with 1 account and **0 transactions** (1 before).
   - Scenario: a spec changes a `CHECK` or a column of `accounts` or `imports`, which in SQLite usually means rebuilding the table.
   - Turn foreign keys off around the runner, run `PRAGMA foreign_key_check` before each commit, turn them on again, and test it with a rebuild.
2. **`backend/app/src/platform/migrations.rs:60` (dev-database, architect): a second start after a failed update replaces the good copy.** With several migrations pending and a later one failing, the first start keeps the original in `.before-migration`; the next start copies the half-updated store over it.
   - Confirmed with a probe test (versions 2 good, 3 broken): after start 1 the copy is the original, after start 2 it is not.
   - Scenario: the person sees the start refused and simply tries again; the only way back to the earlier version is gone. T-005 says "the copy has the state before all of them", which is true only until the next start.
   - The spec asks for one generation, so the rule is the architect's: for example, apply all pending migrations in one transaction, or keep the copy until an update completes.
3. **`backend/app/src/platform/migrations.rs:49` (architect, dev-database): an older program opens a newer store.** Confirmed: with version 2 recorded in `applied_migrations`, this executable (which knows only 1) starts normally. `infra.md` gives `scripts/pipeline <earlier commit>` as the way to roll back, so this will be met. T-005 already reports it; refusing an unknown version with its own cause is enough.
4. **`backend/app/src/platform/migrations.rs:64` and `:60` (dev-database): the cause of a failed migration is dropped.** `map_err(|_| …)` discards the reduced failure, so a full disk, a refused constraint and a wrong statement all log `migration_failed` with the number only. A copy that cannot be made logs `store_unavailable`, the same as a store that cannot be opened. `StoreFailure` already is a safe code: log it too.
5. **`backend/app/src/platform/store.rs:26` (dev-database): the owner-only permission is set only when the file is created.** Confirmed: a store with mode `0644` keeps it after a start (the journal takes the mode of the store, not checked here). Scenario: the person restores a backup with `cp` into a folder that others can read. The folder warning is logged, but Behavior 1 says the file is owner-only. Tighten the mode when opening.

## Checked, no finding

- **Domain.** `core` depends only on `time`, `thiserror` and `unicode-normalization`; no HTTP, SQL, serialization or file access in it. Ports belong to `core`, adapters to `app`. Each context reads only its own tables.
- **Starting data.** Compared by script with the table of Behavior 6: the same 171 rules, texts, directions, categories and order; the 27 categories match PRD section 9. I read every rule: merchants, bank operations and public bodies known across Portugal. No person, landlord, employer or local shop.
- **Migration and copy as they are today.** The copy is made after a crash is rolled back, before the first change, owner-only and synced. A failed migration leaves the store byte for byte the same. The store is not touched by a second start or a taken port.
- **Start, stop and requests.** The order of Behavior 1a; both session files removed on every path; the token on no captured output; a panic answered and logged without its text.
- **Tests fail when the code is wrong.** Seven faults put in one at a time, each caught: no copy; copy after the migration; transactions counted for any owner; rules counted for any owner; `secure_delete` off; health ignoring the store; the direction check of the starting data. The unchanged copy passed (59 unit, 58 business, 1 ignored).
- **Scope.** Every item of the seven tasks is there. What goes beyond is declared: the dark theme, 320 px, the gallery, extra log causes, `font-src 'self'`. The new development packages `@types/react` and `@types/react-dom` are recorded as approved.
- **Accessibility, by reading the screens and their tests.** One main heading per screen, skip link, label, hint and error linked to the field, focus moved to the field on an error and to the main region on a change of screen, roles kept in the stacked table, contrast pairs computed in a test, axe in light and dark at 1280 and 320 px, keyboard-only journey.

## For the architect

- Decide suggestions 2 and 3, and record 1 as a rule for migrations in architecture §4.2.
- ADR 0013 says `chrono` must not be in `backend/Cargo.lock`; it stays through a test dependency (known). ADR 0007 and architecture §7.4 do not have `font-src 'self'` yet (T-006).

## Not verified

- Firefox and WebKit (not installed), so S-001/AC-1 and TC-9 are proved in one engine of three. macOS and Windows. A real screen reader.
- The interface was not driven by me: QA was doing it at the same time.
- `scripts/pipeline` and `scripts/secret-scan` were reviewed by reading only; their runs are those of T-039 and `verify.md`.
- The percentages of rows categorized in SP-002: they come from real files, which I did not open.
- Changes made in the working folder after staging, such as the one in `web/e2e/first-account.spec.ts`.

## Skipped or deviated

- The full suites and the linter were not run again in the repository, as instructed.

## Only the user can do

- None.

VERDICT: APPROVED
