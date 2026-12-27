---
id: "0003"
title: Embedded relational store in one file; money as integer cents
status: accepted
date: 2026-12-26
author: architect
---

# 0003 Embedded relational store, money in cents

## Context

One person, at most tens of thousands of transactions, offline, data in one place the person is shown and can delete (SR-3, SR-10). Totals must equal the bank's lines to the cent ([[prd]] §6). Publication later must stay possible.

## Decision

- The store is SQLite: one file in the per-user data folder, reached only through repository ports owned by the application layer. Plain SQL, no ORM; numbered forward-only migration scripts applied at start-up.
- Money is an integer number of cents everywhere: file parser, domain (`Money`), store, API (`*_cents`), interface. Formatting to `1 234,56 €` happens only at the screen.
- Deleted content is overwritten in the store (`secure_delete`), and the file is compacted after "delete all". Rollback-journal mode rather than write-ahead logging: one user, and no second file holding recent data.

## Alternatives

- **PostgreSQL from the start.** Ready for publication. Rejected: a database server to install and run on a personal computer, for one user.
- **A JSON file.** Nothing to learn. Rejected: every report would load and scan everything in application code, and atomic imports and deletions would have to be hand-made.
- **An ORM and migration framework to make the later move to a server database free.** Rejected for now: an abstraction for a move that is a separate, undecided project. The ports give the seam; the adapters would be rewritten.
- **Decimal numbers for money.** Correct, but every layer (store, JSON, browser) must handle them consistently; integers cannot go wrong.

## Consequences

- No installation beyond the application; backup is copying one file.
- Moving to a server database on publication means rewriting the store adapters (SQL), not the domain or the use cases.
- Data at rest is not encrypted (accepted in [[prd]] §7; pitch suggestion 5).

## Amendments

**2026-12-26 — after the design audit ([[design]], findings 5 and 8).**

- Before a pending migration is applied to a store that already exists, the store file is copied beside it (`<store>.before-migration`, owner-only, one generation, removed by "delete all"). A failed migration leaves the store untouched and the process does not start.
- The store file, its rollback journal and the pre-migration copy are created with owner-only permissions on every system that has them; a storage folder readable by other accounts is reported at start-up and in the settings screen.
- `secure_delete` and the rollback journal, already decided above, are now also stated in [[architecture]] §4.2.

**2026-12-27 — review of cycle 02, suggestions 1 to 5** ([[architecture]] §4.2; built by SP-015, before any second migration exists).

- All pending migrations are applied in **one** transaction, so the store is either as it was or completely updated. A repeated start after a failure therefore copies the same original again; with one transaction per migration it copied a half-updated store over the good copy. *Alternative:* keep the first copy until an update completes — needs a mark that says which copy is good, and leaves a half-updated store that no version was tested with.
- A program refuses a store that records a migration it does not know. *Alternative:* open it and hope that the change was compatible — refused, because the older program could write rows that the newer one cannot read. Going back to an earlier version means putting the pre-migration copy back.
- Foreign keys are off while migrations run and checked before the commit: with them on, rebuilding a parent table deletes its dependents without an error.
- The store file and the copy are made owner-only at every opening, not only when created.
