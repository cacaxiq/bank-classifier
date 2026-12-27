---
id: architecture
title: Architecture — Bank Classifier
status: approved
date: 2026-12-26
author: architect
version: 19
backend_variant: rust   # decided by the user on 2026-12-26 (OQ-1); section 10.1
---

# Architecture — Bank Classifier

Design for the MVP in [[prd]] (stories S-001 to S-008). Sections 1–7 name no technology and would survive a change of stack. Sections 8–10 map the design onto the stack and the delivery. Decisions are recorded in `adr/`.

**Revision 2 (2026-12-26).** The user decided the front end (React + TypeScript — OQ-2) and the delivery (this computer only, pipeline as a local script — OQ-3, [[0009-local-delivery-pipeline-as-a-local-script]]). The back end (OQ-1) was evaluated again with Rust as a full candidate and is the **only open question**: section 11 has the comparison and the recommendation, and section 10.1 writes out everything that depends on the answer for both finalists, so the document is final as soon as `backend_variant` above is set. Sections 1–5 and 7 did not change.

**Revision 3 (2026-12-26).** The user approved the architecture, chose Rust for the back end (OQ-1) and decided security finding F1: **the loopback API is protected by a token generated at every start-up** ([[0010-start-up-token-on-the-loopback-api]]). This revision closes the medium findings F1–F7 of the design audit ([[design]] in `security/`) and the cheap low ones; each change is marked "(F*n*)" where it was made, and the low findings that stay open are listed at the end of section 7.4. Only the `rust` variant applies: the `python` columns, section 9.2 and the Python layout are kept as the record of the alternative and are **not chosen** — nothing in them is built. `verify`, `deploy`, `infra` and `tools` in `config.yml` now hold what sections 6 and 8 describe.

**Revision 4 (2026-12-27).** The open requirement points at the end of section 11 are answered ([[discovery]] "Requirement points resolved (2026-12-27)", [[prd]] version 2). What changed here: **the oldest matching rule wins**, with the age stored as `rule.sequence` ([[0011-rule-precedence-the-oldest-rule-wins]] — sections 1.1, 1.3, 3.2, 3.4, 4.1); the rule preview and outcomes report what an older rule holds back; a rule's count is the transactions it decides (`decided_count`, was `match_count`); duplicates are compared by count (sections 1.1, 1.3); a category's kind can change (section 1.3). Structure, stack, delivery and security did not change, and nothing of SP-001 is affected.

**Revision 5 (2026-12-27).** Real exports of a checking account and of a credit card arrived ([[bank-export-formats]]). What changed: how a file becomes text and how the table is found in it, with the mapping proposed ([[0014-text-encoding-and-table-found-by-content]] — sections 1.1, 3.2, 5.1); the row balance is neither used nor stored ([[0012-duplicates-by-count-without-the-row-balance]] — sections 1.3, 7.4); descriptions lose repeated spaces; the rule text of a description (sections 1.1, 5.2); the starting rules follow real wording (3.4); `time` replaces `chrono` ([[0013-date-library-time-instead-of-chrono]] — sections 9.3, 10.1); the port is bound before the token file is written (7.2); `@types/react` and `@types/react-dom` join section 9.1. Contexts, stack and delivery did not change.

**Revision 6 (2026-12-27).** Answers the review and the security audit of cycle 01. What changed: a free port at each start instead of 8765, `session.address`, one instance per data folder, `127.0.0.1` as the only address ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]] — sections 7.1, 7.2, 7.4, 8); nothing in the interface relies on browser storage between runs (7.3); the stop has a deadline and a panic in a handler gives an answer (section 5); the secret scan reads UTF-16 and untracked files (section 6); the repository has a remote (section 8). Contexts, contracts and stack did not change, except for the problem code `unexpected_error`. Built by SP-002.

**Revision 7 (2026-12-27).** Answers the reports of cycle 02 and prepares SP-003. What changed: rules for migrations and for the permissions of the store (section 4.2, [[0003-embedded-relational-store-money-in-cents]]); a page that outlived its program and the explained refusals (section 5); `font-src 'self'` in the policy (section 7.4); `404` on the two upload routes (3.2); `chrono` stays in the lock file through a test library only ([[0013-date-library-time-instead-of-chrono]]). Contexts, stack and delivery did not change. Built by SP-003 and SP-015.

**Revision 8 (2026-12-27).** Answers the reports of cycle 03 and prepares SP-004. What changed: a file that is mostly money in is confirmed before it is imported ([[0016-a-file-that-is-mostly-money-in-is-confirmed]] — sections 1.1, 1.3, 3.2, 5.1, 12); duplicates are skipped from SP-004 on instead of SP-007; the header without known names, ambiguous names and rows whose columns moved ([[0014-text-encoding-and-table-found-by-content]], "Amendments" — sections 3.2, 5.1). Contexts, data model, stack and delivery did not change; no migration. Built by SP-004 and SP-005.

**Revision 9 (2026-12-27).** Answers the reports of cycle 04. What changed: the summary gives the kind of each category line and the dates it covers (3.2); the difference between income and spending is called "Receitas menos despesas" everywhere (1.1); an amount has at most 9 digits before the decimals (5.1); the row number joins the read model with the next migration (4.3); a store far above the target is left for publication (7.5); the choice of another date column ([[0012-duplicates-by-count-without-the-row-balance]]). The order of the specs changed ([[plan]]). Contexts, data model, stack and delivery did not change; no migration. Built by SP-006, SP-007 and SP-015.

**Revision 10 (2026-12-27).** §4.2: `cache_spill` off and no transaction statements in a migration file, both found necessary while building T-044. §5: the rule preview carries `examples` and accepts an optional `category_id`; `rule_proposal` is optional.

**Revision 11 (2026-12-27).** Answers the reports of cycle 05 and prepares SP-010 and SP-016. What changed: no assignment to the uncategorized category is protected from rules ([[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]] — sections 1.1, 1.3); normalizing ignores invisible characters (1.1); the list of transactions has a second order, most repeated first (3.2, 5.2); a damaged store is refused at the start (5); the number of rules joins the list of section 7.5. Contexts, data model, stack and delivery did not change; no migration. Built by SP-010, SP-016, SP-008 and SP-014.

**Revision 12 (2026-12-27).** §4.2: no spill and no free pages in the store, from the security check of cycle 06.

**Revision 13 (2026-12-27).** Answers the reports of cycle 06 and makes the product usable on the owner's computer. What changed: one file for each system, built and tested by GitHub Actions and opened by double click ([[0018-one-file-per-system-built-by-github-actions]], proposed — sections 5, 7.2, 7.4, 8, 9.1, 10.1, 12); a port chosen at random by the process ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]], amended); nothing past the end of the store, and the copy before a migration goes with the first deletion (4.2); how many screenshots a cycle keeps (6); two more routes in the list of section 7.5. Contexts, contracts, data model and stack did not change; no migration. Built by SP-017 and SP-018.

**Revision 14 (2026-12-27).** From the security check of cycle 07 (C17, C18): the browser keeps in its history the address the program opened, with the start-up token. This is accepted: the token is made anew at each start and opens nothing once the program has stopped, and the address answers only on this computer. (A browser that synchronises its history shows the address on the person's other devices, where it opens nothing.) The log on disk is capped at 5 MB, with one earlier file.

**Revision 15 (2026-12-27).** From the checks of cycle 07: when a mapping is remembered (SP-007), when a sign is proposed and a file found in another account (SP-011). The import request has up to five parts: file, account, mapping, `money_in_confirmed`, `other_account_confirmed`. The contract in force is `contracts/openapi.yaml`.

**Revision 16 (2026-12-27).** Answers the reports of cycle 07 and prepares the reports. What changed: a file found in another account is told with the import that brought it, and stops the person only from three rows and more than half (SP-019); card payments without purchases are told without a card when it is not sure which one, and their category is found through the starting rules, not only by its name (5.2); the groups are calculated by the summary first and by their own screen later; the evolution says which dates it covers and what is missing from it (3.2, 5.2); charts are plain SVG ([[0019-charts-are-plain-svg-beside-their-table]]). Contexts, data model, stack and delivery did not change; no migration. Built by SP-019, SP-012, SP-013 and SP-008. Section 3.2 is the design; the contract in force is `contracts/openapi.yaml`.

**Revision 17 (2026-12-27).** Answers the reports of cycle 08 and prepares the last two cycles. What changed: an account that stops before the others is told by the summary and by the evolution ([[0020-an-account-that-stops-is-told-from-its-own-movements]] — sections 1.1, 3.2, 5.2); the key of a group keeps a number when it is all that says who was paid (1.1, 5.2); the default data folder is taken back from other accounts at each start (4.2); how `.xls` is kept within limits (5.1). Contexts, data model, stack, dependencies and delivery did not change; no migration. Built by SP-020, SP-009, SP-014 and SP-005.

**Revision 18 (2026-12-27).** §4.2: each start writes a random run number in the header of the store, and a journal is undone only when its first page carries that number (SP-014, last version). A store therefore differs in a few header bytes after every start.

**Revision 19 (2026-12-27).** Prepares cycle 10, the last. What changed: a bill can prove that a card statement is old, which movements are card payments, a month of the checking account without anything (5.2, SP-021); a store that is a link is resolved once (4.2); how the limits and the journeys are measured on the delivered file (6, SP-022); dates counted from 1904 and the stack of the parser (5.1). Contexts, data model, stack, dependencies and delivery did not change; no migration.

**The three questions this document answers**

- **How it is built:** one small application — a modular monolith with three bounded contexts (Importing, Categorization, Reporting) behind one HTTP API, a browser interface, and one embedded database file. Nothing else: no queue, no cache, no second service, because no requirement asks for one.
- **Where it runs:** on the person's own computer, listening only on the loopback address. Delivery is decided: one environment, `local`, on this computer, published by a script (section 8). The `staging` and `production` entries that the configuration template put in `config.yml` do not fit the approved scope — the PRD forbids the product being reachable from another machine before sign-in exists, and sign-in is out of the MVP — and are to be replaced as section 8 proposes.
- **Whether it holds:** yes for the stated figures (5 000 rows per file, 20 000 transactions, one person). The risks are in section 12; the largest is that the files of only one bank have been seen (assumption A1).

---

## 1. Domain

### 1.1 Ubiquitous language

One concept, one name. The English name is used in code, contracts and tables; the pt-PT term is what the interface shows.

| Term (code) | Interface (pt-PT) | Meaning |
|---|---|---|
| Owner | — | The person the data belongs to. The MVP has exactly one, the local owner; every stored record carries its owner so more can exist later. |
| Account | Conta | A bank account the person keeps in the product. Type `checking` (Conta à ordem) or `credit_card` (Cartão de crédito). |
| Statement file | Ficheiro de extrato | The CSV or Excel file downloaded from the bank. Read, never kept. |
| Column mapping | Mapeamento | How to read an account's statement files: header row, date column, description column, amount (one signed column, or debit and credit columns), and whether positive amounts are spending. One per account, replaced as a whole. |
| Proposed mapping | Colunas reconhecidas | The mapping the product suggests from the header names and, for a card, from the signs of the amounts. Never applied without being shown. |
| Mostly money in | — | More than half of the readable, non-zero amounts of a whole file, as they would be stored, are money in: usually a card file or a debit column read the wrong way. Imported only after the person confirms it. |
| Outside the table | Linhas fora da tabela | Lines of a statement file above the header or after the last row: account data, footer. Only counted. |
| Import | Importação | One upload of one statement file into one account: when, file name, how many transactions were added, skipped and rejected. |
| Rejected row | Linha rejeitada | A row of the file that could not be read, with the reason. Shown once, not stored. |
| Duplicate | Movimento já existente | A row equal — same account, movement date, amount and description — to a transaction the account already holds from an **earlier** import. Compared by count: of *m* equal rows in a file, as many are skipped as the account already holds. |
| Transaction | Movimento | One line of a statement: movement date, description, amount. Its facts never change after import. |
| Amount | Montante | Money in euro, held in whole cents. Negative is money out, otherwise money in — in every account type. |
| Direction | Entrada / Saída | `in` or `out`, derived from the sign of the amount. |
| Category | Categoria | Where a transaction is counted. Has a kind and, for spending, a fixed-commitment mark. |
| Kind | Tipo | `income` (Receita), `spending` (Despesa), `internal_transfer` (Transferência interna), or `uncategorized` (the one system category). The kind decides how a category counts in totals. |
| Uncategorized | Por categorizar | The system category for what no rule matches. Cannot be deleted or change kind; can be renamed. Counted by the sign of each transaction. |
| Fixed commitment | Compromisso fixo | Mark on a spending category: bills, installments, loans. |
| Internal transfer | Transferência interna | Money moving between the person's own accounts (card bill payment, own transfers). Not income, not spending. |
| Rule | Regra | "Description contains this text" (ignoring case and accents), for money in, money out or both, giving a category. Origin `starting` or `own`. Its `sequence` is its age: the lowest is the oldest. |
| Held back | — | Said of a rule, for the transactions it matches but an older rule decides. |
| Category assignment | — | The category a transaction currently has and why: `manual` (chosen by hand), `rule` (a rule decided), or `default` (neither). |
| Set by hand | Definida manualmente | An assignment with source `manual`. No rule ever changes it. Choosing the uncategorized category is not one: it gives the transaction back to the rules. |
| Rule proposal | Proposta de regra | The rule offered after a correction, pre-filled with the rule text of the description, editable before confirming. |
| Rule text (of a description) | — | The part of a description that names the place: the first piece without digits after the operation and its number; the whole description when that piece is too short (SP-006 Behavior 1a). "COMPRA 1234 PINGO DOCE GAIA" gives "PINGO DOCE GAIA". |
| Starting data | Categorias e regras iniciais | The categories and rules delivered with the product. Data, not code; copied to the owner on first use and after "delete all". |
| Normalized text | — | Text with case and accents folded, invisible characters dropped and repeated spaces collapsed. Used to compare descriptions, rule texts and category names. |
| Group | Grupo | Transactions whose descriptions are equal after normalizing and removing sequences of digits, except a number that is all that says who was paid (SP-009 Behavior 1a). |
| Account behind | — | An account that stopped at least 7 days before the others and shows signs of still being used: a statement is probably missing. |
| Month | Mês | The calendar month of a transaction's movement date. |
| Summary | Resumo / Relatório mensal | Income, spending and balance for a period, by category, with fixed commitments, internal transfers and the uncategorized remainder. |
| Balance | Receitas menos despesas | Income minus spending of a period, internal transfers left out. Never shown as "Saldo": that is the balance of the bank, which the product does not know. |
| Evolution | Evolução | The same figures month by month. |

### 1.2 Bounded contexts

| Context | Responsibility | Stories |
|---|---|---|
| **Importing** | Accounts, column mappings, reading statement files, duplicates, import history, deleting an import or an account. Owns the facts of every transaction. | S-001, S-002, S-005 (AC-1, AC-2), S-008 |
| **Categorization** | Categories, rules, the category assignment of every transaction, learning from corrections. | S-001 (AC-4, AC-5), S-003, S-004, S-005 (AC-3) |
| **Reporting** | Read-only figures: totals, groups, monthly summary, evolution. Owns no data. | S-001 (AC-6), S-005 (AC-4 to AC-9), S-006, S-007 |

Relations:

```
Importing ──(event: TransactionsImported)──▶ Categorization
    │                                             │
    └────────── read model: categorized transaction ──────────▶ Reporting
```

- Importing is upstream. It knows nothing about categories.
- Categorization reacts to `TransactionsImported` and refers to transactions by identity only.
- Reporting reads one published read model (section 4.3) and never writes.
- **Shared kernel**, deliberately tiny: `Money` (integer cents, euro), `Direction`, `Month`, `OwnerId`, and the `normalize` text function. Nothing else is shared.
- **Data control** (delete all data, show the storage location — S-008 AC-4 to AC-7) is not a context: it is one application service that asks each context to purge its owner's data.

### 1.3 Aggregates and invariants

**Importing**

- **Account** (root; holds its Column mapping)
  - Name is not empty and is unique for the owner. Type is set at creation and does not change.
  - Has zero or one column mapping; a new mapping replaces the old one entirely.
  - A mapping names a date column, a description column and either one amount column or a debit and a credit column — never both forms.
  - Deleting an account removes its mapping, its imports and their transactions.
- **Import** (root; holds its Transactions)
  - Immutable once recorded. `added + skipped + rejected` equals the number of data rows read from the file.
  - Every transaction belongs to exactly one import and one account. Deleting an import removes exactly its transactions, for real.
  - A transaction's date, description and amount are never edited. The description is kept as it came in the file, without surrounding spaces and with repeated spaces reduced to one. Nothing else of the file is kept: not the columns outside the mapping (the row balance included), not the lines outside the table.
  - Duplicates are judged only against transactions of earlier imports of the same account, by count: of *m* equal rows in the file, min(*m*, *n*) are skipped and the rest added, where *n* is how many equal transactions the account holds. On a first import, equal rows inside one file are therefore all kept. The row balance takes no part ([[0012-duplicates-by-count-without-the-row-balance]]).
  - A file that is mostly money in is imported only with the confirmation of the person ([[0016-a-file-that-is-mostly-money-in-is-confirmed]]).
  - An import is all-or-nothing: either every readable row and its category assignment is stored, or nothing is.

**Categorization**

- **Category** (root)
  - Name is unique for the owner, comparing normalized text.
  - `fixed_commitment` can be true only when kind is `spending`.
  - Each owner has exactly one category of kind `uncategorized`; it cannot be deleted and its kind cannot change. It is the only system category: every other one, starting or own, can be renamed, change kind and be deleted.
  - Changing the kind moves nothing: transactions and rules stay, and count by the new kind from the next read. Leaving `spending` clears `fixed_commitment`.
  - A category that holds transactions or rules is deleted only together with a receiving category: its transactions move there, the rules that pointed to it are deleted. The moved transactions are not evaluated again at that moment: those set by hand stay `manual`, the others become `default` until a rule created or changed later matches them; in the uncategorized category all become `default`.
- **Rule** (root)
  - Normalized text has at least 3 characters. Direction is `in`, `out` or `both`. Refers to an existing category.
  - `sequence` is unique for the owner, given at creation (the highest plus one; starting rules in the order of the starting list) and never changes — editing a rule keeps its age.
- **Category assignment** (one per transaction; part of the categorization of that transaction)
  - Every transaction has exactly one assignment, from the moment it is imported.
  - Source `manual` is changed only by the person. Rules never touch it. It protects a category, so never the uncategorized one: choosing that stores `default`, evaluates nothing at that moment, and leaves the transaction to the rules created or changed later ([[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]]).
  - Source `rule` names the rule that decided, and the category is that rule's category.
- **Rule matching** (domain service, pure): a rule matches a transaction when the transaction's normalized description contains the rule's normalized text and the direction fits. Among matching rules the **oldest** decides — the lowest `sequence` — whatever the length of the texts ([[0011-rule-precedence-the-oldest-rule-wins]]). No match gives the uncategorized category with source `default`.
- **Re-evaluation policy**: after a rule is created, changed or deleted, every transaction the rule matches now or decided before, and that is not set by hand, is evaluated again against all current rules. A transaction the rule matches that an older rule decides is *held back*, and is reported as such.

**Reporting** has no aggregates. Its rules are calculations (section 5.2), each a pure function of the read model.

### 1.4 Domain events

Events are facts in the past tense, raised by a use case after it succeeds. They carry identifiers and counts, never descriptions or amounts.

| Event | Raised by | Consumed by |
|---|---|---|
| `TransactionsImported` | Importing, when an import is stored | Categorization: assigns a category to each new transaction, in the same unit of work |
| `ImportDeleted`, `AccountDeleted` | Importing | Log only (assignments disappear with their transactions) |
| `CategoryCorrected`, `RuleCreated`, `RuleChanged`, `RuleDeleted`, `CategoryDeleted` | Categorization | Log only |
| `AllDataDeleted` | Data control | Log only |

Only the first has a subscriber. The others exist because they are the audit lines of the log (section 5, observability), not as machinery.

---

## 2. Structure

### 2.1 Layers and the dependency rule

```
            ┌────────────────────────────────────────────┐
 adapters   │ HTTP API · statement readers · store · UI  │
            └───────────────┬────────────────────────────┘
                            ▼
 application     use cases + the ports they need
                            ▼
 domain          aggregates, value objects, domain services
```

- Dependencies point inward only. Domain and application import no framework, no database driver, no file-format library and no HTTP type.
- One process, three modules (one per context) plus the shared kernel and the data-control service. A module reaches another only through a published port or the event — never its internals, never its tables.
- The process keeps no state between requests; all state is in the store. This is what lets it become a hosted service later without redesign.
- The interface is a separate adapter that talks to the application only through the HTTP contract in section 3.

### 2.2 Modules and their ports

| Module | Exposes (driving ports — use cases) | Requires (driven ports) |
|---|---|---|
| `importing` | `CreateAccount`, `ListAccounts`, `DeleteAccount`, `PreviewStatementFile`, `ImportStatementFile`, `ListImports`, `DeleteImport`, `PurgeOwner` | `StatementReader` (bytes → rows of cells, per file format), `AccountRepository`, `ImportRepository`, `EventPublisher`, `Clock`, `IdGenerator` |
| `categorization` | `CorrectCategory`, `PreviewRule`, `CreateRule`, `ChangeRule`, `DeleteRule`, `ListRules`, `CreateCategory`, `ChangeCategory`, `DeleteCategory`, `ListCategories`, `AssignCategories` (event handler), `PurgeOwner` (purge, then load starting data) | `CategoryRepository`, `RuleRepository`, `AssignmentRepository`, `TransactionLookup` (description and direction of transactions, by identity or by text — provided by Importing), `StartingDataSource`, `Clock`, `IdGenerator` |
| `reporting` | `ListTransactions`, `GetSummary`, `GetEvolution`, `ListGroups`, `ListMonthsWithData` | `CategorizedTransactionReader` (the read model) |
| `datacontrol` | `DeleteAllData`, `GetStorageLocation` | the two `PurgeOwner` ports, `StorageInfo` |
| `shared` | `Money`, `Direction`, `Month`, `OwnerId`, `normalize` | — |

Cross-cutting ports provided by the composition root: `CurrentOwner` (who is asking — in the MVP always the local owner; later the signed-in user), `UnitOfWork` (one atomic change), `Settings` (address, port, storage location, limits — from the environment, never from code).

---

## 3. Contracts

### 3.1 Conventions

- Base path `/api`. JSON, UTF-8. The server sends no interface text: it sends data and stable error codes; all pt-PT wording lives in the interface. The one exception is what the process prints in the terminal it was started from, kept in one module.
- Money is an integer number of cents (`*_cents`), never a decimal. Dates are `YYYY-MM-DD`, months `YYYY-MM`, instants are UTC ISO 8601.
- Lists that can grow are paginated with `limit` (default 50, maximum 200) and `offset`.
- Errors use `application/problem+json` (RFC 9457) with a `code` the interface translates.
- The statement file travels as `multipart/form-data`, twice: once to preview, once to import. The server keeps nothing between the two ([[0005-statement-file-read-in-memory-and-sent-twice]]).
- **Start-up token (F1).** Every request under `/api` except `GET /api/health` carries `Authorization: Bearer <token>`, the token generated when the process started. Without it, or with a wrong one, the answer is `401` with code `session_required` and no other information ([[0010-start-up-token-on-the-loopback-api]]). `/api/health` answers only "up" and exposes no data.
- **Nothing derived from a description travels in an address (F4).** Query parameters are only opaque identifiers, months, enumerated values, booleans and integers — never free text. Search text stays in the interface's memory; text that must reach the server goes in a request body. The contract test fails on a query parameter of free-text type. Screen addresses in the interface follow the same rule.
- **Bounds (F10).** Every free-text field has a `maxLength`. Request bodies are limited per route: the two upload routes accept the file-size limit plus 64 kB, at most 4 multipart parts, and a `mapping` part of at most 4 kB; every other route accepts at most 16 kB and only `Content-Type: application/json`. `file_name` is reduced to its base name, control characters are removed and it is cut at 255 characters before it is stored.
- **No documentation interface is served (F11).** The running product has no `/api/openapi.json` and no documentation page; the generated document exists only inside the contract test.
- The contract below is the source of truth for back end and front end. The foundation spec places it in the repository as `contracts/openapi.yaml`; a test fails when the running API and the file disagree.

### 3.2 HTTP API (OpenAPI 3.1)

```yaml
openapi: 3.1.0
info: { title: Bank Classifier API, version: 1.0.0 }
servers: [{ url: /api }]
paths:
  /health:
    get: { operationId: getHealth, responses: { '200': { description: Process and store are up } } }

  /session:
    get: { operationId: checkSession, description: 'Answers whether the start-up token sent is valid; the interface calls it once when it loads', responses: { '204': { description: The token is valid }, '401': { $ref: '#/components/responses/Problem' } } }

  /accounts:
    get:
      operationId: listAccounts
      responses: { '200': { content: { application/json: { schema: { type: array, items: { $ref: '#/components/schemas/Account' } } } } } }
    post:
      operationId: createAccount
      requestBody: { content: { application/json: { schema: { $ref: '#/components/schemas/AccountInput' } } } }
      responses: { '201': { content: { application/json: { schema: { $ref: '#/components/schemas/Account' } } } }, '409': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
  /accounts/{accountId}:
    delete:
      operationId: deleteAccount
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/RemovedCount' } } } }, '404': { $ref: '#/components/responses/Problem' } }

  /imports/preview:
    post:
      operationId: previewStatementFile
      description: Reads the file and returns what is needed to map it. Stores nothing.
      requestBody: { content: { multipart/form-data: { schema: { $ref: '#/components/schemas/StatementUpload' } } } }
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/ImportPreview' } } } }, '404': { $ref: '#/components/responses/Problem' }, '413': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
  /imports:
    get:
      operationId: listImports
      parameters: [{ $ref: '#/components/parameters/limit' }, { $ref: '#/components/parameters/offset' }]
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/ImportPage' } } } } }
    post:
      operationId: importStatementFile
      description: Imports the file with the mapping sent, or with the remembered mapping when none is sent. A mapping that was sent replaces the remembered one.
      requestBody: { content: { multipart/form-data: { schema: { $ref: '#/components/schemas/StatementUpload' } } } }
      responses: { '201': { content: { application/json: { schema: { $ref: '#/components/schemas/ImportResult' } } } }, '404': { $ref: '#/components/responses/Problem' }, '409': { $ref: '#/components/responses/Problem' }, '413': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
  /imports/{importId}:
    delete:
      operationId: deleteImport
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/RemovedCount' } } } }, '404': { $ref: '#/components/responses/Problem' } }

  /transactions:
    get:
      operationId: listTransactions
      description: The transactions behind any figure. `sum_cents` is the sum of all that match, not of the page.
      parameters:
        - { name: account_id, in: query, schema: { $ref: '#/components/schemas/Id' } }
        - { name: from, in: query, schema: { $ref: '#/components/schemas/Month' } }
        - { name: to, in: query, schema: { $ref: '#/components/schemas/Month' } }
        - { name: category_id, in: query, schema: { $ref: '#/components/schemas/Id' } }
        - { name: direction, in: query, schema: { $ref: '#/components/schemas/Direction' } }
        - { name: group_id, in: query, description: 'The id of any transaction of the group (F4): the list is limited to the transactions whose group is the same as that transaction''s', schema: { $ref: '#/components/schemas/Id' } }
        - { name: fixed_commitment, in: query, schema: { type: boolean } }
        - { name: order, in: query, description: 'most_repeated: the largest sets with the same rule text and direction first', schema: { enum: [newest, most_repeated], default: newest } }
        - { name: counted_as, in: query, description: 'The transactions behind a total: income (income categories and uncategorized money in), spending (spending categories and uncategorized money out), counted (both), internal_transfer', schema: { enum: [income, spending, counted, internal_transfer] } }
        - { $ref: '#/components/parameters/limit' }
        - { $ref: '#/components/parameters/offset' }
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/TransactionPage' } } } } }
  /transactions/{transactionId}/category:
    put:
      operationId: correctCategory
      requestBody: { content: { application/json: { schema: { type: object, required: [category_id], properties: { category_id: { type: string } } } } } }
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/Correction' } } } }, '404': { $ref: '#/components/responses/Problem' } }

  /categories:
    get:
      operationId: listCategories
      responses: { '200': { content: { application/json: { schema: { type: array, items: { $ref: '#/components/schemas/Category' } } } } } }
    post:
      operationId: createCategory
      requestBody: { content: { application/json: { schema: { $ref: '#/components/schemas/CategoryInput' } } } }
      responses: { '201': { content: { application/json: { schema: { $ref: '#/components/schemas/Category' } } } }, '409': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
  /categories/{categoryId}:
    patch:
      operationId: changeCategory
      requestBody: { content: { application/json: { schema: { $ref: '#/components/schemas/CategoryChange' } } } }
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/Category' } } } }, '409': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
    delete:
      operationId: deleteCategory
      parameters: [{ name: move_to, in: query, required: true, schema: { $ref: '#/components/schemas/Id' } }]
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/CategoryDeletion' } } } }, '409': { $ref: '#/components/responses/Problem' } }

  /rules:
    get:
      operationId: listRules
      description: Ordered by sequence, oldest first — the order in which rules win. Search by text is done by the interface over the loaded list; no text is sent in the address (F4).
      parameters: [{ name: category_id, in: query, schema: { $ref: '#/components/schemas/Id' } }, { $ref: '#/components/parameters/limit' }, { $ref: '#/components/parameters/offset' }]
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/RulePage' } } } } }
    post:
      operationId: createRule
      requestBody: { content: { application/json: { schema: { $ref: '#/components/schemas/RuleInput' } } } }
      responses: { '201': { content: { application/json: { schema: { $ref: '#/components/schemas/RuleOutcome' } } } }, '422': { $ref: '#/components/responses/Problem' } }
  /rules/preview:
    post:
      operationId: previewRule
      description: What a rule with this text and direction would match, take and leave with older rules. Changes nothing. Without rule_id the candidate is the newest rule; with it, the candidate is evaluated at the age of that rule.
      requestBody: { content: { application/json: { schema: { type: object, required: [text, direction], properties: { text: { type: string, minLength: 3, maxLength: 100 }, direction: { $ref: '#/components/schemas/RuleDirection' }, category_id: { type: string, description: Optional; a rule to the uncategorized category is refused }, rule_id: { $ref: '#/components/schemas/Id' } } } } } }
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/RulePreview' } } } }, '404': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
  /rules/{ruleId}:
    patch:
      operationId: changeRule
      requestBody: { content: { application/json: { schema: { $ref: '#/components/schemas/RuleChange' } } } }
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/RuleOutcome' } } } }, '404': { $ref: '#/components/responses/Problem' }, '422': { $ref: '#/components/responses/Problem' } }
    delete:
      operationId: deleteRule
      responses: { '200': { content: { application/json: { schema: { type: object, required: [changed_count], properties: { changed_count: { type: integer } } } } } }, '404': { $ref: '#/components/responses/Problem' } }

  /reports/months:
    get:
      operationId: listMonthsWithData
      parameters: [{ name: account_id, in: query, schema: { $ref: '#/components/schemas/Id' } }]
      responses: { '200': { content: { application/json: { schema: { type: array, items: { $ref: '#/components/schemas/Month' } } } } } }
  /reports/summary:
    get:
      operationId: getSummary
      description: Figures for a period. Without from/to it covers everything imported; with from = to it is the monthly report.
      parameters: [{ name: from, in: query, schema: { $ref: '#/components/schemas/Month' } }, { name: to, in: query, schema: { $ref: '#/components/schemas/Month' } }, { name: account_id, in: query, schema: { $ref: '#/components/schemas/Id' } }]
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/Summary' } } } } }
  /reports/evolution:
    get:
      operationId: getEvolution
      description: One point per month in the range, months without transactions included as zero. Default range is the last 12 months with data.
      parameters: [{ name: from, in: query, schema: { $ref: '#/components/schemas/Month' } }, { name: to, in: query, schema: { $ref: '#/components/schemas/Month' } }, { name: account_id, in: query, schema: { $ref: '#/components/schemas/Id' } }, { name: category_id, in: query, schema: { $ref: '#/components/schemas/Id' } }]
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/Evolution' } } } } }
  /reports/groups:
    get:
      operationId: listGroups
      description: Groups ordered by total, largest first. Internal transfers are never included.
      parameters: [{ name: from, in: query, schema: { $ref: '#/components/schemas/Month' } }, { name: to, in: query, schema: { $ref: '#/components/schemas/Month' } }, { name: account_id, in: query, schema: { $ref: '#/components/schemas/Id' } }, { name: direction, in: query, required: true, schema: { $ref: '#/components/schemas/Direction' } }, { $ref: '#/components/parameters/limit' }, { $ref: '#/components/parameters/offset' }]
      responses: { '200': { content: { application/json: { schema: { $ref: '#/components/schemas/GroupPage' } } } } }

  /settings/storage:
    get:
      operationId: getStorageLocation
      responses: { '200': { content: { application/json: { schema: { type: object, required: [location], properties: { location: { type: string }, folder_readable_by_others: { type: boolean, description: 'F8: shown as a warning in the settings screen' } } } } } } }
  /data/deletion:
    post:
      operationId: deleteAllData
      requestBody: { content: { application/json: { schema: { type: object, required: [confirmed], properties: { confirmed: { const: true } } } } } }
      responses: { '204': { description: Everything of the owner was removed and the starting data loaded again } }

components:
  parameters:
    limit: { name: limit, in: query, schema: { type: integer, minimum: 1, maximum: 200, default: 50 } }
    offset: { name: offset, in: query, schema: { type: integer, minimum: 0, default: 0 } }
  responses:
    Problem: { description: Error, content: { application/problem+json: { schema: { $ref: '#/components/schemas/Problem' } } } }
  schemas:
    Id: { type: string, format: uuid }
    Month: { type: string, pattern: '^\d{4}-(0[1-9]|1[0-2])$' }
    Direction: { enum: [in, out] }
    RuleDirection: { enum: [in, out, both] }
    AccountType: { enum: [checking, credit_card] }
    CategoryKind: { enum: [income, spending, internal_transfer, uncategorized] }
    AssignmentSource: { enum: [manual, rule, default] }
    Problem:
      type: object
      required: [type, title, status, code]
      properties:
        type: { type: string }
        title: { type: string }
        status: { type: integer }
        code: { type: string, description: 'Stable code the interface translates: session_required, request_refused, file_too_large, file_not_readable, file_type_not_accepted, layout_changed, mapping_required, mapping_invalid, header_missing, debit_credit_columns, no_readable_rows, money_in_unconfirmed, name_taken, rule_text_too_short, category_protected, not_found, validation_failed, unexpected_error' }
        details: { type: object }
    RemovedCount: { type: object, required: [removed_transactions], properties: { removed_transactions: { type: integer } } }
    AccountInput: { type: object, required: [name, type], properties: { name: { type: string, minLength: 1, maxLength: 80 }, type: { $ref: '#/components/schemas/AccountType' } } }
    Account:
      type: object
      required: [id, name, type, has_mapping, transaction_count]
      properties: { id: { type: string }, name: { type: string }, type: { $ref: '#/components/schemas/AccountType' }, has_mapping: { type: boolean }, transaction_count: { type: integer } }
    ColumnMapping:
      type: object
      required: [header_row, date_column, description_column, amount_mode, positive_is_spending]
      properties:
        header_row: { type: integer, minimum: 1, description: Row number of the header in the file; rows above it are ignored }
        date_column: { type: string, maxLength: 200, description: Header text of the column }
        description_column: { type: string, maxLength: 200 }
        amount_mode: { enum: [signed, debit_credit] }
        amount_column: { type: string, maxLength: 200 }
        debit_column: { type: string, maxLength: 200 }
        credit_column: { type: string, maxLength: 200 }
        positive_is_spending: { type: boolean, description: 'Only with amount_mode signed: positive amounts in the file are money out' }
    StatementUpload:
      type: object
      required: [account_id, file]
      properties:
        account_id: { type: string }
        file: { type: string, format: binary, description: 'CSV, .xlsx or .xls, at most the configured size limit' }
        mapping: { type: string, maxLength: 4096, description: JSON text of a ColumnMapping; omitted to use the remembered mapping }
        header_row: { type: integer, description: 'Preview only: the row the person indicated as the header' }
        money_in_confirmed: { type: boolean, description: 'Import only: the person confirmed a file that is mostly money in; without it such a file is refused with money_in_unconfirmed' }
    ImportPreview:
      type: object
      required: [file_kind, header_row, columns, sample_rows, ignored_line_count, layout_changed]
      properties:
        file_kind: { enum: [csv, xlsx, xls] }
        header_row: { type: integer }
        columns: { type: array, items: { type: string } }
        sample_rows: { type: array, items: { type: array, items: { type: string } }, description: First data rows as text }
        ignored_line_count: { type: integer, description: 'Lines with content outside the table; their text is never returned' }
        proposed_mapping: { $ref: '#/components/schemas/ColumnMapping', description: 'Present when the header names are recognised and no remembered mapping applies' }
        header_candidates: { type: array, maxItems: 20, description: 'Rows that could be the header; every digit replaced by a bullet', items: { type: object, required: [row_number, cells], properties: { row_number: { type: integer }, cells: { type: array, items: { type: string } } } } }
        remembered_mapping: { $ref: '#/components/schemas/ColumnMapping' }
        layout_changed: { type: boolean, description: A remembered mapping exists and a mapped column is missing }
        mostly_money_in: { type: boolean, description: 'Of the whole file, with the mapping that applies; present with interpreted_rows' }
        readable_row_count: { type: integer, description: 'Of the whole file; present with interpreted_rows' }
        interpreted_rows:
          description: Present when a mapping applies (sent, remembered or proposed); how the first rows will be read
          type: array
          items: { type: object, properties: { row_number: { type: integer }, movement_date: { type: string, format: date }, description: { type: string }, amount_cents: { type: integer }, direction: { $ref: '#/components/schemas/Direction' }, reject_reason: { type: string } } }
    Import:
      type: object
      required: [id, account_id, account_name, file_name, imported_at, added_count, skipped_count, rejected_count, transaction_count]
      properties: { id: { type: string }, account_id: { type: string }, account_name: { type: string }, file_name: { type: string }, imported_at: { type: string, format: date-time }, added_count: { type: integer }, skipped_count: { type: integer }, rejected_count: { type: integer }, transaction_count: { type: integer, description: Transactions of this import that exist now } }
    ImportPage: { type: object, required: [items, total_count], properties: { items: { type: array, items: { $ref: '#/components/schemas/Import' } }, total_count: { type: integer } } }
    ImportResult:
      type: object
      required: [import, mapping_used, rejected_rows]
      properties:
        import: { $ref: '#/components/schemas/Import' }
        mapping_used: { $ref: '#/components/schemas/ColumnMapping' }
        rejected_rows: { type: array, items: { type: object, required: [row_number, reason, cells], properties: { row_number: { type: integer }, reason: { enum: [date_unreadable, amount_unreadable, description_missing, debit_and_credit_both_filled] }, cells: { type: array, items: { type: string } } } } }
    Transaction:
      type: object
      required: [id, account_id, account_name, movement_date, description, amount_cents, direction, category_id, category_name, category_kind, source]
      properties: { id: { type: string }, account_id: { type: string }, account_name: { type: string }, import_id: { type: string }, movement_date: { type: string, format: date }, description: { type: string }, amount_cents: { type: integer }, direction: { $ref: '#/components/schemas/Direction' }, category_id: { type: string }, category_name: { type: string }, category_kind: { $ref: '#/components/schemas/CategoryKind' }, source: { $ref: '#/components/schemas/AssignmentSource' } }
    TransactionPage: { type: object, required: [items, total_count, sum_cents], properties: { items: { type: array, items: { $ref: '#/components/schemas/Transaction' } }, total_count: { type: integer }, sum_cents: { type: integer } } }
    Correction:
      type: object
      required: [transaction]   # rule_proposal is absent when the category is "Por categorizar"
      properties:
        transaction: { $ref: '#/components/schemas/Transaction' }
        rule_proposal: { type: object, required: [text, direction, preview], properties: { text: { type: string }, direction: { $ref: '#/components/schemas/RuleDirection' }, preview: { $ref: '#/components/schemas/RulePreview' } } }
    HeldBack: { type: object, description: Matching transactions that one older rule decides, required: [rule_id, text, category_id, category_name, transaction_count], properties: { rule_id: { type: string }, text: { type: string }, category_id: { type: string }, category_name: { type: string }, transaction_count: { type: integer } } }
    RulePreview: { type: object, description: 'Transactions set by hand are never counted; match_count = applies_count + the sum of held_back', required: [match_count, applies_count, examples, held_back], properties: { match_count: { type: integer }, applies_count: { type: integer }, released_count: { type: integer, description: 'With rule_id only: movements the rule decides now and would not any more' }, examples: { type: array, maxItems: 5, description: 'Distinct descriptions that would change, the most numerous first', items: { type: object, required: [description, count], properties: { description: { type: string }, count: { type: integer } } } }, held_back: { type: array, description: Oldest rule first, items: { $ref: '#/components/schemas/HeldBack' } } } }
    CategoryInput: { type: object, required: [name, kind], properties: { name: { type: string, minLength: 1, maxLength: 60 }, kind: { enum: [income, spending, internal_transfer] }, fixed_commitment: { type: boolean, default: false } } }
    CategoryChange: { type: object, properties: { name: { type: string, minLength: 1, maxLength: 60 }, kind: { enum: [income, spending, internal_transfer] }, fixed_commitment: { type: boolean } } }
    Category:
      type: object
      required: [id, name, kind, fixed_commitment, is_system, transaction_count, rule_count]
      properties: { id: { type: string }, name: { type: string }, kind: { $ref: '#/components/schemas/CategoryKind' }, fixed_commitment: { type: boolean }, is_system: { type: boolean }, transaction_count: { type: integer }, rule_count: { type: integer } }
    CategoryDeletion: { type: object, required: [moved_transactions, deleted_rules], properties: { moved_transactions: { type: integer }, deleted_rules: { type: array, items: { $ref: '#/components/schemas/Rule' } } } }
    RuleInput: { type: object, required: [text, direction, category_id], properties: { text: { type: string, minLength: 3, maxLength: 100 }, direction: { $ref: '#/components/schemas/RuleDirection' }, category_id: { type: string } } }
    RuleChange: { type: object, properties: { text: { type: string, minLength: 3, maxLength: 100 }, direction: { $ref: '#/components/schemas/RuleDirection' }, category_id: { type: string } } }
    Rule:
      type: object
      required: [id, text, direction, category_id, category_name, origin, sequence, decided_count]
      properties: { id: { type: string }, text: { type: string }, direction: { $ref: '#/components/schemas/RuleDirection' }, category_id: { type: string }, category_name: { type: string }, origin: { enum: [starting, own] }, sequence: { type: integer, minimum: 1, description: Age - the lowest is the oldest and wins }, decided_count: { type: integer, description: Transactions whose category comes from this rule } }
    RulePage: { type: object, required: [items, total_count], properties: { items: { type: array, items: { $ref: '#/components/schemas/Rule' } }, total_count: { type: integer } } }
    RuleOutcome: { type: object, required: [rule, changed_count, held_back], properties: { rule: { $ref: '#/components/schemas/Rule' }, changed_count: { type: integer, description: Transactions whose category changed }, left_by_hand: { type: object, description: 'After a change: movements set by hand that stay where the rule had put them; also in the answer of deleteRule', required: [transaction_count, examples] }, held_back: { type: array, description: Oldest rule first; empty when nothing is held back, items: { $ref: '#/components/schemas/HeldBack' } } } }
    CategoryTotal:
      type: object
      required: [category_id, category_name, category_kind, total_cents, share_basis_points, transaction_count, fixed_commitment]
      properties: { category_id: { type: string }, category_name: { type: string }, category_kind: { $ref: '#/components/schemas/CategoryKind' }, total_cents: { type: integer }, share_basis_points: { type: integer, description: 'Share of the side total; the shares of one side add up to exactly 10000' }, transaction_count: { type: integer }, fixed_commitment: { type: boolean } }
    Group:
      type: object
      required: [group_id, name, rule_text, transaction_count, total_cents, average_cents]
      properties: { group_id: { $ref: '#/components/schemas/Id', description: 'Opaque: the id of one transaction of the group. Pass it as group_id to /transactions (F4)' }, name: { type: string }, rule_text: { type: string, description: 'Text for a rule that matches the transactions of the group' }, transaction_count: { type: integer }, total_cents: { type: integer }, average_cents: { type: integer }, category_id: { type: string, description: Absent when the group spans more than one category }, category_name: { type: string } }
    GroupPage: { type: object, required: [items, total_count], properties: { items: { type: array, items: { $ref: '#/components/schemas/Group' } }, total_count: { type: integer } } }
    Summary:
      type: object
      required: [income_cents, spending_cents, balance_cents, income_by_category, spending_by_category, fixed_commitments_cents, other_spending_cents, internal_transfers, uncategorized, top_spending_groups]
      properties:
        from: { $ref: '#/components/schemas/Month' }
        to: { $ref: '#/components/schemas/Month' }
        first_movement_date: { type: string, format: date, description: 'Of the oldest transaction in scope, internal transfers included; absent when there is none' }
        last_movement_date: { type: string, format: date, description: 'Of the newest; absent when there is none' }
        income_cents: { type: integer }
        spending_cents: { type: integer }
        balance_cents: { type: integer }
        income_by_category: { type: array, items: { $ref: '#/components/schemas/CategoryTotal' } }
        spending_by_category: { type: array, items: { $ref: '#/components/schemas/CategoryTotal' } }
        fixed_commitments_cents: { type: integer }
        other_spending_cents: { type: integer }
        fixed_commitments_share_of_income_basis_points: { type: integer, description: Absent when income is zero }
        internal_transfers: { type: object, required: [transaction_count, in_cents, out_cents], properties: { transaction_count: { type: integer }, in_cents: { type: integer }, out_cents: { type: integer } } }
        uncategorized: { type: object, required: [transaction_count, in_cents, out_cents], properties: { transaction_count: { type: integer }, in_cents: { type: integer }, out_cents: { type: integer } } }
        top_spending_groups: { type: array, maxItems: 10, items: { $ref: '#/components/schemas/Group' } }
    AccountBehind: { type: object, required: [account_id, account_name, account_type, last_movement_date, in_doubt_from], description: 'In Summary and in Evolution as accounts_behind, always there, empty with an account asked (SP-020)', properties: { account_id: { $ref: '#/components/schemas/Id' }, account_name: { type: string }, account_type: { enum: [checking, credit_card] }, last_movement_date: { type: string, format: date }, in_doubt_from: { $ref: '#/components/schemas/Month' } } }
    Evolution:
      type: object
      required: [points]
      properties:
        category_id: { type: string }
        first_movement_date: { type: string, format: date, description: 'Of the range and account; absent when there is none' }
        last_movement_date: { type: string, format: date }
        older_card_payments: { type: object, description: 'As in Summary, for the range' }
        points:
          type: array
          items:
            type: object
            required: [month, income_cents, spending_cents, balance_cents]
            properties: { month: { $ref: '#/components/schemas/Month' }, income_cents: { type: integer }, spending_cents: { type: integer }, balance_cents: { type: integer }, category_total_cents: { type: integer }, category_change_cents: { type: integer }, category_change_basis_points: { type: integer, description: Absent when the previous month is zero } }
```

### 3.3 Event contract (in-process)

```yaml
TransactionsImported:
  type: object
  required: [owner_id, account_id, import_id, transaction_ids, occurred_at]
  properties:
    owner_id: { type: string }
    account_id: { type: string }
    import_id: { type: string }
    transaction_ids: { type: array, items: { type: string } }
    occurred_at: { type: string, format: date-time }
```

Delivered synchronously, in the unit of work of the import. The handler is idempotent (assigning again gives the same result), so the same contract can be carried by a queue later without change.

### 3.4 Starting data contract

The starting categories and rules are one data file read through `StartingDataSource`:

```yaml
type: object
required: [categories, rules]
properties:
  categories:
    type: array
    items: { type: object, required: [key, name, kind], properties: { key: { type: string }, name: { type: string }, kind: { enum: [income, spending, internal_transfer, uncategorized] }, fixed_commitment: { type: boolean } } }
  rules:
    type: array
    items: { type: object, required: [text, direction, category_key], properties: { text: { type: string }, direction: { enum: [in, out, both] }, category_key: { type: string } } }
```

The order of `rules` is meaningful: it becomes their `sequence`, so the earlier rule wins. A specific rule is placed before a general one; a test fails when a rule contains the text of an earlier rule that covers its direction, because it could never apply.

Its content is PRD section 9 plus the rules of SP-002, written from the wording of real exports and from widely known merchants; no catch-all rule and nothing specific to a person. A second data file, `column-names.pt-PT.json`, holds the header names used to propose a mapping; it is read by Importing and not copied to the owner.

---

## 4. Data

### 4.1 Conceptual model and ownership

```
Owner 1─* Account 1─0..1 ColumnMapping            ┐
          Account 1─* Import 1─* Transaction      ┘ owned by Importing

Owner 1─* Category 1─* Rule                        ┐
Transaction 1─1 CategoryAssignment *─1 Category   ├ owned by Categorization
            CategoryAssignment *─0..1 Rule        ┘
```

| Record | Owner context | Fields |
|---|---|---|
| `account` | Importing | id, owner_id, name, normalized_name, type, created_at |
| `column_mapping` | Importing | account_id, header_row, date_column, description_column, amount_mode, amount_column, debit_column, credit_column, positive_is_spending, updated_at |
| `import` | Importing | id, owner_id, account_id, file_name, imported_at, added_count, skipped_count, rejected_count |
| `transaction` | Importing | id, owner_id, account_id, import_id, row_number, movement_date, description, normalized_description, amount_cents |
| `category` | Categorization | id, owner_id, name, normalized_name, kind, fixed_commitment, is_system |
| `rule` | Categorization | id, owner_id, text, normalized_text, direction, category_id, origin, sequence (unique per owner), created_at |
| `category_assignment` | Categorization | transaction_id, category_id, source, rule_id |

### 4.2 Rules for the data

- Every record carries `owner_id` or hangs from one that does; every query filters by the current owner. The MVP has one owner; a second needs no schema change.
- Identifiers are opaque generated strings (UUID), never sequential numbers shown to the person.
- Money is an integer number of cents. No floating point anywhere between the file and the screen.
- `normalized_description` is derived once at import from an immutable description, so it has no invalidation rule. Totals, groups and reports are **never stored**: they are calculated from the transactions on every read ([[0006-figures-calculated-on-read]]).
- Deletion is real: no "inactive" flag anywhere. An assignment cannot outlive its transaction (enforced by the store). Every deletion overwrites what it removes (`secure_delete` is on for the connection), the journal is a rollback journal — no second file holds recent data — and after "delete all" the store is also compacted ([[0003-embedded-relational-store-money-in-cents]]; F8).
- Rejected rows and the statement file are never written to the store.
- Schema changes are numbered, forward-only migration scripts applied at start-up, reviewed as plain SQL. **Before a pending migration is applied to a store that already exists, the store file is copied beside it** (`<store>.before-migration`, same folder, owner-only permissions, one generation: replaced by the next copy, removed by "delete all"). A migration that fails leaves the store as it was and the process does not start (F5). Rules of the runner, built by SP-015 before any second migration:
  - **One transaction for all that is pending**, so the store is never half updated and a repeated start copies the same original again.
  - **Foreign keys are off while migrations run, and checked before the commit.** With them on, dropping a parent table to rebuild it deletes its dependents through `ON DELETE CASCADE`, without an error; and the setting is ignored inside a transaction, so a migration file cannot protect itself. The runner turns them off before the transaction, runs `PRAGMA foreign_key_check` after each migration, refuses the update when it finds a row, and turns them on again. Consequence for who writes a migration: a `DELETE` in it cascades to nothing, so dependents are deleted explicitly; a table is rebuilt as new table, copy, drop, rename, with its indexes and the views that read it dropped before and created again.
  - **`cache_spill` is off for the whole connection** (since cycle 06; before, only while migrations ran), and a migration file holds no `BEGIN`, `COMMIT` or `ROLLBACK`; a test refuses one that does. With the cache allowed to spill, an update that was undone could leave copies of data in free pages of the file (measured in T-044, cycle 05). A `COMMIT` inside a file would end the single transaction early.
  - **The store keeps no free pages** (`auto_vacuum = FULL`). With them, a commit that failed after a deletion left the movements of a cut import in the file, out of sight (measured in cycle 06, C13). A store made without it is rewritten once, at the first start of a version that has the setting. A migration that rebuilds `imports` copies it in `rowid` order, because the history uses that order for imports of the same second.
  - **Nothing past the end of the store.** SQLite cuts the file after the journal is gone, so a process killed in between leaves deleted rows after the end. At each start, once SQLite has read the store, a file longer than its pages is cut and synchronized (C15, SP-018).
  - **A store with a migration this program does not know is refused** (`store_newer_than_program`), untouched.
  - **The copy goes with the first deletion.** Deleting an import or an account first removes the copy, and stops if it cannot: it would keep what the product says it does not have (C14, SP-018). That update can then no longer be undone with it.
  - Every migration comes with a test that applies it to a store holding accounts, imports, transactions and assignments, and compares the rows of every table and the sum of the amounts before and after.
  - The log says which migration failed and the code of the failure behind it.
- A store file that is a link is resolved once, before the journal and the copy are looked for beside it (C26, SP-021 Behavior 4).
- The store file, its journal and the pre-migration copy are owner-only on every system that has such permissions: created so, and set so again at every opening (C7). At start-up the process takes the **default** folder back from other accounts (SP-014 Behavior 7; one chosen by the person is never changed), checks the folder and reports — as a code in the log, path excluded, and in the settings screen — when it is readable by other accounts. The settings screen tells the person not to keep the store in a folder that is synchronised to a cloud service (F8).

### 4.3 Read model published to Reporting

`categorized_transaction` — one row per transaction: transaction id, owner, account id and name, account type, import id, movement date, month, description, normalized description, amount in cents, direction, category id, name, kind and fixed-commitment mark, assignment source. It is the only thing Reporting reads. It is a contract between the three contexts: a change to it is a change to all of them. The row number, which orders the movements of a day, is still taken from `transactions`: it joins this read model with the next migration, whenever one is needed for another reason (SP-004, T-013).

---

## 5. Quality attributes

| Attribute | Requirement (PRD §6–7) | How the design meets it |
|---|---|---|
| Simplicity | Small project | One deployable, one store file, three modules. No queue, cache, background worker, ORM, state library or chart library. |
| Accuracy | Totals equal the bank's lines to the cent | Integer cents end to end; parsing of amounts is one pure, heavily tested function; figures calculated on read from the same rows the list shows, so a figure and the transactions behind it cannot disagree (S-007 AC-8). |
| Performance | 5 000 rows in < 10 s; any report in < 2 s with 20 000 transactions | The whole file is read in memory and written in one unit of work. Rule matching is a substring test over normalized text: 5 000 rows × a few hundred rules is well under a second. Reports aggregate at most 20 000 rows per request; indexes on (owner, account, movement date) and on the assignment's category. A performance test with these volumes is written with the first spec that has both an import and a report (SP-004) so the targets are measured, not assumed. |
| Scalability | Publishable later (PRD §6) | Stateless process; owner on every record; `CurrentOwner` port; store behind repository ports; settings from the environment; the import use case is the one place that would move behind a queue. None of this is built beyond the seam. |
| Offline / privacy | SR-1, offline | The interface is served by the local process with every asset bundled; a content security policy allows only the application's own origin; there is no outbound call anywhere in the code. An end-to-end test runs with the network blocked and fails on any request to another host (S-001 AC-10). |
| Availability | Local tool | No target. The store is one file the person can copy; a failed import leaves nothing behind (atomic). A stop finishes within 5 seconds whatever clients do: running requests get that long, a second interrupt ends the process at once, and an import cut off is rolled back. |
| Localisation | pt-PT, `1 234,56 €`, `dd/mm/aaaa` | All text in one message catalogue per language in the interface; formatting of money, dates and months in one module with its own tests. The platform's built-in pt-PT number format does not group four-digit numbers (`1234,56 €`), so the required format is produced by the product's own formatter. |
| Accessibility | WCAG 2.2 AA | Semantic HTML first; every chart is drawn from the same data as a table shown with it; no information by colour alone; automated and keyboard checks per screen (section 6). |
| Observability | Errors diagnosable, logs without personal data (SR-8) | Structured logs to standard output, or to `bank-classifier.log` in the data folder when the program runs in a window (SP-017): event name, identifiers, counts, duration, cause of failure. A single logging function accepts only whitelisted fields, and the **content** of each is constrained too (F3): identifiers are generated ids, counts and positions are numbers, and the cause is one of a closed set of codes (an enumeration) — never a library's error message, never a file name, a path or a `mapping`. Each adapter maps the errors of its library (calamine, csv, serde_json, rusqlite, time) to a code before anything is logged. A panic hook replaces the default one and records only the source file and line. The log test covers a valid file, a file with rejected rows, an unreadable file, an invalid `mapping`, a provoked panic and a constraint failure in the store, and asserts that no byte sequence from the input, the file name or the account name appears on standard output **or standard error** (S-001 AC-11, S-008 AC-6). `GET /api/health` reports process and store. No metrics service: nothing would read it. |
| Errors | Message in pt-PT saying what to do | Stable error codes from the API; the interface owns the wording. Unexpected failures, a panic in a handler included, are answered with `500 unexpected_error`, logged with their cause and shown as a generic message with what to do next. A page whose program has stopped can never work again, because the address and the token change: one place in the interface finds out and says so (SP-003 Behavior 10). A refused start is a code in the log and, in a terminal, a text in pt-PT with what to do (SP-015). A damaged store is one of these refusals: from SP-014 the whole file is checked at each start, before the pre-migration copy. |

### 5.1 Reading statement files

- Accepted: CSV (separator `;`, `,` or tab — detected), `.xlsx`, `.xls`. The type is decided from the content, not only the extension.
- Text encoding, decided from the bytes ([[0014-text-encoding-and-table-found-by-content]]): a byte-order mark decides; without one and without zero bytes, UTF-8 when valid, otherwise Windows-1252; with zero bytes, UTF-16 little or big endian by the side the zeros are on, or refused.
- Table: the header row is found by its names below any account data; without known names it is the line right above the first movement, never a line with four or more digits in a field, and a file without a header is refused. The lines outside the table are dropped by the reader. They hold the account number and balances and never reach an answer, the store or the log.
- Mapping: proposed from the header names, for a card also from the majority of the signs; always shown applied to the first rows before importing. Nothing is proposed when two columns match the same name.
- Rows: one with more fields than is usual in its table, empty ones included, had its columns moved by an unquoted separator and is rejected.
- Sign: a file that is mostly money in needs a confirmation, checked by the server.
- Dates: `dd-mm-aaaa`, `dd/mm/aaaa`, `aaaa-mm-dd`, or a date cell in a spreadsheet.
- Amounts: at most 9 digits before the decimals, so that no sum can overflow (C11, SP-015). The decimal convention is decided **per file** from the whole amount column — if any value has a comma the file uses a decimal comma and points are thousands separators; otherwise the point is the decimal separator. A comma counts as the thousands separator only when a value of the column proves it (`-1,234.56`); a value that keeps two readings is refused (SP-003 Behavior 6, version 4). The preview shows how the first rows will be read, so a wrong reading is visible before importing. Confirmed on real files with a decimal point.
- Limits (settings, not code): file size 10 MB; 50 000 rows; 100 columns; 2 000 characters in one cell; for a spreadsheet also 100 MB uncompressed, 1 000 archive entries and 20 seconds per parse. Only the first worksheet is read. A file over any limit is refused with `file_too_large` (`file_not_readable` for the time limit) and nothing is imported.
- **The limits are measured, not believed (F2).** The uncompressed size is counted by the reader adapter while it decompresses each archive entry itself, stopping at the limit; the sizes and the sheet range a file declares are never trusted. Rows, columns and cell length are checked as cells are read, before any table of the declared size is allocated. How calamine is driven to respect this (its cell-by-cell reader rather than a whole-range load) is verified against the installed source in the Excel spec.
- **What is and is not contained (F2).** A parser that panics is contained: the request fails with `file_not_readable` and the process keeps answering — the release profile keeps `panic = "unwind"`, and a test fails if that changes. A parse that exceeds the time limit fails the request the same way; its thread cannot be stopped and ends when the parser returns or the process is restarted. Memory exhaustion and stack overflow are **not** contained in the MVP: the operating system ends the process, the interface says that the application stopped and that the new address must be opened, and nothing is lost because an import is all-or-nothing. Business tests: an archive that lies about its size, an oversized declared range, deeply nested XML and a file that makes the parser panic each end in `file_too_large` or `file_not_readable` with `/api/health` still answering.
- `.xls` has no cell-by-cell reader in calamine 0.41.0: the limit of cells is given to the library (`XlsOptions.max_cells`), which checks it before it allocates (SP-005 Behavior 2). The parser runs on a thread with a stack of its own size, equal on every system.
- Spreadsheets are opened for values only: macros are never loaded, formulas never calculated, external links never followed.

### 5.2 Calculations (Reporting)

For a period and an optional account, over `categorized_transaction`:

- Total of an income category = sum of its amounts. Total of a spending category = minus the sum of its amounts (a refund reduces it).
- Internal-transfer transactions are counted in neither side; their totals in and out are reported apart.
- Uncategorized transactions count by sign: money in on the income side, money out on the spending side, each shown as its own line.
- Income = income categories + uncategorized in. Spending = spending categories + uncategorized out. Balance = income − spending, which always equals the sum of the amounts of the transactions that are not internal transfers.
- Shares are in basis points, rounded by largest remainder so each side adds up to exactly 100%.
- Fixed commitments = total of spending categories marked so; the rest is other spending.
- Percentages shown are whole, rounded by largest remainder in the interface, and add up to 100 (SP-012 Behavior 5).
- Evolution: each month equals the summary of that month; every month of the range is there, at zero when nothing happened (SP-013 Behavior 1).
- Card payments without purchases = payments that left a checking account with no other side on any card account, up to 15 days before the last movement of the cards; the card is named only when there is one and there is no sign of another (SP-019 Behavior 6). They are the movements of the category with the starting name and, in any other of kind internal transfer to which a starting rule for card payments points, only those that such a rule matches (SP-021 Behavior 2).
- Account behind = one that stopped 7 days or more before the checking accounts (for a card) or before the others (for a checking account), and is still used: less than 90 days, or a later bill without its other side, or the only checking account. The months from there on can be incomplete (SP-020, last version). An account imported as recently as the others is not behind, unless a later bill proves it (SP-021 Behavior 1).
- Month without the checking account = none of them has a movement, between two months with 5 or more (SP-021 Behavior 3).
- Group key = normalized description with sequences of digits removed and spaces collapsed, but for a mobile number or an entity with no name after it (SP-009 Behavior 1a); calculated on read; the normalized description itself when no letter is left. A rule proposed for a group uses the rule text of a description, never the key or the name of the group: with the number removed from the middle, those are not contained in the descriptions.
- Most repeated first = the transactions of a list in sets with the same normalized rule text and direction, the largest first; calculated on read (SP-010 Behavior 9).

---

## 6. Test strategy

TDD is on (red → green → refactor), starting from the acceptance criterion.

| Level | What it covers | How |
|---|---|---|
| Unit | Domain and pure functions: amount, date and encoding parsing, normalization, rule matching and precedence, duplicate judgement, report calculations, share rounding, money and date formatting in the interface | No store, no network, no clock (the `Clock` port is faked). Fast enough to run on every save. |
| Business | Every acceptance criterion that can be observed at the API: through the real HTTP adapter, real store in a temporary location, invented statement files built by the test | Each test carries the criterion id in its name (`S-002/AC-6`). Fixture files are generated in code or kept as small invented files; never real data (SR-4). |
| Contract | The running API matches `contracts/openapi.yaml` | One test compares the two; the front end's types are generated from the same file. |
| UI (end to end) | The journeys J1–J6 and every criterion that is about what the person sees, in the real interface against the real application started for the test | Runs in the three browser engines (Chromium, Firefox, WebKit), with outbound network blocked. |
| Accessibility | Each screen: automated WCAG 2.2 AA scan with no serious violation, plus keyboard-only passes of the main flows (S-007 AC-13) | Part of the end-to-end run. |
| Performance | The two PRD targets with 5 000 rows and 20 000 transactions | Measured in the business tests and reported. From SP-022 also `pnpm --dir web measured`, one test at a time, on the delivered file and on the three machines, where a target not met fails the run. |

Coverage: at least 80% of lines in the back end and in the interface, enforced by the test commands.

**Test runs never touch the person's data (F5).** Every test run — business, end to end, accessibility, performance — starts the application with the storage location set to a fresh temporary folder and on a free port, whose address is read from `session.address` in that folder. The end-to-end harness resolves the storage location before starting anything and **fails if it is the default per-user folder**; the business tests build their application through one helper that takes only a temporary folder. The pipeline runs its tests the same way and only then touches the real instance (section 8).

**Fixtures (F7, F11).** Real statement files are never inside the repository tree: the user keeps them in a folder outside it, named by the environment variable `BANK_CLASSIFIER_SAMPLES_DIR`, read-only for the team, and deletes them when the import specs are accepted. Specs, tasks, tests and reports describe only the **structure** seen in a real file (header texts, separators, formats, position of title and footer rows) with invented values — never a real row. Every fixture is invented and labelled as synthetic; binary fixtures (`.xls`) have their document properties removed and a test fails when a fixture carries an author or "last saved by" value.

**Screenshots kept as evidence.** At most **12 for each cycle and 2 MB in all**, with those of QA. One for each screen or state that is new or looks different, light at 1280 px; the dark or the 320 px version only when that is where the difference or the finding is. The gallery and its scan already cover every state, theme and width, and can be opened again from the commit. The others are taken, looked at and not kept. Cycles 01 to 06 stay as they are: their evidence is sealed.

**Where the tests run.** The local pipeline runs everything on Linux, as before. From SP-017 GitHub Actions also runs the three suites on Windows and on both kinds of Mac, in the three browser engines, on the file that is delivered. What passes there is verified for those systems; what cannot run there is listed by the run.

Commands. The column `rust` is the one in force and is what `verify` in `config.yml` holds; the column `python` is the alternative not chosen. `B` stands for `--manifest-path backend/Cargo.toml`. None of the Rust commands was run (no prototype); their flags are confirmed in the foundation.

| Type in `config.yml` | Variant `python` | Variant `rust` |
|---|---|---|
| unit | `uv run --project backend pytest backend/tests/unit` · `pnpm --dir web test` | `cargo test B --workspace --lib` · `pnpm --dir web test` |
| business | `uv run --project backend pytest backend/tests/business` | `cargo test B -p bank-classifier --test business` |
| ui | `pnpm --dir web e2e` | same |
| accessibility | `pnpm --dir web e2e:a11y` | same |
| `verify.build` | `pnpm --dir web build` | `pnpm --dir web build && cargo build B --release` |
| `verify.lint` | `uv run --project backend ruff check backend && pnpm --dir web lint` | `cargo fmt B --all -- --check && cargo clippy B --workspace --all-targets -- -D warnings && pnpm --dir web lint` |
| `verify.typecheck` | `uv run --project backend mypy backend/src && pnpm --dir web typecheck` | `cargo check B --workspace --all-targets && pnpm --dir web typecheck` |
| `verify.test` | `uv run --project backend pytest backend/tests --cov --cov-fail-under=80 && pnpm --dir web test --coverage && pnpm --dir web e2e` | `cargo llvm-cov B --workspace --fail-under-lines 80 && pnpm --dir web test --coverage && pnpm --dir web e2e` |
| `verify.secret_scan` | `gitleaks detect --no-banner` | `sh scripts/secret-scan` (F7) |
| `verify.dependency_audit` | `uv run --project backend pip-audit && pnpm --dir web audit --prod` | `sh scripts/dependency-audit` (F6) |

`scripts/secret-scan` (F7) runs over the staged content, the working copy of tracked files and every untracked file that is not ignored: `gitleaks detect --no-banner` with the repository's `.gitleaks.toml`, which adds to the default rules a Portuguese IBAN (`PT50` followed by 21 digits, spaces allowed), a 16-digit card number, and a 9-digit Portuguese tax or phone number in data-like files (fixtures, specs, tests — lock files excluded); and a check that none of those files has the extension or the content type of a statement (`.csv`, `.xls`, `.xlsx`) or is a `.env`, outside the two fixture folders (`backend/app/tests/fixtures`, `web/e2e/fixtures`). Text in UTF-16, with or without a byte-order mark, is decoded before the search, in the history too, because the real exports use it. `.gitignore` ignores the same names outside the fixture folders. `scripts/secret-scan-test` proves each case on a throw-away repository with invented values; from SP-002 on `verify.secret_scan` is `sh scripts/secret-scan-test && sh scripts/secret-scan`. Whoever commits runs the scan after staging and before the commit, and again before a push. Synthetic fixtures use values that cannot be real (IBAN `PT50 0000 …`, phone `900 000 000`), listed in the allow-list of `.gitleaks.toml`.

`scripts/dependency-audit` (F6) runs, in order, and **fails — never passes — when the advisory database is missing, could not be fetched in this run, or its last commit is older than 7 days**:

1. `cargo deny B check advisories licenses sources`, fetching the RustSec database; it prints the database commit and date, which the cycle's report records. `backend/deny.toml` lists the allowed licences explicitly (MIT, Apache-2.0, BSD-3-Clause, ISC, Unicode-3.0, Unlicense, Zlib, plus only what the real tree is shown to need), denies every other licence, allows crates.io as the only source, and warns on unmaintained crates.
2. `pnpm --dir web audit --audit-level high` — the whole tree, build chain included, not only `--prod`.

Until the host that serves the advisory database is reachable from the machine that runs the pipeline, the dependency audit is reported as **not run** and the foundation gate does not close. Allowing that host is something only the user can do.

In the `rust` variant unit tests live beside the code they test (the language's convention) and business tests in `backend/app/tests/business/`; test names still carry the criterion id (`s002_ac6_…` with `S-002/AC-6` in a comment, since `/` is not allowed in a Rust identifier).

---

## 7. Security design

### 7.1 Trust boundaries

```
 [ other web pages in the same browser ]   ← untrusted
            │  (may try to call the local address)
            ▼
 [ interface in the browser ] ──HTTP on loopback──▶ [ local process ] ──▶ [ store file in the person's data folder ]
            ▲
 [ statement file ]  ← untrusted content, chosen by the person
```

1. **Statement file → process.** Untrusted content.
2. **Browser → process.** The loopback address can be reached by any page open in the person's browser, not only by the product's interface. This is the boundary a local web application most often gets wrong.
3. **Process → disk.** The store holds everything sensitive, in clear, protected by the computer's user account (owner-only file permissions).
4. **Other accounts and programs on the same computer → process (F1).** A loopback port can be reached by every operating-system account and every local program, and they can set `Host` and `Origin` as they like. What stops them is the start-up token, which they can obtain only by reading a file that the store's own permissions protect — so the API is exactly as protected as the store file, no less. While the product is stopped they can also listen on a port it used and leave a service worker in the person's browser for that address; a new free port at each start makes it useless ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]]).

### 7.2 Authentication and authorization

- **No sign-in in the MVP** — the PRD's accepted risk on a shared computer ([[0004-owner-on-every-record-no-sign-in-in-mvp]]). Every use case receives the owner from the `CurrentOwner` port and every query is scoped to it, so authorization already has a place to live.
- **Start-up token (F1, decided by the user)** — [[0010-start-up-token-on-the-loopback-api]]. At every start the process generates a random token (two version-4 UUIDs from the operating system's random source, 244 random bits; no added dependency), keeps it in memory only, and requires it on every `/api` request except `GET /api/health`, compared in constant time. It is not sign-in: there is no account, no password and nothing to remember. The port is a free one chosen by the operating system at each start, unless `BANK_CLASSIFIER_PORT` fixes it. The person receives the address without doing anything: the process writes the address `http://127.0.0.1:<port>/#token=<token>` to the terminal it was started from (only when its output is a terminal, never through the log), and writes the token to the file `session.token` in the storage folder with owner-only permissions (replaced at each start, removed on a clean stop), beside `session.address`, which holds the address without the token — the pipeline's smoke check and the test harness read both there. The interface takes the token from the fragment (a fragment is never sent to a server), removes it from the address at once, keeps it in the tab's session storage and sends it as `Authorization: Bearer`. Opened without a token — a bookmark, another account, a stale tab after a restart — the interface shows one screen saying to open the product from the address shown at start-up, and no data. A lock on `instance.lock` allows one instance per data folder; it is taken before anything else in the folder is touched, and the port is bound before the two session files are written (SP-002). From SP-017 the port is chosen at random by the process, `session.html` leads to the address with the token and `session.version` names the version, both with the life and permissions of the other two, and on Windows and macOS a program started in a window opens `session.html` in the browser. The address with the token is never an argument of a command.
- The process **refuses to start** if configured to listen on anything but `127.0.0.1`. The setting is accepted only as an IP literal and judged after parsing (`0.0.0.0`, `::`, `::1`, other `127.x.x.x` addresses and any host name are refused) (F9). This turns the PRD's condition "publishing without sign-in is not allowed" into a property of the product instead of a promise. Publication replaces `CurrentOwner` with the signed-in user and removes the refusal — in that order.

### 7.3 Data classification

| Class | Data | Handling |
|---|---|---|
| Sensitive (personal financial data, including third parties' names) | Transactions, descriptions, amounts, account names, file names, rules, the person's categories, every report | Only in the store file and in API responses to the local interface. Never in logs, never in the repository, never in a URL path, query string or screen address — these carry opaque identifiers, months and enumerated values only (F4) — never in the browser's storage or cache, never sent out. |
| Not sensitive | Starting data, error codes, counts, identifiers, durations | May appear in logs. |
| Secret, short-lived | The start-up token | In the process's memory, in `session.token` (owner-only) and in the tab's session storage — the only thing the interface stores in the browser. Each start is a new origin, so nothing may rely on browser storage between runs; what must be remembered goes to the store. Never in logs, never in a query string, useless once the process stops. |

### 7.4 How each security requirement is met

| Requirement | Design |
|---|---|
| Not reachable from other machines (PRD §7) | Listens on loopback only; start-up refusal otherwise. |
| Other web pages must not drive the product (boundary 2) | The API accepts a request only when its `Host` is `127.0.0.1:<port>` or `localhost:<port>` (stops DNS rebinding) and, for every request that changes data, when its `Origin` is `http://` followed by one of the same two values (a missing `Origin` is refused). No cross-origin headers are ever returned. Every response carries `X-Content-Type-Options: nosniff`, `Cross-Origin-Resource-Policy: same-origin`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY` and the policy `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`; every `/api` response also `Cache-Control: no-store`. The interface keeps no financial data in browser storage. [[0007-protect-the-loopback-api-from-other-web-pages]] (F9) |
| Other accounts and programs on the computer must not reach the data (boundary 4, F1) | Start-up token on every `/api` request, and a free port at each start so that nothing planted on an earlier address applies, section 7.2. [[0010-start-up-token-on-the-loopback-api]], [[0015-free-port-at-each-start-and-one-instance-per-data-folder]] |
| SR-1 nothing leaves the machine | No outbound call exists in the code; all assets bundled; content security policy restricted to the product's own origin; end-to-end test with the network blocked. |
| SR-2 the file is not kept | The file is held in memory only, bounded by the size limit, and discarded when the request ends. It is never written to a temporary or permanent location. The lines outside the table (account number, balances) and the row balance are not stored, logged or, for the former, shown (S-001/AC-14). A business test inspects the storage and temporary folders after an import. |
| SR-3 one known place | One store file in the per-user data folder of the operating system, overridable by a setting; the settings screen shows the path. The folder, the store file, its journal, the pre-migration copy and `session.token` are created readable by the owner only on every system that has such permissions; a folder that others can read **or write** is reported at start-up and in the settings screen (F8, C3). On Windows the program sets and checks no permission: the default folder inherits access for the account, SYSTEM and the administrators only, verified on the runner (SP-017); another folder is not checked. |
| SR-4 no real data in the repository | The store lives outside the repository by default; ignore rules for data and sample folders from the first commit; tests build their own invented files. Real samples from the user stay outside the repository tree and only their structure is written down; `scripts/secret-scan` also looks for IBANs, card numbers and tax or phone numbers and refuses statement files outside the fixture folders (section 6; F7). |
| SR-5 untrusted files | Size checked while receiving; type decided from content; limits on rows, columns, cell length, archive entries, uncompressed bytes **as actually produced** and parse time (section 5.1; F2); spreadsheet parser used in values-only mode behind the `StatementReader` port; no macro, formula or external link is ever acted on. A panic is contained; an abort is not, and section 5.1 says what the person sees. |
| SR-6 text is text | The interface renders descriptions only as text nodes — raw HTML insertion is forbidden by a lint rule — and the content security policy forbids inline script. |
| SR-7 leading `=`, `+`, `-`, `@` | Cells are read as inert text or numbers. The rule is kept in the `StatementReader` contract so a future export inherits it. |
| SR-8 logs without personal data | Whitelist logging function whose values are ids, numbers and codes from a closed set; library errors mapped to codes at the adapter; panic hook that records only the source location; test over valid, rejected, unreadable and failing inputs on standard output and standard error (section 5; F3). |
| SR-9 import history | The `import` record. |
| SR-10 real deletion | Removing rows, not flagging them, overwritten as they go (`secure_delete`); store compacted and the pre-migration copy removed after "delete all"; no description in any address, so nothing of it stays in the browser history (F4, F8); confirmation is an interface step, and the delete-all request must state `confirmed: true`. |
| Dependencies | Only the approved list (section 9); `scripts/dependency-audit` in `verify`, which fails without a fresh advisory database and checks licences and sources of the whole tree (section 6; F6). |

**Residual risks, accepted by the PRD or to be decided:** data at rest is not encrypted (pitch suggestion 5); anyone with access to the computer's user account can read it. Deleted content may remain in the operating system's own file-system journal or backups — outside the product's reach. A person who fixes the port by the setting, or a start that happens to receive a port where a worker was planted, is exposed to finding C1 ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]]). A program running **as the person's own account** can read the store file and the token file; the start-up token protects against other accounts, not against that.

**Design-audit findings and where they were closed.** F1 start-up token — 7.2, ADR 0010. F2 measured limits and containment — 5.1. F3 log content — 5. F4 no description in addresses — 3.1, 3.2, 7.3. F5 test isolation and pre-migration copy — 6, 4.2, 8. F6 dependency gate — 6. F7 real samples and scan — 6. Low findings closed here because they were cheap: F8 (permissions, `secure_delete`, journal mode — 4.2), F9 (exact `Host`/`Origin`, headers, policy — 7.4, ADR 0007), F10 (bounds — 3.1, 3.2), F11 (i) and (iii) (no documentation interface; clean fixtures — 3.1, 6), F12 (section 7.5). **Accepted, with the reason:** F11 (ii) — the release date of every crate is not copied into section 9.3, because the table would be stale at the first update; instead `cargo deny` warns on unmaintained crates at every run and SP-001 records the dates of the locked versions in its report. Whether utoipa can be kept out of the shipped executable behind a test-only feature (F11 (i), second half) is settled in SP-001 against the installed version; if it cannot, it stays compiled in but serves nothing.

### 7.5 Before publication (F12)

Conditions, not MVP work — one list so that nobody reads a shorter one elsewhere. Before the product is reachable from another machine: sign-in with strong authentication and a session lifetime; `CurrentOwner` taken from the session, with the two-owner test extended to every endpoint; the start-up refusal lifted only after that; transport security; the start-up token and the cross-site protection replaced by session protections; rate limits and per-user quotas on uploads and changing endpoints; a list and a summary that do not read every row at each request, with more than one connection to the store (cycle 04: 2 to 3 s for a page with 210 000 transactions, ten times the target, and 0.14 s with 20 000); a maximum number of rules, and a re-evaluation that does not hold every other request (cycle 05: 13.5 s to create a rule on a store made to be slow, with 200 rules that almost match; 0.04 s on a usual one; the same for changing a rule, 14.5 s, deleting one, 7 s, and the order `most_repeated` with long descriptions, 0.6 s, in cycle 06); spreadsheet parsing in a separate process limited in memory and time (which also contains the aborts of section 5.1); a server database with encryption at rest and a tested restore; real erasure in a multi-user store and export for portability; an audit trail with who and when; logs still free of personal data when shipped; the operator duties of [[prd]] §7 (privacy notice, records, breach notice, hosting in the EU); a fresh security audit and a penetration test.

---

## 8. Delivery

Decided by the user (OQ-3): **this computer only, pipeline as a local script** — [[0009-local-delivery-pipeline-as-a-local-script]].

- **Deployable:** one — the application: the process that serves the API and the already-built interface, plus the starting-data file. The store is created on first start. Its form depends on the back-end variant (section 10.1): a folder run by the Python runtime, or one executable file.
- **Configuration:** from the environment only — listening port (free by default), listening address (only `127.0.0.1` is accepted), storage location. The limits of files are settings with fixed defaults and no variable yet. Defaults make it run with no configuration.
- **Delivery branch:** `main` (proposed; `deploy.branch` is empty). The repository has a GitHub remote, reported as public by the security audit; the user authorized commits and pushes to `main` on 2026-12-26. There is no hosted pipeline.
- **Environments:** exactly one, `local` — the application built from `main` and running on this computer on the loopback address. No `staging`, no `production`: a hosted environment reachable from the internet is not available to the MVP (no sign-in; PRD §7), and the user chose not to add a git host or a container.
- **The pipeline is a script in the repository** (`scripts/pipeline`, plain `sh`), run on this machine by the deploy role after each commit on `main` — and by anyone, by hand, with the same result. It does, in order, and stops at the first failure:
  1. every `verify` command of `config.yml` (section 6), from a clean checkout of the commit, not from the working folder — with the tests on a temporary store and a free port, never the person's store (F5), and failing when the dependency audit could not fetch a fresh advisory database (F6);
  2. `sh .develop/team/scripts/ledger.sh verify` and `sh .develop/team/scripts/audit.sh`;
  3. builds the application from that commit;
  4. stops the previous local instance **that the script itself started** (recorded process id), starts the new one on the person's store — a pending migration first copies the store file beside it (section 4.2; F5);
  5. smoke check, at the address read from `session.address`: `GET /api/health` answers, a request without the start-up token is refused with `401`, one with the token read from `session.token` is accepted, and the first screen loads; the result is written to the cycle's `deploy.md`.
- **Starting it by hand:** one command, `scripts/start`.
- **For the owner's computer (SP-017, [[0018-one-file-per-system-built-by-github-actions]]):** a workflow of GitHub Actions builds, tests and offers one file for Windows and one for the Mac, as artifacts of the run. It is not an environment and publishes nothing: the program runs on the person's computer, on loopback, with everything of section 7. It can only read the repository, uses no secret, and never runs for a pull request.

**What `deploy` in `config.yml` says** (written into `config.yml` with revision 3; the `url` line changes when T-039 of SP-002 is built, since the port is then a new one at each start):

```yaml
deploy:
  continuous: true          # every commit on main goes through scripts/pipeline
  branch: main
  environments:
    - name: local
      url: http://127.0.0.1          # no fixed port: the full address is printed at start-up and kept in session.address (ADR 0015)
      how: sh scripts/pipeline       # command, run on this computer
      confirm: false
```

The `staging` and `production` entries are removed. The `production` approval point in `cycle.human_approval` then never fires, because no environment has `confirm: true`; it can stay in the list for the day a hosted environment exists. `tools.ci` names the local script (no hosted pipeline) and `infra.provider` is `local`.

**What this choice does not give** (accepted with OQ-3, stated so nobody assumes otherwise):

- The "independent re-run" of the evidence (protocol, layer 2) happens on the same machine and under the same account as the work. The script re-runs everything from a clean checkout, which catches "it only worked in my folder", but it is not a second party. Layer 3 (protected branch, no force-push, required checks) does not exist without a git host. Moving to option b of the old OQ-3 (private repository with a hosted pipeline) adds both later without changing the design: the hosted pipeline calls the same `scripts/pipeline` steps 1–2.
- Work that was not pushed to the remote exists only on this computer.

This section is the brief for the foundation spec (`SP-001`): skeleton, `contracts/openapi.yaml`, migrations runner, health endpoint, `scripts/pipeline` and `scripts/start` with all `verify` commands, the loopback, origin and start-up-token protections, the logging function, the two scan scripts, and the end-to-end harness with the network blocked and the store isolated. The store, the migrations runner and the starting data come with SP-002.

---

## 9. Approved dependencies

Versions are the current stable ones on 2026-12-26 (read from the npm registry and PyPI in the first round, and from crates.io and PyPI again today), pinned by lock files in the foundation. Anything not listed needs the user's yes. Section 9.1 is final. Of 9.2 and 9.3 only the one named by `backend_variant` is approved: **9.3 (`rust`)**. 9.2 is not approved and not built.

**Services:** none. The product uses no third-party service.

### 9.1 Front end and pipeline (both variants — decided)

| # | Dependency | Purpose | Licence | Used by |
|---|---|---|---|---|
| C1 | react | Interface | MIT | front end |
| C2 | react-dom | Interface | MIT | front end |
| C3 | react-router | Screens with addresses (links to filtered lists) | MIT | front end |
| C4 | vite | Build of the interface | MIT | front end, dev |
| C5 | @vitejs/plugin-react | Build | MIT | front end, dev |
| C6 | typescript | Types | Apache-2.0 | front end, dev |
| C7 | vitest | Unit tests of the interface | MIT | front end, dev |
| C8 | @vitest/coverage-v8 | Coverage threshold | MIT | front end, dev |
| C9 | @testing-library/react | Component tests through what the person sees | MIT | front end, dev |
| C10 | @testing-library/user-event | Realistic keyboard and pointer input in tests | MIT | front end, dev |
| C11 | jsdom | Browser environment for unit tests | MIT | front end, dev |
| C12 | @playwright/test | End-to-end tests in three browser engines | Apache-2.0 | front end, dev |
| C13 | @axe-core/playwright | Automated accessibility scan | MPL-2.0 | front end, dev |
| C14 | eslint | Lint | MIT | front end, dev |
| C15 | typescript-eslint | Lint rules for TypeScript | MIT | front end, dev |
| C16 | eslint-plugin-jsx-a11y | Accessibility lint | MIT | front end, dev |
| C17 | openapi-typescript | Types generated from the contract | MIT | front end, dev |
| C18 | gitleaks | Secret scan (command-line tool) | MIT | pipeline |
| C19 | @types/react | Types of C1 (added on the orchestrator's instruction, 2026-12-27) | MIT | front end, dev |
| C20 | @types/react-dom | Types of C2 (same) | MIT | front end, dev |

Proposed with [[0018-one-file-per-system-built-by-github-actions]], **waiting for the yes of the owner**; used only by the workflow, named by commit, nothing of them is in the product:

| # | Dependency | Purpose | Licence | Used by |
|---|---|---|---|---|
| C21 | actions/checkout | The commit on the hosted machine | MIT | workflow |
| C22 | actions/upload-artifact | Offers the two files | MIT | workflow |
| C23 | actions/download-artifact | The file built once, tested on the other Mac | MIT | workflow |

Deliberately **not** used: a chart library (two small charts drawn as SVG from the table's data, [[0019-charts-are-plain-svg-beside-their-table]]), a state or data-fetching library, an internationalisation library (one language; a typed message catalogue), a CSS framework.

### 9.2 Back end — variant `python` (not chosen — kept as the record of the alternative)

| # | Dependency | Version | Purpose | Licence |
|---|---|---|---|---|
| P1 | fastapi | 0.168.5 | HTTP adapter, request validation, OpenAPI | MIT |
| P2 | uvicorn | 0.58.0 | Local HTTP server | BSD-3-Clause |
| P3 | pydantic | 2.14.4 | Schemas at the API boundary | MIT |
| P4 | python-multipart | 0.0.37 | Receiving the statement file | Apache-2.0 |
| P5 | openpyxl | 3.1.5 (released 2024-06-28) | Reading `.xlsx`, values only | MIT |
| P6 | xlrd | 2.0.2 (released 2025-06-14) | Reading `.xls` | BSD |
| P7 | defusedxml | 0.7.1 (released 2021-03-08) | Protection against malicious XML inside `.xlsx` | PSF-2.0 |
| P8 | pytest | — | Unit and business tests (dev) | MIT |
| P9 | pytest-cov | — | Coverage threshold (dev) | MIT |
| P10 | httpx | — | Calling the API in business tests (dev) | BSD-3-Clause |
| P11 | ruff | — | Lint and format (dev) | MIT |
| P12 | mypy | — | Type check (dev) | MIT |
| P13 | pip-audit | — | Known-vulnerability audit (dev) | Apache-2.0 |

From the standard library, so no dependency: SQLite driver, decimal arithmetic, CSV, Windows-1252, accent folding, logging. Not used: an ORM or migration framework (plain SQL scripts). Resolved today, P1–P7 bring **19 packages** in total into the running product.

### 9.3 Back end — variant `rust` (chosen)

Versions, licences and last-update dates read from crates.io today. Rust itself: `rustc`/`cargo` 1.100.1 on this machine; the highest minimum the list asks for is 1.95 (cargo-deny).

| # | Crate | Version (updated) | Purpose | Licence |
|---|---|---|---|---|
| R1 | axum (features `multipart`, `json`, `query`, `http1`, `tokio`) | 0.8.9 (2026-04-14) | HTTP adapter; receiving the statement file | MIT |
| R2 | tokio | 1.55.0 (2026-12-20) | Runtime of the local HTTP server | MIT |
| R3 | serde | 1.0.230 | Schemas at the API boundary | MIT OR Apache-2.0 |
| R4 | serde_json | 1.0.157 | JSON; the structured log line; the starting-data file | MIT OR Apache-2.0 |
| R5 | rusqlite (feature `bundled`) | 0.44.0 (2026-12-10) | SQLite driver, with SQLite itself compiled into the executable | MIT (SQLite: public domain) |
| R6 | calamine (**without** the feature `dates`, which needs chrono) | 0.41.0 (2026-12-24) | Reading `.xlsx` **and** `.xls`, values only | MIT |
| R7 | zip | 9.10.1 (2026-12-22) | Decompressing each entry of a spreadsheet under a byte counter, so the uncompressed size is measured and not taken from what the file declares (already present through calamine) | MIT |
| R8 | csv | 1.4.0 | Reading CSV | Unlicense OR MIT |
| R9 | encoding_rs | 0.8.44 (2026-10-30) | Windows-1252 and UTF-16 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| R10 | unicode-normalization | 0.1.26 | Accent folding in `normalize` | (MIT OR Apache-2.0) AND Unicode-3.0 |
| R11 | time (no default features, `std`) — replaces chrono, unmaintained: [[0013-date-library-time-instead-of-chrono]] | 0.3.55 (2026-08-01) | Dates, months, UTC instants (the language has no date type) | MIT OR Apache-2.0 |
| R12 | uuid (feature `v4`) | 1.30.0 | Identifiers; the random start-up token | Apache-2.0 OR MIT |
| R13 | thiserror | 2.0.24 | Error types | MIT OR Apache-2.0 |
| R14 | rust-embed | 8.14.0 (2026-11-11) | The built interface inside the executable | MIT |
| R15 | utoipa | 6.0.0 (2026-09-22) | OpenAPI 3.1 document generated from the code, for the contract test only — never served | MIT OR Apache-2.0 |
| R16 | utoipa-axum | 0.3.0 | Binding of R15 to R1 | MIT OR Apache-2.0 |
| R17 | axum-test | 21.1.0 | Calling the API in business tests, multipart included (dev) | MIT |
| R18 | tempfile | 3.27.0 | Temporary store location in tests (dev) | MIT OR Apache-2.0 |
| R19 | rust_xlsxwriter | 0.107.0 | Building invented `.xlsx` files in tests (dev) | MIT OR Apache-2.0 |
| R20 | cargo-llvm-cov | 0.9.4 | Coverage threshold (tool; needs the `llvm-tools` toolchain component) | Apache-2.0 OR MIT |
| R21 | cargo-deny | 0.22.3 | Known-vulnerability, licence and source audit (tool) | MIT OR Apache-2.0 |

Lint, format and tests need nothing added: `clippy`, `rustfmt` and `cargo test` come with the toolchain and are installed. Not used, on purpose: an ORM or migration framework (plain SQL scripts, embedded with the language's `include_str!`), a decimal library (amounts are parsed from text straight into integer cents by the product's own tested function), a logging framework (one whitelist function writing JSON lines), an async-trait helper (ports are synchronous — see 10.1), a per-user-folder library (three environment variables, one small function, as in the `python` variant). Resolved today without building, R1–R16 bring **122 packages** on Linux (153 across all operating systems) into the running product.

---

## 10. Technology mapping

Chosen last. `stack` and `tools` in `config.yml` are empty and there is no preferences file, so each row was chosen from the requirements or by the user ([[0008-technology-stack]]).

| Layer | Choice | Status | Reason |
|---|---|---|---|
| Shape | Local web application: one process on loopback serving API and interface | decided — [[0001-local-web-application-on-loopback]] | PRD: runs on the person's computer, used in a browser, data in a place on disk the person is shown, publishable later. |
| Database | SQLite, one file, accessed through repository ports | decided — [[0003-embedded-relational-store-money-in-cents]] | One person, 20 000 rows, offline, one visible file to back up or delete. A server database would add an installation for nothing. |
| Back end | Rust (axum, rusqlite, calamine) — section 10.1, column `rust` | **decided by the user (OQ-1)** | Section 11. |
| Front end | TypeScript + React + React Router + Vite, single-page application | **decided by the user (OQ-2)** | Largest body of accessible-component practice and test tooling; fits the contract-first split between back end and front end. |
| Front-end unit tests | Vitest + Testing Library | decided (follows OQ-2) | Standard of the ecosystem. |
| UI and accessibility tests | Playwright + axe-core | decided | The only tool that drives Chromium, Firefox and WebKit (PRD browsers) and can block the network (S-001 AC-10). |
| Front-end package manager | pnpm | decided (follows OQ-2) | Lock file, reproducible installs; on this machine. |
| Delivery | One environment `local`; pipeline is `scripts/pipeline` | **decided by the user (OQ-3)** — [[0009-local-delivery-pipeline-as-a-local-script]] | Section 8. |

### 10.1 What depends on the back-end choice — the column `rust` is in force

Setting `backend_variant` in the frontmatter to `rust` or `python` selects one column below, one column of the commands in section 6 and one of sections 9.2 / 9.3. Nothing else in this document, and no ADR from 0001 to 0007 or 0009, depends on it: the domain, the ports, the HTTP contract, the data model, the security design and the whole front end are the same.

| | Variant `python` | Variant `rust` |
|---|---|---|
| Language and HTTP adapter | Python 3.13, FastAPI on uvicorn; pydantic for the schemas | Rust (stable, edition 2021), axum on tokio; serde for the schemas |
| Store | standard-library `sqlite3`; plain SQL migrations read from the package | rusqlite with SQLite compiled in; plain SQL migrations embedded in the executable |
| Statement readers | CSV: standard library. `.xlsx`: openpyxl read-only, values only, with defusedxml. `.xls`: xlrd. Three parsers behind `StatementReader` | CSV: `csv`. `.xlsx` and `.xls`: calamine, values only. One spreadsheet parser behind `StatementReader` |
| Text and money | Windows-1252 and accent folding from the standard library; `decimal` for parsing into cents | encoding_rs; unicode-normalization; own parser from text into `i64` cents |
| How the dependency rule is kept | By convention plus a lint rule on imports (`domain`/`application` may not import fastapi, sqlite3, openpyxl…) | By the build: `core` is a separate crate whose manifest lists only time, thiserror and unicode-normalization, so the domain and the use cases **cannot** import the HTTP, store or reader libraries |
| Ports | Protocol classes | Traits, synchronous. A request runs its use case on a blocking thread, which also contains a parser that **panics** on a hostile file: the panic becomes the `file_not_readable` error and the process stays up (the release profile keeps `panic = "unwind"`). An abort — memory exhaustion, stack overflow — is not contained (section 5.1). Own code carries `#![forbid(unsafe_code)]` |
| Contract test | FastAPI's generated OpenAPI compared with `contracts/openapi.yaml` | utoipa's generated OpenAPI compared with `contracts/openapi.yaml` |
| Back-end tests | pytest, pytest-cov; httpx against the application | `cargo test`; axum-test against the application; cargo-llvm-cov |
| Lint, types, audit | ruff, mypy, pip-audit | clippy, rustfmt, the compiler, cargo-deny |
| Package manager | uv (`uv.lock`) | cargo (`Cargo.lock`) |
| Commands | section 6, column `python` | section 6, column `rust` |
| Approved dependencies | 9.1 + 9.2 | 9.1 + 9.3 |
| Deployable (section 8) | The `backend` package plus the folder `web/dist`, run by the Python runtime | **One executable file** (`bank-classifier`) holding the API, the built interface, the migrations and the starting data |
| `scripts/start` | `uv run --project backend python -m bank_classifier` | `backend/target/release/bank-classifier` |
| Build step of the pipeline | `pnpm --dir web build` | `pnpm --dir web build`, then `cargo build --release` (the interface must be built first, because it is embedded) |
| Using it on another computer | Any operating system: install git, uv and Node.js with pnpm, fetch the repository, build the interface, run `scripts/start`. Nothing to compile; a terminal is needed every time unless a packaging step is added later (not designed) | Copy the one file to a computer with the **same operating system and processor type** and run it — nothing to install. For another operating system the executable must be built on that system (Rust toolchain and a C compiler; on Windows the Microsoft C++ Build Tools). Cross-building is not designed, except from one kind of Mac to the other. An unsigned executable gets a warning from Windows and macOS. From SP-017 GitHub Actions builds both and the guide says what appears |
| Tools the machine needs | git; Python 3.13 and uv; Node.js 22 and pnpm; the Playwright browsers; gitleaks | git; Rust stable with clippy and rustfmt, a C compiler, the `llvm-tools` component, cargo-llvm-cov, cargo-deny; Node.js 22 and pnpm; the Playwright browsers; gitleaks |
| State of this machine today | Python, uv, Node.js, pnpm present. Missing: gitleaks, Playwright browsers | cargo/rustc 1.100.1, clippy, rustfmt, a C compiler, Node.js, pnpm present. Missing: `llvm-tools`, cargo-llvm-cov, cargo-deny, gitleaks, Playwright browsers |

**Repository layout — common part**

```
web/
  src/{api,screens,components,format,messages}/
  e2e/
contracts/openapi.yaml
scripts/               # pipeline, start, secret-scan, dependency-audit
.gitleaks.toml
.develop/
```

**Repository layout — variant `python` (not chosen)**

```
backend/
  pyproject.toml, uv.lock
  src/bank_classifier/
    shared/            # Money, Direction, Month, OwnerId, normalize
    importing/         # domain/ application/ adapters/{http,store,readers}
    categorization/    # domain/ application/ adapters/{http,store,starting_data}
    reporting/         # domain/ application/ adapters/{http,store}
    datacontrol/
    app/               # composition root, settings, request protection, logging, migrations runner
    migrations/        # 0001_*.sql …
    starting_data/     # starting-data.pt-PT.json
  tests/{unit,business}/
```

**Repository layout — variant `rust` (chosen)**

```
backend/
  Cargo.toml, Cargo.lock, deny.toml      # workspace of two crates
  core/                # crate bank_classifier_core: domain + application. Depends on time, thiserror and unicode-normalization only
    src/
      shared/          # Money, Direction, Month, OwnerId, normalize
      importing/       # domain, application (use cases and the ports they need)
      categorization/
      reporting/
      datacontrol/
  app/                 # crate bank-classifier: adapters + composition root; builds the executable
    src/
      importing/       # http, store, readers
      categorization/  # http, store, starting_data
      reporting/       # http, store
      datacontrol/     # http
      platform/        # composition root, settings, request protection, logging, migrations runner, embedded interface
    migrations/        # 0001_*.sql …
    starting_data/     # starting-data.pt-PT.json, column-names.pt-PT.json
    tests/business/    # one file per story; real HTTP adapter, real store in a temporary folder
    tests/fixtures/    # small invented statement files, labelled synthetic; document properties removed
```

`normalize` needs unicode-normalization, so in the `rust` variant `core` lists three crates, not two, if the function stays in the shared kernel as designed; the alternative — a `TextNormalizer` port — was weighed for SP-002 and not taken: `normalize` is a pure function of the shared kernel, so `core` lists time, thiserror and unicode-normalization.

---

## 11. Questions to the user

### Decided

- **OQ-2 — Front end: React + TypeScript + Vite.** Decided by the user on 2026-12-26 (the recommended option). Alternatives considered: Svelte; pages rendered by the back end — in [[0008-technology-stack]].
- **OQ-3 — Delivery: this computer only, the pipeline as a local script.** Decided by the user on 2026-12-26 (the recommended option). Alternatives considered: a private repository with a hosted pipeline; a local container — in [[0009-local-delivery-pipeline-as-a-local-script]]. A hosted `staging` or `production` was never on offer: it requires sign-in, which the approved scope leaves out.

### Decided — OQ-1: back end in Rust

Decided by the user on 2026-12-26: **Rust** (variant `rust`). The evaluation below is kept as the record of why.

**Recommendation: Rust** (axum, rusqlite, calamine — variant `rust`). **Second, and close: Python + FastAPI** (variant `python`). Not recommended: TypeScript on Node.js; .NET.

**Confidence: moderate — about 60 to 40 for Rust over Python.** Both build the same design; neither is a mistake. The choice is a trade between a better product artefact and a safer reading of hostile files (Rust) and a cheaper, faster build (Python).

**Why Rust first**

1. **The riskiest path gets the best-kept parser.** Reading untrusted `.xlsx` and `.xls` is the product's main attack surface (SR-5). In Rust one library, calamine, reads both formats; version 0.41.0 came out two days ago with "hardening against malformed files" as its stated theme; its source has no `unsafe` block; it resolves only the standard XML entities and character references, so the classic XML attacks have nothing to expand; it never calculates a formula. In Python the same job takes three libraries, and — checked today — their last releases are June 2024 (openpyxl), June 2025 (xlrd, in maintenance only) and March 2021 (defusedxml). The first round called them "maintained"; "stable but slow-moving" is the accurate word. They are still widely used and no vulnerability in them is known to me.
2. **The person in the PRD is not technical, and Rust's normal build output is one file she can run.** Interface, starting data and database engine are inside the executable; nothing to install. With Python, using the product means a terminal, uv and Node.js, or a packaging project that no story covers. .NET offered the same advantage in the first round and lost only because its SDK is not on this machine; Rust is on this machine.
3. **The compiler enforces what the design asks for.** The domain crate cannot import the web, database or file libraries; `Money` cannot be mixed with a plain number; every `kind` and `source` must be handled wherever it is matched. In Python the same rules hold by convention, lint and tests. For a product whose promise is "equal to the bank's lines to the cent" this removes a class of mistakes before any test runs.
4. **Publication later is at least as easy**: one small executable or a minimal container, low memory. Python is not worse in any way that matters at this size.

**The honest costs of Rust**

- **It costs more to build.** More lines for the same behaviour and a compile step in every test cycle. My estimate — not measured, no prototype was built — is 30 to 60% more agent time and tokens on the back-end tasks, which is roughly 15 to 30% on the whole project, since the front end, the UI tests and the specs do not change. A first full build takes minutes; each test cycle afterwards takes tens of seconds where pytest takes a few.
- **A larger dependency tree:** 122 packages in the running product against 19 for Python (both resolved today). They are the most used crates of the ecosystem and are locked and audited, but the count is what it is.
- **Younger libraries on the edges.** calamine is at 0.x and breaks its API between releases (0.41.0 removed functions); axum is 0.8; utoipa had a major version three months ago. Upgrades will cost work, and the agents must read the installed source instead of trusting memory. FastAPI gives validation and the OpenAPI document with less effort than axum with utoipa.
- **One executable per operating system.** The file built here runs on this kind of machine only (Linux, x86-64). For Windows or macOS it must be built there, which needs the Rust toolchain and, on Windows, Microsoft's C++ Build Tools (several GB). Python source runs on any system unchanged.
- **Things I could not check:** the advisory database (RustSec, OSV) and docs.rs are not reachable from this machine, so "no known vulnerability" in the chosen crates is unverified until `cargo deny` runs in the foundation.

**What would change the recommendation**

- To **Python**: the user wants this first project built at the lowest cost and in the shortest time, and is content to run it from a terminal; or the user's own computer is Windows or macOS, nobody wants to install a build toolchain there, and no hosted pipeline will exist to build the file; or the foundation spec shows the Rust cycle is slower than estimated (proposed check at the end of SP-001: if it cost more than 1.6 times the Python estimate, the question returns to the user — the contract, the data model and the front end would be kept).
- **Firmly to Rust**: the user wants to give the product to someone else as a file; or real bank files turn out to be old-format `.xls` with quirks, where an actively developed reader matters most.

**Comparison**

| Requirement | Rust + axum | Python + FastAPI | TypeScript on Node.js | .NET (ASP.NET Core) |
|---|---|---|---|---|
| Untrusted `.xlsx` / `.xls` | **Best.** One library (calamine 0.41.0, released 2026-12-24), no `unsafe`, hardening as stated focus | Good. Three libraries; pure Python so memory-safe; last releases 2024, 2025, 2021 | **Weak.** The only `.xls` reader on the registry (SheetJS 0.18.5) has published vulnerabilities for crafted files; fixed versions are off-registry (checked in the first round) | Good. One library (ExcelDataReader) for both (not re-checked today) |
| CSV, Windows-1252 | Good: `csv`, encoding_rs (2 crates) | **Best:** standard library | Good: Windows-1252 built in; CSV needs a library | Good: needs the code-pages package |
| Exact money | **Best:** integer cents with a type the compiler keeps apart | Good: integers and `decimal` in the standard library | Adequate: integers work, the language has one number type and no decimal | Good: built-in `decimal` |
| SQLite | Good: rusqlite, engine compiled in (needs a C compiler to build) | **Best:** standard library | Good: a built-in module in Node 22 or a native add-on (not re-checked today) | Good: Microsoft.Data.Sqlite |
| Loopback API + serving the interface | Good; OpenAPI needs utoipa and annotations | **Best:** validation and OpenAPI out of the box | Good | Good |
| Least to install to **run** it | **Best:** one file, nothing else — per operating system | Weak: runtime and a terminal, or a later packaging step | Weak: Node.js and a terminal | **Best:** one file — per operating system |
| Needed on this machine to **build** it | Present (cargo 1.100.1); three small tools to add | Present | Present | **Absent:** SDK must be installed first |
| Does not block publication | Good | Good | Good | Good |
| Small project, least code | Weak: most code of the four | **Best:** least code | Good: one language for everything | Middle |
| Test-first with business tests | Good: built-in test runner; slower cycle; `.xlsx` fixtures need a dev crate | **Best:** pytest, quickest cycle | Good | Good |
| Cost and speed of building with agents | Weak: about +30–60% on the back end (estimate) | **Best** | Good | Middle |
| Dependency chain | Mixed: 122 packages, fresh and active, strong audit tool (advisories, licences, sources) | Mixed: 19 packages, the three parsers slow-moving | **Weak:** the `.xls` reader escapes `audit` | Good: few packages, mostly from the platform's vendor |
| Dependency rule of the design | **Best:** enforced by the build | By convention and lint | By convention and lint | Enforceable with separate projects |

**What the user would notice between the two finalists**

| | Rust | Python |
|---|---|---|
| To run the product | One file. Nothing to install on a machine like the one that built it | Install uv and Node.js with pnpm once; start from a terminal |
| Speed of the product | Starts instantly; imports and reports far inside the PRD targets | Starts in about a second; also inside the PRD targets. **No difference a person would feel** at 5 000 rows and 20 000 transactions |
| Cost and time to build with the team | Higher: roughly 15–30% on the whole project (estimate) | Lowest of the four |
| Changing the parsing rules when real bank files arrive | Slower loop (compile) | Quickest loop |
| Later: giving it to someone else, or hosting it | Easiest | Needs packaging or a runtime on the other side |

### Points for the specs round (requirements, for the PO — none blocks this design)

**All resolved on 2026-12-27** ([[discovery]]; the record with the spec each one revised is in [[plan]]). The list is kept as it was asked, with the answer to each.

1. S-003 AC-3 says matching transactions "take the new category"; AC-7 says the longer rule wins. When a new rule matches a transaction that an existing longer rule also matches, the design applies AC-7 (the transaction keeps the longer rule's category). → *Answer: the older rule wins, whatever the length ([[0011-rule-precedence-the-oldest-rule-wins]]).*
2. S-004 AC-6 implies a category's kind can be changed; no criterion describes it. The contract allows it for non-system categories; changing away from `spending` clears the fixed-commitment mark. → *Confirmed, after a confirmation with the number of transactions (S-004/AC-11).*
3. S-004 AC-5: transactions moved by a category deletion keep their source if set by hand; the others become `default` in the receiving category and stay there until a rule matches them. → *Confirmed (S-004/AC-5).*
4. "Por categorizar" has its own kind (`uncategorized`); how its kind is labelled in the categories screen (S-004 AC-1) is for the spec. → *"Por categorizar (conta como receita ou despesa conforme o sinal)".*
5. A5 is applied literally: a row equal to a transaction of an earlier import is skipped, however many equal rows the earlier import had. → *Changed: compared by count (S-002/AC-11).*
6. S-002 AC-9 for formula cells: the design guarantees nothing is calculated; whether a formula cell shows its text or its last stored value depends on the format (`.xlsx` can give either, `.xls` only the stored value) and is fixed in the spec. → *The stored value, otherwise empty; never the formula text (S-002/AC-9).*

---

## 12. Does the design hold? Risks

| Risk | Effect | Answer |
|---|---|---|
| Real export files differ from what PRD A1/A2 assume (title rows, footers, card files only as PDF, odd number formats) | Import specs are wrong | Reading is isolated behind `StatementReader` and one parsing module; the preview shows the reading before anything is stored. Real CSV exports of one bank, checking account and card, arrived on 2026-12-27 and SP-003, SP-007 and SP-011 were revised to match; an optional test runs on the person's own files. Excel files and other banks have not been seen: SP-005 says which parts depend on them. |
| Amount convention guessed wrong for a file | Wrong totals — the worst failure for trust | Decided per file, shown in the preview; totals are checkable against the list to the cent. |
| A web page attacks the local address | Data read or deleted without the person knowing | Host and origin checks, no cross-origin headers, tested in the foundation. |
| The sign of a card file read the wrong way round | Purchases counted as income | From SP-004 a file that is mostly money in is refused until confirmed ([[0016-a-file-that-is-mostly-money-in-is-confirmed]]). From SP-011 the sign is proposed from the majority of the amounts and shown as Saída/Entrada on the first rows before importing. |
| Another account or program on the same computer calls the API | Data read or deleted | Start-up token (section 7.2), tested in the foundation and in the pipeline's smoke check; a free port at each start, tested end to end with a planted worker (SP-002). |
| The person opens the product from a bookmark or after a restart and has no token | Sees the "open from the start-up address" screen instead of the data | Accepted cost of F1; `scripts/start` prints the address every time. From SP-017 the process opens the browser itself, and opening the program again brings the page back. |
| Calculating on read becomes slow | Reports over 2 s | Measured in the foundation with 20 000 transactions. The fallback — stored monthly totals — is an internal change of Reporting behind its port. |
| Moving to a server database on publication | Store adapters rewritten | Accepted: ports stay, SQL changes. Cheaper than carrying an abstraction layer now. |
| Scope is at the upper limit of "small" (pitch) | Many specs | The design adds no component beyond the stories; the specs round keeps each step small. |
| Variant `rust`: the build costs more than estimated | Budget and time | Estimate stated in section 11 and checked at the end of SP-001; the contract, data model and front end survive a change of back end. |
| Variant `rust`: calamine (0.x) or axum changes its API | Upgrade work in the reader or HTTP adapters | Versions pinned by `Cargo.lock`; each library is used in one adapter only, behind a port. |
| Variant `rust`: the executable is needed for an operating system other than this machine's | The person cannot run it there | SP-017: GitHub Actions builds and tests on Windows and on both kinds of Mac. |
| The file is not signed | Windows 11 with Smart App Control on blocks it with no exception; the others ask once | The guide says what appears and what to do. If it is blocked: a paid certificate or another computer, for the owner to decide |
| The owner loses the computer or the disk | Rules and corrections are lost; the files of the bank bring back only the movements | The guide says how to copy the data folder; "Definições" says it from SP-014 |
| Variant `python`: the spreadsheet readers stop being maintained | A flaw in the main untrusted path stays open | Values-only mode, size limits and defusedxml reduce exposure; the reader is behind `StatementReader` and can be replaced. |
| Local-only delivery: evidence re-run and history are on one machine, with no remote copy | A report could be altered, or the work lost, without a second party noticing | Accepted with OQ-3 (section 8). The ledger still detects edits of sealed reports; a private remote with a protected branch adds the missing layers when the user wants them. |
