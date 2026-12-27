---
id: "0004"
title: Owner on every record; no sign-in in the MVP; refuse to listen beyond loopback
status: accepted
date: 2026-12-26
author: architect
---

# 0004 Owner on every record, no sign-in in the MVP

## Context

[[prd]] §7: no authentication in the MVP (accepted risk), but "nothing may assume there will only ever be one user", "sign-in can be added without redoing the screens", and publication without sign-in is not allowed.

## Decision

- Every stored record carries an owner or hangs from one that does. Every use case gets the owner from a `CurrentOwner` port and every query is scoped by it. In the MVP the port always answers with the single local owner.
- Starting categories and rules are copied to the owner on first use, so they are the owner's to edit.
- The process refuses to start when configured to listen on an address that is not loopback.
- Address, port and storage location come from the environment.

## Alternatives

- **No owner now, add it on publication.** Slightly less code. Rejected: adding an owner to every table, query and test afterwards is the rewrite the user asked to avoid.
- **Build sign-in now.** Rejected: out of scope ([[prd]] §5) and of no use on loopback.
- **Rely on documentation to keep it off the network.** Rejected: a one-line setting would expose bank data with no protection.

## Consequences

- Publication replaces one port's implementation with the signed-in user and lifts the start-up refusal — in that order.
- One extra column and one extra parameter throughout, exercised by a test with two owners so the scoping is real.
