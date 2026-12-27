---
id: T-085
title: The guide for Excel and groups
spec: SP-005
story: S-002
owner: infra
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-017, T-025, T-084]
date: 2026-12-27
---

# T-085 The guide for Excel and groups

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

`docs/guia-de-utilizacao.md` and `README.md`: CSV and Excel are both read; CSV first, when the bank offers both, because it was tried with real files; what to do with an Excel file that is refused (open it and save it as `.xlsx`); check "Como vai ser lido" the first time a new bank is used; "Grupos" in one sentence. Nothing "still to come" is left in either file.

## Contracts and boundaries

- Only those two files, with the rules of T-084.

## Acceptance criteria covered

SP-005/TC-11.

## Required tests

- `sh scripts/secret-scan`; every name compared with the messages of the program.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
