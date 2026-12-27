---
id: SP-002
title: Store, starting data, application shell and first account
type: feature
status: pending          # pending | in progress | accepted
order: 2
wave: 2
depends_on: [SP-001]
story: S-001
owners: [dev-backend, dev-database, dev-ux, dev-frontend, infra]
priority: 1
estimate: L
change:
version: 4
external:
date: 2026-12-26
---

# SP-002 Store, starting data, application shell and first account

## Goal

The product keeps data: a private store file with migrations, the starting categories and rules loaded for the local owner, and — the first thing a person sees — the application shell in Portuguese of Portugal inviting her to create her first account.

## Scope

Included: store adapter, migrations runner with the pre-migration copy, the whole schema of [[architecture]] §4.1 and the read model of §4.3; shared kernel; `CurrentOwner` and `UnitOfWork`; starting data file and its loading; start-up on a free port with one instance per data folder, and a stop with a deadline; the secret scan over UTF-16 and untracked files; `POST /accounts`, `GET /accounts`, `GET /categories`; health reporting the store; the design system; the shell, the formatting module and the first-run screen.

Not included: uploading anything (SP-003); choosing the account type in the interface and the accounts screen (SP-011 — the API accepts both types from now); changing categories (SP-008); deleting anything (SP-014).

## Behavior

Read [[architecture]] sections 1, 2, 3.4, 4, 5 (Localisation), 7.4 and ADRs [[0003-embedded-relational-store-money-in-cents]], [[0004-owner-on-every-record-no-sign-in-in-mvp]], [[0006-figures-calculated-on-read]], [[0011-rule-precedence-the-oldest-rule-wins]], [[0015-free-port-at-each-start-and-one-instance-per-data-folder]].

**1. Store.** One SQLite file `bank-classifier.sqlite` in the data folder, opened through repository ports only. On every connection: foreign keys on, `secure_delete` on, rollback journal (`journal_mode = DELETE`). The file, its journal and the pre-migration copy are owner-only. Opened or created at start-up in the step given in Behavior 1a; if other accounts can read **or write** in the data folder, log the code `data_folder_readable_by_others` (no path) and remember it for the settings screen (SP-014).

**1a. Start-up: free port, one instance, order of the steps** ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]]). This replaces SP-001 Behavior 3 and the port default of SP-001 Behavior 2.
- *Port.* Without `BANK_CLASSIFIER_PORT` the process binds port 0 and reads back the port the system chose; `DEFAULT_PORT` disappears. With the setting (1 to 65535; `0` stays `setting_invalid`) it binds that port. *Address:* only `127.0.0.1` is accepted; everything else, `::1` and `127.0.0.2` included, is `listen_address_not_loopback`.
- *Order.* (1) read settings and check the address; (2) create the data folder if missing and check who can use it; (3) take the exclusive lock on `instance.lock` (owner-only, empty, never deleted; `std::fs::File::try_lock`, held until the process ends); (4) remove `session.address` and `session.token` left by a crash; (5) bind; (6) open the store and run the migrations; (7) generate the token, build the request protection **with the port obtained**, write `session.address` and then `session.token`; (8) start answering, log `app_started` with that port and, in a terminal, print the address as today.
- *`session.address`:* the text `http://127.0.0.1:<port>`, no token, no line break; owner-only, created the same way as `session.token`.
- *Already running* (step 3 fails because the lock is taken): log `start_refused` with `already_running`, exit non-zero, and leave every file as it was. In a terminal, also print "O Classificador Bancário já está a correr. Abra este endereço no navegador:" and the address built from the two session files — unless they are missing or the folder is open to others (Behavior 1), in which case only the first sentence. A lock that cannot be taken for another reason is `data_folder_unavailable`.
- *Failures after step 3:* a fixed port that is taken gives `port_unavailable` (the code that exists) and the store is not touched. After any failure no session file is left.

**1b. Stop, with a deadline.** On the first interrupt or terminate signal the process stops accepting connections, gives the requests in progress 5 seconds, and then ends whatever is still open: a connection holding half a request, or a handler on a blocking thread (the runtime is shut down without waiting for it). A second signal ends the wait at once. Every one of these paths removes the two session files (`session.token` only if it still holds this process's token), logs `app_stopped` — with the cause `stop_deadline_reached` when something was cut off — and exits with 0. A unit of work cut off is rolled back by the store at the next opening. A session file that cannot be removed is logged with `token_file_unavailable`; never swallowed.

**1c. What stops using port 8765.**

| Who | Instead |
|---|---|
| `Host` and `Origin` checks | Same exact rules, with the port obtained by the bind |
| `scripts/start` | Unchanged: the process prints the address, or the one of the running instance |
| `scripts/pipeline` | No `port` variable and no "port is free" step. The step "no other instance" fails, before anything is replaced, when the two session files exist and `GET /api/session` at that address with that token is `204` after the previous instance was stopped: an instance started by hand is running. `BANK_CLASSIFIER_PORT`, if the person set it, still reaches the process it starts |
| Smoke check | For up to 10 seconds reads `session.address` and `session.token` again at each attempt until `/api/session` answers `204`; then the four checks of SP-001. Fails at once if the process has ended |
| `deploy.md` and the last line of the pipeline | The address read from the file. The last line is a command that joins the two files, so the token is still not printed |
| End-to-end harness | Sets no port and removes `BANK_CLASSIFIER_PORT` from the environment it passes; waits for `session.address` in its own folder; hands the origin to the tests by an environment variable set in the global set-up; `baseURL` becomes a fixture of `web/e2e/test.ts` |
| `deploy` in `config.yml`, `infra.md` | The `url` line of [[architecture]] §8; `infra.md` explains the setting and its risk |

**1d. Browser storage.** Each start is a new origin, so nothing in the interface may count on what an earlier run stored. The token in session storage is the only stored item. A lint rule refuses `localStorage`, `indexedDB`, `caches`, `document.cookie`, `navigator.serviceWorker` and, outside the start-up token module, `sessionStorage`, also when reached through `window` or `globalThis`.

**1e. Failures in a request.** A panic in a handler is answered with `500` and the problem code `unexpected_error`, with the usual headers and a `request` log line (cause `handler_panicked`), and the process goes on. A body whose reading fails because the client went away is logged as `body_unreadable`, not as `body_too_large`.

**1f. Scan of what may be committed.** `scripts/secret-scan` looks at the staged content, at the working copy of tracked files and at every untracked file that is not ignored.
- It decodes UTF-16, little or big endian, with or without a byte-order mark, before searching; the same for file contents in the history.
- Outside `backend/app/tests/fixtures` and `web/e2e/fixtures` it refuses `.csv`, `.xls`, `.xlsx` (by name in any case, or by content as today) and `.env` (also `.env.<anything>`, except `.env.example`). In the history only contents are judged: old commits hold the planning exports of `.develop/export/`.
- It names the file and the rule, never the value found, and says how many files of each kind it looked at.
- `.gitignore` ignores the same names in any case, outside the two folders.
- `scripts/secret-scan-test` proves it (TC-12) and runs before the scan in `verify.secret_scan`.

**2. Migrations.** Numbered plain-SQL files `backend/app/migrations/0001_*.sql …`, embedded in the executable, applied in order at start-up, each in one transaction, recorded in a table of applied versions. Forward-only. When the store file already existed and at least one migration is pending, first copy the store to `bank-classifier.sqlite.before-migration` (owner-only, replacing an older copy). A failing migration is rolled back, logged as `migration_failed` with the migration number, and the process exits non-zero with the store unchanged.

**3. Schema (migration 0001).** All seven records of architecture §4.1, with these table names (plural, because `transaction` is an SQL keyword): `accounts`, `column_mappings`, `imports`, `transactions`, `categories`, `rules`, `category_assignments`; and the view `categorized_transactions` of §4.3. Rules: ids are UUID text; every table has `owner_id` or hangs from one that has; money is `INTEGER` cents; dates `TEXT` `YYYY-MM-DD`; foreign keys with `ON DELETE CASCADE` from account → mapping, imports → transactions → assignment; unique (owner, normalized name) on accounts and categories; `fixed_commitment` only with kind `spending` and exactly one `uncategorized` category per owner enforced by constraints; `rules.sequence` (`INTEGER`, not null, at least 1, unique per owner) is the rule's age — the lowest is the oldest; indexes on transactions (owner, account, movement date) and on assignments (category). The schema is created whole now because the model is already approved; later specs add a migration only when they need a change.

**4. Shared kernel** (crate `core`, no dependency beyond the three allowed: `time`, `thiserror`, `unicode-normalization` — `time` replaces `chrono`, which is unmaintained, [[0013-date-library-time-instead-of-chrono]]; remove `chrono` from `backend/core/Cargo.toml`, the lock file and the comment in `core/src/lib.rs`): `Money` (i64 cents, no float constructor), `Direction` (from the sign: negative is `out`, otherwise `in`), `Month`, `OwnerId`, and `normalize(text)`: Unicode decomposition, combining marks removed, lower case, every run of white space collapsed to one space, trimmed. `normalize("  FARMÁCIA   São João ")` is `farmacia sao joao`.

**5. Owner.** `CurrentOwner` returns the one local owner (a fixed identifier defined in the composition root). Every repository method takes the owner and filters by it; a business test creates data for a second owner directly in the store and proves the API never shows it.

**6. Starting data.** `backend/app/starting_data/starting-data.pt-PT.json`, in the format of architecture §3.4, embedded in the executable and read through `StartingDataSource`. Categories — exactly [[prd]] section 9:
- spending: Supermercado, Restauração, Transportes e combustível, Saúde, Educação, Lazer e cultura, Compras, Viagens, Levantamentos, Comissões bancárias, Impostos e Estado, Transferências enviadas, Outras despesas;
- spending with fixed commitment: Habitação, Contas da casa, Prestações e créditos, Seguros, Subscrições;
- income: Salário, Pensões e prestações sociais, Reembolsos, Transferências recebidas, Juros e rendimentos, Outras receitas;
- internal transfer: Pagamento do cartão de crédito, Transferência entre contas próprias;
- uncategorized: Por categorizar — the only system category (`is_system` true); every other starting category is an ordinary one.

Rules — written from the **wording seen in real exports** of a checking account and a credit card ([[bank-export-formats]]) and from merchants, bank operations and public bodies known to any customer in Portugal. Nothing in the list comes from one person's life: no person's name, no local shop. **The order of the list is part of the data:** when several rules match a transaction the oldest wins, and starting rules are as old as their position. Rules that name a kind of movement come first, then merchants, so that "LEVANTAMENTO MB CONTINENTE" is a withdrawal and not groceries. The list, from top to bottom and left to right (171 rules; direction "—" is `both`):

| Order | Category | Direction | Rule texts, in order |
|---|---|---|---|
| 1 | Comissões bancárias | — | `COMISSAO`, `COM.MAN.CONTA`, `MANUTENCAO DE CONTA`, `ANUIDADE CARTAO`, `IMPOSTO DE SELO`, `IMPOSTO DO SELO`, `IMPOSTO SELO` |
| 2 | Comissões bancárias | money out | `JUROS`, `JUR DEVEDORES` |
| 3 | Juros e rendimentos | money in | `JUROS`, `JUR CREDORES`, `DIVIDENDOS` |
| 4 | Pagamento do cartão de crédito | — | `PAGAMENTO CARTAO CREDITO`, `PAGAMENTO CARTAO DE CREDITO`, `NO CARTAO DE CREDITO` |
| 5 | Levantamentos | — | `LEVANTAMENTO`, `LEV ATM` |
| 6 | Reembolsos | money in | `REEMBOLSO`, `ESTORNO`, `DEVOLUCAO` |
| 7 | Salário | money in | `ORDENADO`, `VENCIMENTO`, `SALARIO` |
| 8 | Pensões e prestações sociais | money in | `SEGURANCA SOCIAL`, `SEG SOCIAL`, `CAIXA GERAL DE APOSENTACOES`, `ABONO DE FAMILIA`, `SUBSIDIO DE DESEMPREGO` |
| 9 | Impostos e Estado | money out | `AUTORIDADE TRIBUTARIA`, `SEGURANCA SOCIAL`, `SEG SOCIAL`, `PAGAMENTO AO ESTADO`, `IMPOSTO` |
| 10 | Comissões bancárias | money out | `TAXAS` |
| 11 | Subscrições | — | `NETFLIX`, `SPOTIFY`, `YOUTUBE`, `DISNEY PLUS`, `AMAZON PRIME`, `APPLE.COM`, `GOOGLE`, `MICROSOFT`, `OPENAI`, `DROPBOX`, `ADOBE` |
| 12 | Supermercado | — | `CONTINENTE`, `PINGO DOCE`, `LIDL`, `AUCHAN`, `MERCADONA`, `INTERMARCHE`, `MINIPRECO`, `MEU SUPER`, `SUPERCOR`, `LECLERC`, `SUPERMERCADO`, `HIPERMERCADO`, `MINIMERCADO`, `MERCEARIA`, `FRUTARIA`, `TALHO`, `PEIXARIA` |
| 13 | Restauração | — | `UBER EATS`, `UBER *EATS`, `GLOVO`, `MCDONALD`, `BURGER`, `KFC`, `PIZZA`, `STARBUCKS`, `RESTAURANTE`, `PASTELARIA`, `PADARIA`, `CERVEJARIA`, `CHURRASQUEIRA`, `MARISQUEIRA`, `SNACK BAR`, `CAFE`, `GELATARIA`, `HAMBURGUERIA` |
| 14 | Transportes e combustível | — | `GALP`, `REPSOL`, `PRIO ENERGY`, `CEPSA`, `MOEVE`, `SHELL`, `VIA VERDE`, `VIAVERDE`, `UBER TRIP`, `UBER *TRIP`, `BOLT.EU`, `COMBOIOS DE PORTUGAL`, `METROPOLITANO DE LISBOA`, `METRO DE LISBOA`, `METRO DO PORTO`, `CARRIS`, `FERTAGUS`, `REDE EXPRESSOS`, `FLIXBUS`, `ESTACIONAMENTO`, `PARKING`, `TAXI` |
| 15 | Saúde | — | `FARMACIA`, `HOSPITAL`, `CLINICA`, `LABORATORIO`, `DENTISTA`, `MEDICINA DENTARIA`, `MULTIOPTICAS` |
| 16 | Prestações e créditos | — | `COFIDIS`, `CETELEM`, `ONEY BANK`, `WIZINK`, `CREDIBOM`, `KLARNA`, `PRESTACAO` |
| 17 | Seguros | — | `SEGUROS`, `SEGURADORA`, `FIDELIDADE`, `TRANQUILIDADE`, `GENERALI`, `ALLIANZ`, `AGEAS`, `MULTICARE` |
| 18 | Contas da casa | — | `EDP`, `ENDESA`, `IBERDROLA`, `GOLDENERGY`, `AGUAS DE`, `AGUAS DO`, `SMAS`, `DD MEO`, `MEO - SERVICOS`, `NOS COMUNICACOES`, `VODAFONE`, `NOWO`, `DIGI PORTUGAL` |
| 19 | Habitação | — | `CONDOMINIO`, `CREDITO HABITACAO` |
| 20 | Viagens | — | `RYANAIR`, `EASYJET`, `TAP AIR`, `BOOKING.COM`, `AIRBNB`, `HOTEL`, `HOSTEL` |
| 21 | Compras | — | `WORTEN`, `FNAC`, `IKEA`, `LEROY MERLIN`, `DECATHLON`, `PRIMARK`, `EL CORTE INGLES`, `SPORT ZONE`, `RADIO POPULAR`, `AMAZON`, `ALIEXPRESS`, `SHEIN`, `PAPELARIA` |
| 22 | Educação | — | `UNIVERSIDADE`, `ESCOLA`, `COLEGIO`, `INFANTARIO`, `PROPINAS` |
| 23 | Lazer e cultura | — | `CINEMA`, `TEATRO`, `MUSEU`, `TICKETLINE`, `BILHETEIRA`, `LIVRARIA`, `PLAYSTATION` |

- **No catch-all rules.** There is deliberately no rule for `TRF`, `TRF MB WAY`, `COMPRA`, `DD` or `PAG`: a starting rule is older than any rule the person creates, so a general one would hold back every rule she makes for a landlord, a relative or a shop ([[0011-rule-precedence-the-oldest-rule-wins]]). Transfers to people stay in "Por categorizar" until she decides ([[prd]] A3).
- **No text that hides in a name.** `MEO`, `PRIO`, `UBER` and `ZARA` alone are contained in, or are, personal names that could appear in a transfer ("ROMEO", "PRIOR", "HUBERTO"); the list uses longer texts (`DD MEO`, `PRIO ENERGY`, `UBER TRIP`) or leaves them out.
- `SUBSCRICAO` at the start of a line was seen and is left out: its meaning in the bank's vocabulary is not certain.

Every rule text has at least 3 characters after normalizing; a test fails if the file breaks the format or names an unknown category key. **Specific before general:** the same test fails when the normalized text of a rule contains the text of an **earlier** rule whose direction is `both` or the same — the later rule could never apply (a `CONTINENTE COMBUSTIVEL` rule would have to stand before `CONTINENTE`).

Loading: at start-up, when the owner has no category at all, copy the whole file to the owner in one unit of work (categories first, then rules with origin `starting` and `sequence` 1, 2, 3 … in the order of the file). An owner who already has categories is never touched — a later version of the file reaches an existing store only through "delete all data" (SP-014).

**7. API.**
- `POST /api/accounts` `{name, type}`: name trimmed, 1–80 characters, unique for the owner comparing normalized text (`409 name_taken`); type `checking` or `credit_card`; anything else `422 validation_failed`. Returns the account (`has_mapping: false`, `transaction_count: 0`).
- `GET /api/accounts`: the owner's accounts, by name.
- `GET /api/categories`: every category with kind, fixed-commitment mark, `is_system`, `transaction_count` and `rule_count`.
- `GET /api/health`: `200` only when the store answers a trivial query, otherwise `503`.
- New problem code `unexpected_error` (Behavior 1e).
The contract file gains these operations; the contract test and the generated front-end types follow.

**8. Design system** (`.develop/ux/design-system.md`, then implemented in `web/src/components`): tokens by role (design baseline), light theme; the shell — product name, main navigation as a list of links, main region with one page heading per screen, a skip link; base components with all states (button, text field with label and error, select, table with caption, message/alert, confirmation dialog); the formats below; the copy for this spec and the reusable error messages. Desktop browsers are the target ([[prd]] §6); nothing breaks down to 768 px. Navigation entries appear only when their screen exists.

**9. Formatting module** (`web/src/format`), the only place that formats: money from cents as `1 234,56 €` — groups of three separated by a no-break space, comma, two decimals, no-break space, `€`; negative as `-1 234,56 €`; four-digit amounts are grouped (`1 234,56 €`, which the browser's own pt-PT format does not do); date `dd/mm/aaaa`; month as `março de 2026`.

**10. First run.** With a valid session and no account, the main region shows the heading "Bem-vindo ao Classificador Bancário", one sentence explaining that an account entry is needed to import a statement, and a form: field "Nome da conta" (hint: `por exemplo, "Conta à ordem CGD"`), the type shown as text "Conta à ordem", button "Criar conta". Empty name: "Indique um nome para a conta." linked to the field and announced; name taken: "Já existe uma conta com esse nome." After creation the home screen lists her accounts (name, type in pt-PT, number of movements) under the heading "Contas". Unexpected failure: the generic message "Não foi possível concluir a operação. Tente de novo; se o problema continuar, reinicie a aplicação."

## Acceptance criteria

- **S-001/AC-1** — Given the product has just been started for the first time, When Marta opens it, Then the whole interface is in Portuguese of Portugal and she is invited to create an account entry by giving it a name (for example "Conta à ordem CGD") of type "Conta à ordem".
- **SP-002/TC-1** — Given a fresh data folder, When the product starts, Then the store file exists with owner-only permissions, migration 0001 is recorded, and `GET /api/categories` returns the 27 starting categories with the kinds and fixed-commitment marks of [[prd]] section 9.
- **SP-002/TC-2** — Given an existing store and a pending migration, When the product starts, Then a copy `…before-migration` exists beside the store before the migration runs; given a migration that fails, Then the store is unchanged and the process exits non-zero.
- **SP-002/TC-3** — Given records of a second owner written directly to the store, When any endpoint of this spec is called, Then nothing of that owner is returned or counted.
- **SP-002/TC-4** — Given an account "Conta à ordem CGD", When another is created as " conta à ORDEM cgd ", Then the answer is `409 name_taken`.
- **SP-002/TC-5** — Given cents 123456, -4510 and 0, When formatted, Then the texts are `1 234,56 €`, `-45,10 €` and `0,00 €`; 2026-03-05 is `05/03/2026`.
- **SP-002/TC-6** — Given a fresh data folder, When the product starts, Then the stored starting rules have `sequence` 1 to *n* in the order of the starting data file; and given a file in which a general rule stands before a more specific one it covers, Then the validity check of the file fails and names both rules.
- **SP-002/TC-7** — Given an instance running on a data folder, When a second one is started on the same folder, with or without a port set, Then it exits non-zero with `already_running`, the store and both session files are unchanged, and the first instance still answers with its token; and given a fixed port that another program holds, Then the start exits non-zero with `port_unavailable`, the store is not touched and no session file is left.
- **SP-002/TC-8** — Given the starting rules, Then no rule text is contained in a common Portuguese given name or surname (a list of at least 100 kept with the test), no rule matches "TRF P/ NOME INVENTADO", "TRF MB WAY P/ NOME INVENTADO" or "COMPRA 4821 GINASIO FITUP PORTO", and no rule text is a bare operation word (`COMPRA`, `TRF`, `DD`, `PAG`, `MBW`).
- **SP-002/TC-9** — Given no port set, When the product is started, stopped and started again while another server holds the first address and has planted a service worker there, Then the second address is different, the page opened from it shows the home screen without that worker, and the worker received no request of it and no token; `session.address` holds the address in use, and a `Host` or `Origin` with another port is refused.
- **SP-002/TC-10** — Given a client that sent half a request line and keeps the connection open, When the process gets one interrupt, Then it ends within 7 seconds with exit code 0 and without session files; given a second interrupt, Then it ends within 1 second of it.
- **SP-002/TC-11** — Given an existing data folder that other accounts can read, or only write, When the product starts, Then `data_folder_readable_by_others` is logged without the path; given a folder for the owner only, Then it is not.
- **SP-002/TC-12** — Given a throw-away repository with one invented case at a time — an IBAN, a card number and a phone number in UTF-16 (both byte orders, with and without the mark), staged and untracked; a `.csv`, `.XLS`, `.xlsx` and `.env` outside the fixture folders, untracked, and staged by force — When `scripts/secret-scan` runs, Then it exits non-zero, names the file and does not print the value; given the same statement files with synthetic values inside the fixture folders, Then it passes; and `git check-ignore` ignores those names outside the folders and not inside.
- **SP-002/TC-13** — Given a handler that panics (a route that exists only in tests), When it is called, Then the answer is `500 unexpected_error` with the protection headers, a `request` line is logged without the panic's text, and the next request is answered.

## Contracts and data

- Adds to `contracts/openapi.yaml`: `listAccounts`, `createAccount`, `listCategories`, schemas `Account`, `AccountInput`, `AccountType`, `Category`, `CategoryKind` (as in architecture §3.2).
- Creates all tables of §4.1, `rules.sequence` included, and the view of §4.3 (migration 0001); `starting-data.pt-PT.json` (§3.4), whose rule order is meaningful.
- Files: `bank-classifier.sqlite`, `bank-classifier.sqlite.before-migration`, `instance.lock`, `session.address`.
- `Problem.code` gains `unexpected_error`. New log causes: `already_running`, `data_folder_readable_by_others`, `stop_deadline_reached`, `handler_panicked`, `body_unreadable`, `migration_failed`.

## Tasks

- [[T-038-free-port-one-instance-and-stop-with-a-deadline]] — dev-backend
- [[T-039-secret-scan-and-pipeline-without-a-fixed-port]] — infra
- [[T-040-harness-on-a-free-port-and-planted-worker-test]] — dev-frontend
- [[T-005-store-migrations-runner-and-schema]] — dev-database
- [[T-006-shared-kernel-starting-data-accounts-and-categories-api]] — dev-backend
- [[T-007-design-system-shell-and-first-run-flow]] — dev-ux
- [[T-008-application-shell-formatting-and-first-account-screen]] — dev-frontend

## Tests

- Unit: `Money`, `Direction`, `Month`, `normalize`; starting-data file validity, including specific before general, and TC-8; money, date and month formatting (TC-5).
- Business: TC-1 to TC-4, TC-6, TC-7 (two real processes), TC-10, TC-11 and TC-13; account validation; health with the store closed.
- UI: S-001/AC-1 in three engines from a fresh data folder — first-run screen, create the account, see it listed; every visible text comes from the catalogue. TC-9 with a planted worker.
- Scripts: TC-12 by `scripts/secret-scan-test`; the pipeline's publication steps by running them on a temporary data folder.
- Accessibility: axe on the first-run and home screens; keyboard-only creation of the account; error announced and linked to the field.

## Depends on

- SP-001: the process, the request protection, the logging function, the contract test, the interface skeleton and the harnesses this spec extends.

**Real files (assumption A1) — checked on 2026-12-27.** The rule list and its order were checked by script against real exports; only percentages are recorded. Rows that a starting rule categorizes: checking account 14% with the first list, **49%** with this one; credit card 9% → **54%**; both together 13% → **50%**. What stays uncategorized on the checking account: purchases in local shops (26% of all rows), transfers to and from people (17%), direct debits of smaller creditors and other operations (8%). A catch-all rule for transfers would raise the checking account to 66% and is refused for the reason above. Other banks use other wordings: more rules may come with their files, in a new version of this list.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: starting rules are stored with their age — the new column `rules.sequence`, given by their position in the starting data file — because the oldest matching rule wins; the starting list is written in a deliberate order (kinds of movement before merchants; same rules, same categories) and its validity test also refuses a general rule placed before a more specific one; new technical criterion SP-002/TC-6; "Por categorizar" stated as the only system category. No story criterion changed. Also confirmed: an existing store receives a newer starting list only through "delete all data". Why: user decision on open point 1 and the PO's confirmation R4. Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Tasks updated: T-005, T-006. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: the starting rules were rewritten and reordered from the wording of real exports (Behavior 6; TC-8 added); the port is bound before anything in the data folder is touched, which changes the order set by SP-001 Behavior 3 (Behavior 1a; TC-7 added); `time` replaces `chrono` in `core`. No story criterion changed. Why: the first list categorized 14% of the real rows; the foundation reported the token-file defect (T-002) and the unmaintained crate (T-001, RUSTSEC-2026-0543). Design: [[0013-date-library-time-instead-of-chrono]], [[architecture]] revision 5. Tasks updated: T-005, T-006. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed, from the review and the security audit of cycle 01 ([[architecture]] revision 6, [[0015-free-port-at-each-start-and-one-instance-per-data-folder]]): Behavior 1a rewritten and 1b to 1f added; TC-7 changed (the lock, not the port, stops a second start; the taken port keeps the code `port_unavailable`, which exists, instead of `address_in_use`); TC-9 to TC-13 added; new tasks T-038, T-039 and T-040; T-005 loses the start-up order to T-038; T-006 and T-008 changed. No story criterion changed.
  - Findings closed here: C1 (Behavior 1a, 1c, 1d), C2 (1a: a second start stops at the lock, before the session files), C3 (1: writable as well as readable), C4 (4, version 3), F2 and F3 (1f), the part of F1 that belongs to the scan (1f); review: the token file, suggestions 1, 2, 3, 4, 5, 6 and 7.
  - Declined: *suggestion 8, unused items* — `query` is needed from SP-004 on and `user-event` by the form tests of T-008; removing them to add them back is work for nothing. *A script that unregisters planted workers* (C1) — helps only after the first load. *A time limit for a client that sends slowly while the product runs* (security, not verified) — only a program already on this computer can do it, it holds one connection, and the stop no longer waits for it. *Protection headers on the library's own `400` and `431`* — no data in them; recorded in [[0007-protect-the-loopback-api-from-other-web-pages]].
  - Not split: the additions touch the start-up module, the scripts and the harness, in three tasks that do not wait for the store, and no criterion of the person moved. The estimate goes from M to L, like SP-001 and SP-003. A separate spec would only have delayed the fix or the store by one cycle.
  - Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing of it was built; it changes code of SP-001 (`platform/`, `scripts/`, `web/e2e/`), including tests that name the default port or accept `::1`.
