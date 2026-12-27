---
id: T-041
title: Import contract and receiving the file
spec: SP-003
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-041 Import contract and receiving the file

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

First task of the spec: it lets the readers, the detection and the screen be built at the same time.

- The two routes with their schemas and problem codes, as [[architecture]] §3.2; write `contracts/openapi.yaml` from the code and generate the front-end types. The list of served paths in the contract test follows (the two new ones are `POST`).
- Receiving, complete (SP-003 Behavior 1): multipart only on these routes, limits measured while receiving, parts, account, file name, form of the mapping. Until T-010 the routes then answer `422 file_not_readable`.
- In `core/importing`: `StatementLine`, the port `StatementReader`, and the modules that T-009 and T-037 will fill, declared so that neither edits the other's files.

## Contracts and boundaries

- Creates: `previewStatementFile`, `importStatementFile`; schemas `StatementUpload`, `ColumnMapping`, `ImportPreview`, `ImportResult`, `Import`; the codes of SP-003 "Contracts and data".
- Uses the `multipart` feature of axum (approved).

## Acceptance criteria covered

S-001/AC-8 (size); SP-003/TC-6 (API).

## Required tests

- Contract test; missing, repeated and unknown parts; unknown account; mapping that is not JSON or over 4 kB; file and request over the limit, with health still answering; the `Origin` and token checks on both routes; the 16 kB and JSON rules unchanged on the others.
- Unit: file-name cleaning.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
