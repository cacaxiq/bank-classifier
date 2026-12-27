---
id: T-084
title: The guide after cycle 09
spec: SP-014
story: S-008
owner: infra
status: done
depends_on: [T-036, T-064, T-083]
date: 2026-12-27
---

# T-084 The guide after cycle 09

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

SP-014 Behavior 8, in `docs/guia-de-utilizacao.md` and `README.md`.

## Contracts and boundaries

- Only those two files. It starts when T-068 and T-069 (SP-017) are closed, because they are about the same guide.
- pt-PT, one action per step, no command to type, no real name, account or amount. No longer than today: what the program now says or does leaves the guide.

## Acceptance criteria covered

SP-014/TC-5.

## Required tests

- `sh scripts/secret-scan`; every name of a screen, button or file compared with the messages of the program.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, infra.**
- Guide: "Categorias" (make, rename, join, with the rules), "Eliminar conta", the notice of an account that stopped, "Definições" (the folder, delete everything, and which copies that leaves). Section 6 keeps the old program until the new one has opened with the data; going back is only when the window asks for it, once, as `journal_uncertain` does. `store_damaged` and `journal_uncertain` are in the table. Out: what the import and "Evolução" now explain, and the paragraph about the page that did not open after a copy was put back on a Mac. `README.md`: what works, what is still to come.
- `.develop/infra.md`, asked by the orchestrator: when an earlier version is opened on purpose.
- Every name of a screen, button or message was looked for in `messages/pt-PT.ts` and `refusal_text.rs`, and names of files in the code and the workflow.

**Not verified**
- Following it on Windows and on a Mac, with a copy from a pen among the steps (SP-014/TC-5): the names were compared, the steps were not done there. That a Mac still opens the old program after its name changes. The names of the buttons of the systems, as in T-069.

**Skipped or deviated**
- The guide grew, against "no longer than today": from 1 399 to 1561 words, because of the new screens and the safer change of version. `.develop/infra.md` is outside the two files of this task.

**Only the user can do**
- Follow section 6 at the next change of version and say where it was not clear.
