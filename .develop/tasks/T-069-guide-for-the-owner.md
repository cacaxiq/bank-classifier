---
id: T-069
title: Guide for the owner
spec: SP-017
story:
owner: infra
status: in-review       # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-068]
date: 2026-12-27
---

# T-069 Guide for the owner

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

- `docs/guia-de-utilizacao.md`, as SP-017 Behavior 13 and 14 and version 2 (the link to the right run, and never from another place). It also says: check the account chosen before each "Importar"; months from before the first card statement show less spending than there was; a refund arrives in "Reembolsos", which is income, and is put by hand in the category of the purchase.
- `README.md`: what works today, the link to the guide, and what is still to come (Excel; the reports, if they are not there yet).

## Contracts and boundaries

- pt-PT, short sentences, one action per step, no command to type. No real name, account or amount.
- The names of the buttons: confirm what can be confirmed (for example in the texts of the system on the Mac runner); mark the others in the notes, not in the guide.
- Says never to turn off the protection of the system.

## Acceptance criteria covered

SP-017/TC-12.

## Required tests

- `scripts/secret-scan`. Each path and file name of the guide compared with those of the program and of the workflow.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, infra.** `docs/guia-de-utilizacao.md` and `README.md`.

- Order of Behavior 13, warnings of Behavior 14, version 2, and loading the first files, which the orchestrator asked for. Names of files, folders, screens and buttons of the product were compared with `messages/pt-PT.ts`, `refusal_text.rs`, `settings.rs` and the workflow. `scripts/secret-scan` passes.

**Not verified**
- **Names of buttons in pt-PT.** The pages of Apple and Microsoft are blocked here, and a search found only Brazilian, Spanish and English texts. Not confirmed for Portugal: Windows and Edge "Manter", "O Windows protegeu o seu PC", "Mais informações", "Executar mesmo assim"; Mac "Definições do Sistema", "Privacidade e segurança", "Segurança", "Abrir mesmo assim" (most in doubt), "Ir", "Ir para a pasta…". The guide says where each one is and gives the English name.
- The link to the list of runs, until there is one; TC-12, which is the owner following it.

**Skipped or deviated**
- About 1 100 words: two full pages, perhaps a little more when printed.

**Only the user can do**
- Follow the guide with no other help, and say where it was not clear.

**2026-12-27, infra, after the review of the workflow and the guide.** Findings 1, 3, 4 and 5: the line of the version is looked for, not the first; which window to close; what to do when purchases show as "Entrada"; `por-testar`; what is lost without a copy. Also when to delete `bank-classifier-antiga`.
- **Left for a later spec, by the orchestrator:** finding 2, the folder of a copy restored on a Mac that is open to other accounts. The guide says to copy the address from the window.
