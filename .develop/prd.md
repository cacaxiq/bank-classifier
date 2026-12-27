---
id: prd
title: PRD — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: po
version: 3
---

# PRD — Bank Classifier

Product requirements for the MVP. Why and for whom: [[pitch]]. At a glance: [[roadmap]]. Stories: [[backlog]]. The user's decisions are in [[discovery]] ("Answers") and override earlier recommendations.

## 1. Product in one paragraph

A person with personal accounts in Portuguese banks uploads the statement files the bank provides (CSV or Excel) for a checking account and a credit card. The product categorizes every transaction — money in and money out — with rules that are visible, editable and learn from corrections; groups payments to the same place; avoids counting the card bill twice; and shows a monthly report of income, spending, fixed commitments and evolution over time. It runs on the person's own computer. Interface in Portuguese of Portugal, amounts in euro.

## 2. Personas

**Marta, the account holder (the only persona in the MVP).** Adult with a checking account and a credit card in one or two Portuguese banks. Uses homebanking, is comfortable downloading a file and opening a spreadsheet, is not technical. Wants to know where the money goes without typing transactions one by one and without giving anyone access to her bank. Looks at this once a month.

There is no administrator, no second user and no support persona in the MVP.

## 3. Main journeys

**J1 — First time (target: under 5 minutes).** Marta downloads last month's movements from homebanking → opens the product → creates an account entry ("Conta à ordem CGD") → uploads the file → tells the product which column is the date, the description and the amount → sees the transactions already categorized and the totals by category → corrects the few that are wrong; each correction offers a rule.

**J2 — Every month (target: under 1 minute).** Downloads the new file → uploads it to the same account → no mapping asked → transactions already seen are skipped → opens the monthly report.

**J3 — Adding the card.** Creates a second account of type credit card → uploads the card file → the checking-account line that pays the card bill is treated as an internal transfer → spending is counted once.

**J4 — Reading the report.** Picks a month → sees income, spending and balance; spending by category; fixed commitments against the rest; the places where she spends most → switches to the evolution view to compare months.

**J5 — Tidying up.** Opens categories and rules → renames a category, adds one, marks one as a fixed commitment, deletes a rule that was wrong.

**J6 — Leaving.** Deletes one import that was uploaded by mistake, or deletes everything.

## 4. MVP scope

Each item is covered by the stories named; the acceptance criteria in the story files are the definition.

1. **Import** of CSV and Excel (`.xlsx`, `.xls`) statement files from any Portuguese bank, with a column mapping the person defines once and the product remembers per account; Portuguese date and number formats; amount in one signed column or in separate debit and credit columns; duplicates skipped on re-import; a rejected file explains why. — S-001, S-002
2. **Accounts** of two types, checking account and credit card, each receiving its own files. — S-001, S-005
3. **Categorization by rules** of every transaction, income and spending alike, with a starting set of categories and rules suited to Portugal (supermarkets, utilities, MB Way, Multibanco, direct debits, salary…) delivered as editable data. What no rule matches goes to "Por categorizar". — S-001
4. **Learning from corrections:** changing a transaction's category offers a rule built from its description; once confirmed it applies to the other matching transactions and to future imports; when two rules match the same transaction the older one wins, and the person is told when a new rule is held back by an older one; a category chosen by hand is never overwritten by a rule. — S-003
5. **Categories and rules are the person's:** list, create, rename, delete; each category has a kind (income, spending, internal transfer) and spending categories can be marked as fixed commitment. — S-004
6. **No double counting:** transactions in internal-transfer categories (card bill payment, transfers between own accounts) are left out of income and spending totals. — S-005
7. **Grouping** of transactions by merchant or description, with count and total. — S-006
8. **Monthly report and evolution:** income, spending and balance per month; breakdown by category for both; fixed commitments against the rest; top groups; month-by-month evolution in total and per category. — S-007
9. **Deletion** of one import or of all data. — S-008

**Decision to confirm with the pitch.** "Bills, installments and financing" are identified in the MVP through categories marked as *fixed commitment* (starting set: Habitação, Contas da casa, Prestações e créditos, Seguros, Subscrições — editable), not by automatic detection of recurring payments. Automatic detection is in "Next" on the roadmap.

## 5. Out of MVP

Kept here so nothing is lost; each needs the user's approval to enter scope.

- PDF statements; OFX, MT940 and other formats.
- Automatic bank connection (Open Banking / PSD2).
- Automatic detection of recurring payments and subscriptions.
- Ready-made mappings per bank (the person maps once instead).
- Automatic matching of the card bill payment with the card statement total; the MVP relies on the internal-transfer category.
- Splitting one transaction across categories.
- Sub-categories (one level of categories in the MVP).
- Budgets, goals, alerts, forecasts, advice.
- Export of reports or of data (PDF, Excel, CSV); backup and restore.
- Password, encryption of the stored data, sign-in, multiple users, sharing.
- Publication as an online service and everything it requires.
- Savings, investment, loan accounts as accounts; net worth; currencies other than euro.
- Languages other than Portuguese of Portugal.
- Mobile app; use on a phone-sized screen is not a target.
- Business accounts, invoices, tax views (IRS, e-Fatura).
- Any use of AI or of an external service for categorization (user decision: rules only).

## 6. Non-functional requirements

| Area | Requirement |
|---|---|
| Language | All interface text in Portuguese of Portugal (pt-PT), not Brazilian Portuguese. Interface text is not hard-coded in the screens, so another language can be added later without rewriting them. |
| Formats | Amounts shown as `1 234,56 €`; dates as `dd/mm/aaaa`; months by name in Portuguese; week starts on Monday. |
| Import formats accepted | Dates `dd-mm-aaaa`, `dd/mm/aaaa`, `aaaa-mm-dd`; decimal comma with or without thousands separator (`1.234,56`, `1234,56`) and decimal point (`1234.56`); CSV separated by `;`, `,` or tab; text encodings UTF-8, Windows-1252/ISO-8859-1 and UTF-16 with or without a byte-order mark (accented characters must come out right). |
| Performance *(assumption — targets to confirm)* | A file of 5 000 rows is imported and categorized in under 10 seconds; any report screen opens in under 2 seconds with 24 months and 20 000 transactions, on an ordinary laptop. |
| Accuracy | Monthly totals of income and spending equal the sum of the bank's lines to the cent. Money is never rounded or held in a way that loses cents. |
| Platforms | Runs on the person's computer (Windows, macOS, Linux) and is used through a current desktop browser (Chrome, Edge, Firefox, Safari). The technology is the architect's decision. |
| Publishable later | Nothing in the MVP may assume there will only ever be one user or one machine: data belongs to an owner, configuration (addresses, storage location) is not fixed in the code, and sign-in can be added without redoing the screens. |
| Accessibility | WCAG 2.2 AA (project configuration): keyboard operation, contrast, labels; charts have a table equivalent and never rely on colour alone. |
| Offline | Works with no internet connection. |
| Errors | Every failure the person can cause (wrong file, wrong mapping) produces a message in pt-PT that says what is wrong and what to do; failures are logged with their cause, without transaction data. |
| Nothing personal in the code | Categories, rules, mappings and thresholds are data the person can see and edit; none is specific to the person who built the product. |

## 7. Security requirements

**Sensitive data.** Everything the person uploads: dates, amounts, descriptions, balances if present, account names, IBAN or card numbers if the file contains them. Descriptions often carry **other people's names** (MB Way and bank transfers), so third parties' personal data is present too. Derived data is equally sensitive: categories, rules (they reveal habits) and reports. Financial data is not one of the GDPR's "special categories" *(PO's reading of Article 9; not confirmed by the research — see pitch [S29])*, but it is high-risk data and is treated as such.

**Who may see what.** In the MVP, only the person using the computer where the product runs. The product must not be reachable from other machines on the network. There is no remote access, no administrator view and no support access.

**Authentication.** None in the MVP: a local, single-user tool relies on the computer's own user account. This is an accepted risk on a shared computer (see suggestion 5 in the pitch). **Condition for publication:** sign-in with strong authentication and per-user separation of data must exist before the product is reachable from the internet; publishing without it is not allowed.

**Data in transit and outside the machine.**
- SR-1 The product sends no transaction data, description, amount, rule or file to any external service. No analytics, telemetry, error reporting, fonts, scripts or maps loaded from the internet.
- SR-2 The uploaded file is read and not kept: after import only the extracted transactions remain; no copy of the original file is left in temporary or permanent storage. What the file says outside the table of movements (account number, holder, balances) and the balance of each row are not kept either.

**Data at rest.**
- SR-3 Data is stored only on the person's machine, in one place the person is told about (so they can back it up or delete it).
- SR-4 The stored data and any sample or test files with real data are never placed in the versioned repository; tests use invented data only.

**Input handling.**
- SR-5 Uploaded files are untrusted: size limit (assumption: 10 MB), only the accepted types, macros and formulas in spreadsheets are never executed or evaluated, external links in a file are never followed.
- SR-6 Text from the file (descriptions) is always shown as text; it can never run as code in the interface.
- SR-7 A cell that begins with `=`, `+`, `-` or `@` is data, never a formula — relevant now for display and later for any export.

**Logs and audit.**
- SR-8 Logs record events and causes (import started, rows read, rows rejected and why) but never descriptions, amounts, names, IBANs or card numbers.
- SR-9 The person can see the history of imports: when, which file name, which account, how many transactions added and skipped. That is the audit trail the MVP needs. Rule changes are visible in the list of rules (who and when is not needed with one user).

**Deletion.**
- SR-10 The person can delete one import or all data; deletion is real (nothing is kept "inactive") and is confirmed first. — S-008

**Compliance (GDPR / RGPD, Portugal — authority: CNPD).**
- *Local use:* a person processing their own statements at home falls under the household exemption (Article 2(2)(c)), so no formal obligations arise for the user. The team still builds to the principles — minimisation, purpose, deletion — because the data is sensitive and because of the next point.
- *If published:* recital 18 keeps the regulation applicable to whoever provides the means of processing. The operator becomes responsible for: a legal basis and a privacy notice in Portuguese; rights of access, rectification, erasure and portability; retention limits; records of processing; breach notification to the CNPD within 72 hours; hosting and sub-processors in the EU with contracts; and an assessment of whether a data-protection impact assessment is needed. None of this is MVP work; all of it is a condition of publication. **This is not legal advice; a lawyer or DPO must confirm before publication.**
- Banking secrecy and PSD2 do not apply: the product never connects to a bank and never holds credentials.

## 8. Assumptions

Marked as assumptions; each is to be confirmed or corrected.

- **A1.** The user's banks offer a CSV or Excel export of movements for the checking account **and** for the credit card. *Confirmed on 2026-12-27 for one bank, in CSV, for both account types ([[bank-export-formats]]); Excel and other banks are still unconfirmed.*
- **A2.** One row of the file is one transaction, with at least a date, a description and an amount (or debit and credit). *Confirmed for the files seen; lines outside the table are not rows.*
- **A3.** The description is enough to categorize most transactions; those that are not (transfers to a person) stay in "Por categorizar" until the person chooses.
- **A4.** A rule is "the description contains this text", ignoring upper/lower case and accents, optionally limited to money in or money out. Nothing more elaborate is needed in the MVP. When several rules match, the one created first decides (user decision, 2026-12-27): what is already defined has priority; the starting rules are the oldest, in the order of the starting list.
- **A5.** The same transaction appearing twice is recognised by same account, date, amount and description. Two genuinely identical purchases on the same day in the **same file** are both kept; the check applies only against earlier imports, and by count: of *m* equal rows in a file, as many are skipped as the account already holds and the rest are added (S-002/AC-11).
- **A6.** The transaction date used for the monthly report is the movement date chosen in the mapping (not the value date).
- **A7.** A single person uses the product on a computer they trust.
- **A8.** The performance and file-size figures in sections 6 and 7 are targets set by the PO, not measured needs.
- **A9.** On the card account, purchases are spending; refunds and the bill payment received are not income (the payment received is an internal transfer).

## 9. Starting categories (data, editable)

Delivered with the product so the first report is useful; the person can change all of it.

- **Spending:** Supermercado · Restauração · Transportes e combustível · Saúde · Educação · Lazer e cultura · Compras · Viagens · Levantamentos · Comissões bancárias · Impostos e Estado · Transferências enviadas · Outras despesas
- **Spending, fixed commitment:** Habitação (renda ou prestação da casa) · Contas da casa (água, luz, gás, telecomunicações) · Prestações e créditos · Seguros · Subscrições
- **Income:** Salário · Pensões e prestações sociais · Reembolsos · Transferências recebidas · Juros e rendimentos · Outras receitas
- **Internal transfer (not counted):** Pagamento do cartão de crédito · Transferência entre contas próprias
- **Por categorizar** — where anything no rule matches is placed; counted in totals according to its sign.

## 10. Change history

| Date | Version | Change | Reason | Record |
|---|---|---|---|---|
| 2026-12-26 | 1 | First version | Round 2 of discovery, from the user's answers | — |
| 2026-12-27 | 2 | **Rule precedence: the older rule wins.** S-003/AC-7 rewritten; AC-2, AC-3, AC-4 revised; AC-10 (the person is told when a new rule is held back and what to do) and AC-11 added; the notes "longer text wins" and "equal length: most recent wins" withdrawn. S-004/AC-8, AC-9, AC-10 aligned. Section 4 item 4 and A4 updated. | User decision on open point 1: what is already defined has priority | [[discovery]] "Requirement points resolved (2026-12-27)" |
| 2026-12-27 | 2 | **Changing a category's kind** is allowed for every category except "Por categorizar", with a confirmation; leaving "Despesa" removes the fixed-commitment mark — S-004/AC-11 added. | Open point 2 (PO): S-004/AC-6 implied it and no criterion described it | same |
| 2026-12-27 | 2 | **Deleting a category:** all its transactions go to the receiving category without re-evaluation; set by hand stays set by hand, the others are decided by no rule until a later rule matches them — S-004/AC-5 clarified. | Open point 3 (PO) | same |
| 2026-12-27 | 2 | **Kind of "Por categorizar"** shown as "Por categorizar (conta como receita ou despesa conforme o sinal)" — S-004/AC-1 clarified. | Open point 4 (PO) | same |
| 2026-12-27 | 2 | **Duplicates compared by count:** of *m* equal rows, as many are skipped as the account already holds, the rest are added — S-002/AC-11 added, A5 revised. | Open point 5 (PO): the literal reading could drop a real transaction without the person noticing | same |
| 2026-12-27 | 2 | **Formula cells** show the stored value or nothing, never the formula text — S-002/AC-9 clarified. | Open point 6 (PO) | same |
| 2026-12-27 | 2 | Four readings confirmed and written down: a rule's count is the transactions it decides, list ordered oldest first (S-004/AC-7); "last 12 months with data" (S-007/AC-9); a deleted import leaves the history (S-008/AC-1); starting rules are refreshed only by "delete all data" (S-008/AC-5). | Readings listed by the architect in [[plan]] | same |
| 2026-12-27 | 3 | **Real bank exports, checking account and credit card** (written by the architect, holding the PO's pen for this revision only). S-001/AC-12 (the real layout), AC-13 (columns proposed from the header names) and AC-14 (account number and balances never shown, stored or logged) added; AC-7 clarified (lines outside the table are not rejected rows). S-002/AC-2 revised (header row proposed, text above it not shown) and AC-12 added (overlapping exports, each movement once). S-005/AC-2 revised (the sign choice is proposed). Section 6 (UTF-16), SR-2, A1 and A2 updated. | Real exports arrived; the first usable version must read them | [[bank-export-formats]] |
| 2026-12-27 | 3 | **Rule proposed for a group:** S-006/AC-7 revised — pre-filled with the part that names the place, not the group's name. | Real descriptions carry a card number in the middle; a rule with the group's name, which has the number removed, would match only a minority of them | same |
| 2026-12-27 | 3 | S-007/AC-2 (story version 2): the figure "Saldo" is called "Receitas menos despesas". | QA of cycle 04: it would be taken for the bank balance. Decided by the team under the owner's autonomy grant | SP-012 |
| 2026-12-27 | 3 | S-003/AC-10 revised: the message for held-back movements says what the person can do before the rules list exists. | QA of cycle 05: it pointed to a list that does not exist yet. Decided by the team under the owner's autonomy grant | SP-006, SP-010 |
| 2026-12-27 | 3 | S-003/AC-12 added: a movement sent back to "Por categorizar" is no longer set by hand, and later rules can take it. | QA of cycle 05: no later rule could take it, and nothing said so. Decided by the team under the owner's autonomy grant | SP-010 |
| 2026-12-27 | 3 | S-004/AC-5 revised: movements of a deleted category go back to "Por categorizar" and can be taken by later rules. | Same rule for every movement without a category (ADR 0017). Decided by the team under the owner's autonomy grant | SP-008 |
| 2026-12-27 | 3 | S-006 (story version 2): only its note changed, no criterion. | Group key of transfers and payments, prepared for SP-009 | SP-009 |
| 2026-12-27 | 3 | S-004/AC-5 revised (story version 3): joining two categories keeps the rules. | QA of cycle 09: the next month came uncategorized. Decided by the team under the owner's autonomy grant | SP-008 |
