---
id: "0020"
title: An account that stops is told from the movements, not declared by the person
status: accepted — decided by the team under the autonomy grant of 2026-12-27
date: 2026-12-27
author: architect
---

# 0020 An account that stops is told from the movements, not declared by the person

## Context

When the card statement ends before that of the checking account, the last months have less spending than there was. The product knows the date of the last movement of each account, but not up to which date the bank was asked: an account without movements and a statement not imported look the same. And a card that was given up must not leave its mark on every month for ever.

## Decision

1. An account is behind when it stopped 7 days or more before the others and there is a sign that it is still used.
2. The sign is time, up to 90 days, and for a card also a bill paid later without its other side. The bill in the checking account is the proof that the card was used.
3. It is calculated at each reading ([[0006-figures-calculated-on-read]]) and in one place, Reporting; the screens only draw it.
4. The words are of doubt, "pode estar incompleto", because silence can also mean that nothing was bought.

The numbers are in [[SP-020-months-that-look-complete]] Behavior 1.

## Alternatives

- **A box "já não uso esta conta" in "Contas".** Certain, and needs a migration, a screen and a person who remembers. Forgotten, the mark stays for ever; ticked by mistake, the months look complete again. To be weighed if the rule proves wrong in use.
- **Keep the period that the statement declares** ("Data até:"). The best evidence, but it is outside the table, where the product promises to read nothing, only one bank is known to write it, and it needs a migration.
- **Mark every month after the last movement, always.** Simple, and wrong for ever for a card given up.
- **Only the date in "Contas".** Nobody looks there before believing a chart.

## Consequences

- For up to 90 days a card that was not used, or was given up, is told as if a file was missing. The text says that it goes away.
- An account left without a file for 90 days, and without a bill to prove it, is silent. For a card whose payments are not recognised those bills count as spending, so the months do not look cheaper.

**Changed on 2026-12-27, after QA of cycle 09:** an account whose latest import is as recent as those of the others is not behind while the gap is at most 35 days (nothing was bought; the file says so by being new), and a card that took the place of another marks nothing by itself: only an unmatched bill does. See SP-020, last version.

**Changed again on 2026-12-27, for cycle 10** ([[SP-021-last-corrections]] Behavior 1): the silence of an import as recent as the others gives way to a proof. A bill paid after the last movement of the card, without its other side 15 days or more before the end of the checking account, shows that the statement is old. The period that the file declares is still not read, for the reasons above.
