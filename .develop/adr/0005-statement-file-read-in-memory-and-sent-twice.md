---
id: "0005"
title: The statement file is read by the back end, in memory, and sent twice
status: accepted
date: 2026-12-26
author: architect
---

# 0005 Statement file read in memory and sent twice

## Context

Importing has two steps: show the first rows so the person can map columns, then import ([[S-001-import-csv-and-see-totals-by-category]] AC-2, AC-3; [[S-005-checking-and-card-without-double-counting]] AC-2). SR-2: no copy of the file may remain anywhere. SR-5: the file is untrusted. The process must stay stateless ([[prd]] "publishable later").

## Decision

The browser keeps the chosen file and sends it twice: to `POST /imports/preview` (returns columns, first rows, the remembered mapping and how rows would be read; stores nothing) and to `POST /imports` (imports). The back end reads it entirely in memory, bounded by the size limit, through the `StatementReader` port, and keeps nothing between the two requests.

## Alternatives

- **Upload once, keep the file or its parsed rows on the server until confirmed.** One upload. Rejected: it is a temporary copy (against SR-2), needs clean-up for abandoned imports, and makes the process stateful.
- **Read the file in the browser and send rows.** No upload of the file at all. Rejected: parsing untrusted Excel would happen in the interface with a library chosen for the browser, the back end would have to trust or re-validate rows, and the rules for dates and amounts would live in two places.

## Consequences

- A 10 MB file crosses loopback twice — negligible.
- If the file changes on disk between the two steps, the import reads the new content; the result screen reports what was actually imported.
- Parsing rules exist once, in the back end, behind one port.
