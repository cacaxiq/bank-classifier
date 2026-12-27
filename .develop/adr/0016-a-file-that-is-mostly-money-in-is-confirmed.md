---
id: "0016"
title: A file that is mostly money in is confirmed before importing
status: accepted
date: 2026-12-27
author: architect
---

# 0016 A file that is mostly money in is confirmed before importing

## Context

A card export writes purchases as positive amounts ([[bank-export-formats]]). Its columns are recognised, so today one click imports every purchase as money in, and the interface can only create checking accounts until SP-011. A "Débito" column chosen alone does the same. An import cannot be undone before SP-014, and the owner is about to load real statements.

## Decision

When more than half of the non-zero amounts of the whole file, as they will be stored, are money in, the preview says so and the import is refused until the person confirms it. The server refuses, not only the interface. The rule looks at the result of the reading, not at the bank, the header names or the type of the account. It never changes a sign.

SP-004 builds it. SP-011 keeps it, after its own choice of sign, for a card file sent to the wrong account.

## Alternatives

- **Refuse without a way through.** Safer against a hurried click, but an export of a few days with only a salary, or of a savings account, could never be imported.
- **A warning in the interface only.** The API would still accept the file, and the rule would live in two places when SP-007 adds a second path to the import.
- **Recognise the card's header (`Rede`, no `Saldo`).** Names one bank's layout in the product, and misses the next bank.
- **Bring SP-011 forward.** Correct cards sooner, but it needs account types, the accounts screen and the remembered mapping.
- **Bring "delete an import" (SP-014) forward.** Repairs the mistake instead of preventing it, and a wrong total can stay unnoticed. It is still worth having for other mistakes, such as a wrong column, and stays in SP-014.

## Consequences

- A legitimate file with mostly money in costs one more click each time.
- A card file with as many payments and refunds as purchases is not caught. In the one seen, more than nine rows in ten are purchases.
