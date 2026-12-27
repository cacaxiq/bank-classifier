---
id: SP-018
title: Corrections before daily use
type: fix
status: in progress
order: 10
wave: 7
depends_on: [SP-010, SP-016]
story:
owners: [dev-frontend, dev-database]
priority: 1
estimate: S
change: C-012
version: 1
external:
date: 2026-12-27
---

# SP-018 Corrections before daily use

## Goal

Going through the list while correcting it always goes forward, and what is deleted is gone from every file of the data folder.

## Scope

Included: open findings 34, 39, 40 and 41 of the board, review 5 and 6, security C14 and C15, QA 6 and 7 of the second look of cycle 06.

Not included: what a wrong rule changed later leaves behind (SP-008); the check of a damaged store (SP-014).

## Behavior

**1. "Seguinte" goes to what she has not seen.** It replaces, for changes made in this window, the return to the first page of SP-010 (version 6, first point). Other lists do not change.
- The screen remembers which movements it has shown since the list last started. The list starts again when the category, the account filter (SP-011) or the order changes.
- From her first change on (a correction, a rule, an undo, a movement given back), "Seguinte" opens the page that begins at the **first movement of the current list that was not shown yet**. That place need not be a multiple of 50. Everything before it was shown, so nothing is skipped; going back happens only when something unseen really is behind.
- When that place is before the beginning of the page shown, the message that gives the reason appears, as today. Otherwise there is no message.
- When every movement was shown, "Seguinte" goes on as in a list that did not change.
- "Anterior" goes back 50 from the place shown, never before the first, without a message.
- The rows of the page shown stay in their places while she corrects them, as today.
- "Página N de M" counts the pages from the place shown: N is `ceil(offset / 50) + 1` and M is `ceil(offset / 50) + ceil((total − offset) / 50)`. In a list that did not change it says what it says today.
- Finding the place reads at most 1 000 movements, 200 at a time, as today. In a longer list the behavior of today stays: the first page, with the reason, when something could be missed.

**2. A change by somebody else** (the total differs and she changed nothing since the page was read) still starts the list again at the first page, with "A lista mudou entretanto…" (SP-016 Behavior 5). That sentence is never shown when she changed something since the page shown was read, also when a rule is accepted before the page arrives.

**3. Another order or category.** While the page shown is not of the order, category or account asked for (its reading is late, or failed), "Seguinte" and "Anterior" read the first page of what was asked.

**4. Nothing past the end of the store** (C15). At each start, holding the lock, once SQLite has read the store, so that a journal left behind is already undone, and before anything else is done with it: when the file is longer than `page_count` × `page_size`, it is cut at that size and synchronized. A failure is the warning `store_unavailable` in the log, and the start goes on. A whole store is not written.

**5. The copy made before a migration** (C14). Deleting an import first removes `bank-classifier.sqlite.before-migration` and its `.partial`, when they exist, and then deletes. When the copy cannot be removed, nothing is deleted and the answer is the generic failure. The other order would leave, after a failure, a copy of what the product says it does not have. From then on that update cannot be undone with the copy, which would bring the deleted import back. Every later deletion of a person's data (SP-014) follows the same rule.

## Acceptance criteria

- **SP-018/TC-1** — Given five pages of uncategorized movements, the most repeated first, When she corrects one movement on each page, declines the rule and presses "Seguinte", Then she goes forward five times, with no message, and every movement was shown.
- **SP-018/TC-2** — Given at least 3 000 random walks over the module, in both orders, with corrections, rules, undoing, "Seguinte", "Anterior" and readings that are late or fail, Then at the end of each every movement still in the list was shown, and she was taken back only when an unseen movement was behind the page shown.
- **SP-018/TC-3** — Given a list by date and a rule accepted on page 3 that takes only movements already seen, When she presses "Seguinte", Then no page is shown again from its beginning and there is no message.
- **SP-018/TC-4** — Given "Mais recentes primeiro" just chosen and its reading late or failed, When she presses "Seguinte", Then the first page of that order is shown.
- **SP-018/TC-5** — Given a rule accepted before the page has been read again, Then the message never says that the list changed elsewhere; given an import deleted in another window, it does.
- **SP-018/TC-6** — Given a store with bytes of deleted movements after its end, with and without a journal left behind, When the program starts, Then they are in no file of the folder, every row is the same and `integrity_check` is clean; a store without them has the same bytes after the start.
- **SP-018/TC-7** — Given a copy made before a migration, When an import is deleted, Then the descriptions of the import are in no file of the folder; When the copy cannot be removed, Then the import and the copy stay and the answer is a failure.

## Contracts and data

- No change to the HTTP contract, no migration, no dependency.

## Tasks

At the same time: [[T-070-nothing-left-after-a-deletion]] — dev-database · [[T-071-next-page-goes-to-what-was-not-seen]] — dev-frontend

## Tests

- Unit: the module of the walk (TC-1 to TC-5); the position "Página N de M".
- Business, real process: TC-6, TC-7; also a program killed during a deletion, then started again (proposed by QA).
- UI, three engines: TC-1 and TC-4 on the real program; double click on each destructive button sends one request (proposed by QA).
- Accessibility: the message is announced; the focus after "Seguinte" stays as today.

## Depends on

- SP-010 and SP-016: the list, the orders and the deletion it corrects.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New, from the reports of cycle 06. SP-010 and SP-016 are accepted and stay as they were written. QA proposed going to the next page after a correction without a rule; it is not safe, because rows of page 2 can pass to page 1 (review, finding 1a), so the next page begins at the first movement not shown. Change record: to be opened by the orchestrator.
