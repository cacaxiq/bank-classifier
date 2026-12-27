---
id: SP-002
title: Store, starting data, application shell and first account
type: feature
status: pending          # pending | in progress | accepted
order: 2
wave: 2
depends_on: [SP-001]
story: S-001
owners: [dev-database, dev-backend, dev-ux, dev-frontend]
priority: 1
estimate: M
change:
version: 1
external:
date: 2026-12-26
---

# SP-002 Store, starting data, application shell and first account

## Goal

The product keeps data: a private store file with migrations, the starting categories and rules loaded for the local owner, and — the first thing a person sees — the application shell in Portuguese of Portugal inviting her to create her first account.

## Scope

Included: store adapter, migrations runner with the pre-migration copy, the whole schema of [[architecture]] §4.1 and the read model of §4.3; shared kernel; `CurrentOwner` and `UnitOfWork`; starting data file and its loading; `POST /accounts`, `GET /accounts`, `GET /categories`; health reporting the store; the design system; the shell, the formatting module and the first-run screen.

Not included: uploading anything (SP-003); choosing the account type in the interface and the accounts screen (SP-011 — the API accepts both types from now); changing categories (SP-008); deleting anything (SP-014).

## Behavior

Read [[architecture]] sections 1, 2, 3.4, 4, 5 (Localisation), 7.4 and ADRs [[0003-embedded-relational-store-money-in-cents]], [[0004-owner-on-every-record-no-sign-in-in-mvp]], [[0006-figures-calculated-on-read]].

**1. Store.** One SQLite file `bank-classifier.sqlite` in the data folder, opened through repository ports only. On every connection: foreign keys on, `secure_delete` on, rollback journal (`journal_mode = DELETE`). The file, its journal and the pre-migration copy are owner-only. At start-up, after the token and before binding: open or create the store; if the data folder is readable by other accounts, log the code `data_folder_readable_by_others` (no path) and remember it for the settings screen (SP-014).

**2. Migrations.** Numbered plain-SQL files `backend/app/migrations/0001_*.sql …`, embedded in the executable, applied in order at start-up, each in one transaction, recorded in a table of applied versions. Forward-only. When the store file already existed and at least one migration is pending, first copy the store to `bank-classifier.sqlite.before-migration` (owner-only, replacing an older copy). A failing migration is rolled back, logged as `migration_failed` with the migration number, and the process exits non-zero with the store unchanged.

**3. Schema (migration 0001).** All seven records of architecture §4.1, with these table names (plural, because `transaction` is an SQL keyword): `accounts`, `column_mappings`, `imports`, `transactions`, `categories`, `rules`, `category_assignments`; and the view `categorized_transactions` of §4.3. Rules: ids are UUID text; every table has `owner_id` or hangs from one that has; money is `INTEGER` cents; dates `TEXT` `YYYY-MM-DD`; foreign keys with `ON DELETE CASCADE` from account → mapping, imports → transactions → assignment; unique (owner, normalized name) on accounts and categories; `fixed_commitment` only with kind `spending` and exactly one `uncategorized` category per owner enforced by constraints; indexes on transactions (owner, account, movement date) and on assignments (category). The schema is created whole now because the model is already approved; later specs add a migration only when they need a change.

**4. Shared kernel** (crate `core`, no dependency beyond the three allowed): `Money` (i64 cents, no float constructor), `Direction` (from the sign: negative is `out`, otherwise `in`), `Month`, `OwnerId`, and `normalize(text)`: Unicode decomposition, combining marks removed, lower case, every run of white space collapsed to one space, trimmed. `normalize("  FARMÁCIA   São João ")` is `farmacia sao joao`.

**5. Owner.** `CurrentOwner` returns the one local owner (a fixed identifier defined in the composition root). Every repository method takes the owner and filters by it; a business test creates data for a second owner directly in the store and proves the API never shows it.

**6. Starting data.** `backend/app/starting_data/starting-data.pt-PT.json`, in the format of architecture §3.4, embedded in the executable and read through `StartingDataSource`. Categories — exactly [[prd]] section 9:
- spending: Supermercado, Restauração, Transportes e combustível, Saúde, Educação, Lazer e cultura, Compras, Viagens, Levantamentos, Comissões bancárias, Impostos e Estado, Transferências enviadas, Outras despesas;
- spending with fixed commitment: Habitação, Contas da casa, Prestações e créditos, Seguros, Subscrições;
- income: Salário, Pensões e prestações sociais, Reembolsos, Transferências recebidas, Juros e rendimentos, Outras receitas;
- internal transfer: Pagamento do cartão de crédito, Transferência entre contas próprias;
- uncategorized (system): Por categorizar.

Rules — a first, **synthetic** set (see "Depends on real files"), direction `both` unless stated: `CONTINENTE`, `PINGO DOCE`, `LIDL`, `AUCHAN`, `MERCADONA`, `INTERMARCHE` → Supermercado; `GALP`, `REPSOL`, `PRIO`, `VIA VERDE` → Transportes e combustível; `FARMACIA` → Saúde; `EDP`, `MEO`, `VODAFONE` → Contas da casa; `NETFLIX`, `SPOTIFY` → Subscrições; `LEVANTAMENTO` → Levantamentos; `COMISSAO`, `IMPOSTO DE SELO` → Comissões bancárias; `ORDENADO`, `VENCIMENTO` (direction `in`) → Salário; `PAGAMENTO CARTAO CREDITO` → Pagamento do cartão de crédito. Every rule text has at least 3 characters after normalizing; a test fails if the file breaks the format or names an unknown category key.

Loading: at start-up, when the owner has no category at all, copy the whole file to the owner in one unit of work (categories first, then rules with origin `starting`). An owner who already has categories is never touched — a later version of the file reaches an existing store only through "delete all data" (SP-014).

**7. API.**
- `POST /api/accounts` `{name, type}`: name trimmed, 1–80 characters, unique for the owner comparing normalized text (`409 name_taken`); type `checking` or `credit_card`; anything else `422 validation_failed`. Returns the account (`has_mapping: false`, `transaction_count: 0`).
- `GET /api/accounts`: the owner's accounts, by name.
- `GET /api/categories`: every category with kind, fixed-commitment mark, `is_system`, `transaction_count` and `rule_count`.
- `GET /api/health`: `200` only when the store answers a trivial query, otherwise `503`.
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

## Contracts and data

- Adds to `contracts/openapi.yaml`: `listAccounts`, `createAccount`, `listCategories`, schemas `Account`, `AccountInput`, `AccountType`, `Category`, `CategoryKind` (as in architecture §3.2).
- Creates all tables of §4.1 and the view of §4.3 (migration 0001); `starting-data.pt-PT.json` (§3.4).
- Files: `bank-classifier.sqlite`, `bank-classifier.sqlite.before-migration`.

## Tasks

- [[T-005-store-migrations-runner-and-schema]] — dev-database
- [[T-006-shared-kernel-starting-data-accounts-and-categories-api]] — dev-backend
- [[T-007-design-system-shell-and-first-run-flow]] — dev-ux
- [[T-008-application-shell-formatting-and-first-account-screen]] — dev-frontend

## Tests

- Unit: `Money`, `Direction`, `Month`, `normalize`; starting-data file validity; money, date and month formatting (TC-5).
- Business: TC-1 to TC-4; account validation; health with the store closed.
- UI: S-001/AC-1 in three engines from a fresh data folder — first-run screen, create the account, see it listed; every visible text comes from the catalogue.
- Accessibility: axe on the first-run and home screens; keyboard-only creation of the account; error announced and linked to the field.

## Depends on

- SP-001: the process, the request protection, the logging function, the contract test, the interface skeleton and the harnesses this spec extends.

**Depends on real files (assumption A1).** The starting **rules** are synthetic: no real export has been seen, so the wording banks use ("COMPRA …", "TRF …", "PAGAMENTO CARTAO CREDITO") is assumed. The rule list must be revised from the structure of the user's real files when they arrive (new spec version). The categories do not depend on real files.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
