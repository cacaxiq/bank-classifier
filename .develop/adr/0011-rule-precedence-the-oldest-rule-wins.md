---
id: "0011"
title: Rule precedence — the oldest rule wins
status: accepted — principle decided by the user (recorded 2026-12-26, worded by the PO 2026-12-27)
date: 2026-12-27
author: architect
---

# 0011 Rule precedence — the oldest rule wins

## Context

Several rules can match one transaction ("CONTINENTE" and "CONTINENTE COMBUSTIVEL"). The design, following the first wording of [[S-003-correct-a-category-and-teach-a-rule]], let the longest text win and, on equal length, the most recent rule. The user decided otherwise: what is already defined has priority ([[discovery]], "Decisions on open requirement points" and "Requirement points resolved (2026-12-27)"). The design must therefore know, without doubt, which of two rules is older — also between starting rules, which are all created in the same instant.

## Decision

1. Among the rules that match a transaction (text and direction), **the oldest decides**, whatever the length of the texts.
2. Age is stored as `rule.sequence`: a whole number from 1, unique per owner; the lowest is the oldest. Starting rules get 1, 2, 3 … in the order of the list in the starting data file. A rule created later gets the owner's highest number plus one, in the unit of work that stores it.
3. `sequence` never changes. Editing a rule's text, direction or category keeps its age. There is no reordering.
4. A rule held back by an older one is still stored. The contract reports it: the preview and the outcome of creating or changing a rule carry `held_back`, one entry per older rule with its text, category and number of transactions, so the interface can tell the person which rule to change or delete.
5. In the starting data a specific rule comes before a general one. This is a property of the data, checked by a test: no starting rule may contain the text of an earlier starting rule that covers its direction, because it could never apply.

## Alternatives

- **Longest text wins, then the most recent** (the earlier design). Rejected by the user. It let a new rule silently take transactions from one already defined.
- **Order by `created_at`.** No new field, but starting rules share one creation time, and a computer clock can be set back. Rejected: the order would not always be defined.
- **A priority the person edits.** More control, but a concept to explain and a screen to build that no story asks for. `sequence` would allow it later without a schema change.

## Consequences

- One more column, `rules.sequence`, from migration 0001 (SP-002, not started): no migration of existing data.
- A specific rule created after a general one has no effect until the older rule is changed or deleted. This is the accepted cost of the user's decision; the held-back message exists because of it.
- The order of the starting list now decides results. Rules that name a kind of movement come before rules that name a merchant, and the order is reviewed again when real bank files arrive.
- `created_at` stays as information only; nothing is ordered by it.
- Specs: SP-002 (stores the sequence), SP-004 (matching), SP-006 (creation, preview, message), SP-010 (list order, change, delete).
