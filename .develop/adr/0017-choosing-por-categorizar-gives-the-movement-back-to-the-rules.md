---
id: "0017"
title: Choosing "Por categorizar" gives the movement back to the rules
status: accepted — decided by the team under the owner's autonomy grant
date: 2026-12-27
author: architect
---

# 0017 Choosing "Por categorizar" gives the movement back to the rules

## Context

A category chosen by hand is never changed by a rule (S-003/AC-6). Until cycle 05 that included "Por categorizar": a movement sent back there was marked as set by hand, and no rule could take it again. Whoever takes a category away expects the movement to be as if nobody had decided it.

## Decision

An assignment to the uncategorized category is never protected.

1. Choosing it stores source `default`. Nothing is evaluated at that moment.
2. A rule created or changed later that matches the movement evaluates it in the normal way.
3. The same holds for movements that "Por categorizar" receives when a category is deleted (S-004/AC-5).
4. The re-evaluation policy protects `manual` only together with a category, so what is already stored needs no migration.

## Alternatives

- **Evaluate at once against the current rules.** The rule she disagreed with would put its category back immediately, and the choice would seem to do nothing.
- **Keep it set by hand and say so.** Honest, but she has to correct each such movement one by one, and a rule she teaches afterwards seems not to work.
- **A separate action "voltar às regras".** One more concept for something the list of categories already says.

## Consequences

- S-003/AC-12 added, S-004/AC-5 revised. Built by SP-010 and SP-008.
- She cannot fix a movement in "Por categorizar" for ever: a later rule that matches takes it. The dialog of that rule shows it before she confirms, and she can correct it by hand.
- When an older rule also matches, a new rule for that movement gives it back to the older one, which is what the precedence says ([[0011-rule-precedence-the-oldest-rule-wins]]); the older rule is changed in "Regras".
