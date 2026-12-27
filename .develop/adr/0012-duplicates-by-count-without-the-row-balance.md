---
id: "0012"
title: Duplicates by count, without the row balance
status: accepted
date: 2026-12-27
author: architect
---

# 0012 Duplicates by count, without the row balance

## Context

Exports of the same account overlap, so rows already imported come again. Equal rows can also be different movements. The checking-account export has the balance after each row, which tells equal rows apart; the credit card export has none ([[bank-export-formats]]).

## Decision

Duplicates are recognised **by count** only (S-002/AC-11): of *m* equal rows in a file, min(*m*, *n*) are skipped, *n* being what the account holds. The row balance is not read, not compared and **not stored**.

## Alternatives

- **Date, amount, description and balance as the identity of a row.** Exact on the files seen. Rejected: the balance depends on the order in which the bank lists the movements of a day, so a later export that orders them differently, or includes a late booking, gives other balances and every affected row would be added twice — a wrong total, without notice. It would also store the account's balance for every day, which no report needs, and a second rule would still be needed for files without the column.
- **Balance only to break ties.** Same storage, more rules, and no case in the real files where counting fails.

## Consequences

- Checked by script on four overlapping exports: each movement once in all 24 orders of import, both pairs of equal but different movements kept.
- One case stays undecidable: a file that covers a day already imported and lists only the second of two equal movements. Exports by period list whole days.
- The balance is used only by an optional test on the person's own files, to prove that no row was lost or misread.

## Amendments

**2026-12-27.** Built by SP-004 instead of SP-007, because real files that overlap are loaded as soon as SP-004 is accepted. The rule is the same.

**2026-12-27, after the review of cycle 04.** The date is part of what makes two rows equal, so the same file read by its other date column ("Data valor" in place of "Data lançamento") enters again wherever the two dates differ. The rule stays; SP-007, which remembers the column, warns when another one is chosen. *Alternatives:* store both dates and compare either — two equal purchases on near days could then be taken for one, and a movement lost is worse than a warning; refuse another column — the first choice may have been the wrong one.
