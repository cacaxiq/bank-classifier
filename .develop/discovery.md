---
id: discovery
title: Discovery — Bank Classifier
status: awaiting-answers
date: 2026-12-26
author: po
round: 1 (understanding)
---

# Discovery — Bank Classifier

Round 1 of discovery: what the PO understood from the idea, and the questions whose answers change the product. No market research was done in this round. Nothing here is scope yet.

## What I understood

### The problem

A person looks at their bank statement and cannot tell where the money goes. The statement is a long, flat list of cryptic lines; the same shop appears under slightly different descriptions; bills, installments and loan payments are mixed with everyday spending. Building the picture by hand in a spreadsheet is tedious, so most people never do it.

### For whom

An individual managing **personal** accounts. Not companies: no invoices, no tax or accounting views, no multiple employees. I am assuming a person in Brazil (the idea was given in pt-BR and mentions "prestações" and "financiamento"); this is confirmed in question 5.

### What the product does

1. **Takes in a list of transactions** that the person got from their bank. The user was unsure whether to call this "import" or "export"; I read it as: the person *exports* a statement file from the bank and *imports* it into the product.
2. **Categorizes each transaction** (for example groceries, transport, housing, utilities, leisure).
3. **Groups payments that belong together**: transactions with the same or similar description or merchant are shown as one group, so the person sees "this place, this many times, this total".
4. **Separates committed spending from the rest**: recurring bills ("contas"), installments ("prestações") and loan or financing payments ("financiamento") are identified as such.
5. **Produces a financial report** showing where the person spends the most, by category and by group.
6. **Shows the month-by-month view**: totals per month and how spending evolves over time, overall and per category.

### What the product does not do (my reading — tell me if any of these is wrong)

- It does not serve businesses or handle business accounts.
- It does not move money, pay bills or connect to the bank to act on the account.
- It does not give investment or financial advice; it describes spending, it does not recommend.
- It is not a budgeting tool: no goals, spending limits or alerts in the first version.
- It does not track investments, assets or net worth.
- It is not shared between people (no family or couple accounts) in the first version.

### Assumptions I am making

- **A1.** The person is willing to export a file from their bank by hand; no automatic bank connection is needed to prove the value.
- **A2.** The transaction description is enough to categorize and group most transactions. This is the weakest assumption: bank descriptions are often truncated or generic (for example a Pix transfer to a person's name says nothing about what was bought).
- **A3.** A single user, looking at their own data, on their own device.
- **A4.** The report is read on screen; exporting it (PDF, spreadsheet) is not required to prove the value.

### Risks already visible

- **Sensitive data.** Bank statements are personal financial data (LGPD applies if the product stores or transmits them). Where the data lives is a product decision, not a detail — see question 3.
- **Categorization quality decides everything.** If too many transactions land in "other" or in the wrong category, the report is worthless. The person must be able to fix mistakes cheaply — see question 2.
- **File formats vary by bank.** Every bank lays out its export differently; supporting "any bank" can swallow the whole MVP — see question 1.
- **Double counting.** A credit card bill paid from the checking account, and transfers between the person's own accounts, look like spending but are not. How far the MVP goes here depends on question 4.

## Open questions

Ordered by impact on the product. The first option of each is my recommendation.

### Q1. How do transactions get into the product?

- **a) (recommended) Upload of a file exported from the bank, in OFX or CSV, from any bank.** OFX is a standard format most Brazilian banks offer, so one reader covers many banks; for CSV the person tells the product which column is the date, the description and the amount.
- b) Upload of CSV only, for one or two specific banks you name. Smallest to build, but works only for those banks.
- c) PDF statements. What people most often have at hand, but reading them is unreliable and expensive to get right.
- d) Automatic connection to the bank (Open Finance). Most convenient, but needs a regulated partner, contracts and cost — not a small project.

*Reason:* (a) reaches the most banks for the least effort and keeps the MVP small; (d) and (c) can come later without changing the rest of the product.

### Q2. How does categorization work, and can the person correct it?

- **a) (recommended) Rules, with correction that teaches.** The product ships with a starting list of categories and keyword rules; when the person changes a transaction's category, the product remembers it and applies it to every transaction with the same description, past and future. Categories and rules are visible and editable.
- b) Rules plus AI for what the rules do not recognize, with the same correction. Fewer transactions left uncategorized on the first import, but each use costs money and the statement lines are sent to an AI provider.
- c) AI only, with correction. Least setup, but results can vary between runs, there is a running cost, and all data leaves the device.
- d) Fixed rules, no correction. Cheapest, but the person cannot fix errors, which I consider unacceptable for a report meant to be trusted.

*Reason:* (a) is predictable, free to run, keeps the data private, and gets better with use; AI can be added later as an option for the leftovers (b) once we see how many transactions the rules miss.

### Q3. Where does it run, and where does the data live?

- **a) (recommended) In the browser, with the data staying on the person's device.** Nothing is uploaded to a server; no account or login; imports are kept on the device so the history accumulates. Limit: the data is on that one device and browser only.
- b) Web application with an account and data stored on a server. Works from any device and survives a lost computer, but the product then holds people's bank data: login, encryption, LGPD obligations and a larger security scope.
- c) Mobile app (phone). Where people look at their money most often, but exporting and picking a statement file on a phone is awkward, and it is the most to build.
- d) Program installed on the computer. Private like (a), but needs installing and updating.

*Reason:* (a) removes the largest risk (holding other people's financial data) and the largest cost (accounts and server security) while still proving the value. Note that (a) rules out AI categorization through a provider unless the person agrees to send data out.

### Q4. Which kinds of account does the first version handle?

- **a) (recommended) Checking account and credit card statements, imported as separate files, with the card bill payment not counted twice.** Most personal spending and nearly all installments are on the card; without it the report misses the main part.
- b) Checking account only. Smallest, but the credit card shows up as one large "card bill" line, hiding where that money went.
- c) Any number of accounts and cards, with transfers between the person's own accounts detected and excluded. Most accurate picture, but the matching logic is the kind of work that grows without limit.

*Reason:* (a) is the minimum for the report to answer "where do I spend the most" honestly; (c) is the natural next step.

### Q5. Which language and currency?

- **a) (recommended) Portuguese (Brazil) only, Brazilian real only**, with Brazilian date and number formats (dd/mm/yyyy, 1.234,56) and starting categories that fit Brazil (Pix, boleto, etc.).
- b) Portuguese and English, real only. Opens the door to other users later, but every text must exist twice from day one.
- c) Several languages and currencies. Only worth it if the first users are outside Brazil.

*Reason:* the first users and their banks are Brazilian; one language and one currency keep the MVP small, and adding a language later is routine work if we decide (b) now or later.

### Q6. Does the report cover only spending, or income as well?

- **a) (recommended) Spending in detail, income only as a monthly total.** The report shows categories, groups and evolution for money going out, plus "came in / went out / difference" per month.
- b) Spending only; money coming in is ignored. Simplest, but the person cannot see whether they spent more than they earned.
- c) Income and spending both categorized in full (salary, freelance, refunds, etc.). A complete cash-flow tool — more than the idea asked for.

*Reason:* the idea is about "where the money goes"; a single monthly income line gives the context for almost no extra work.

## What happens next

With the answers, round 2 produces the market research, the pitch (with a go / go-with-changes / no-go view), the roadmap, the PRD, the stories and the backlog.

## Answers (2026-12-26, from the user)

- **Q1 — input:** Portuguese banks only. Upload of CSV and Excel files from any Portuguese bank; the person maps the date, description and amount columns the first time and the product remembers the mapping per bank.
- **Q2 — categorization:** rules that learn from the person's corrections; categories and rules visible and editable. No AI.
- **Q3 — platform:** the application runs locally, but it must be built so that it can be published later if needed.
- **Q4 — accounts:** checking account and credit card, as separate files, with the card bill payment not counted twice.
- **Q5 — language and currency:** Portuguese of Portugal, euro, Portuguese date and number formats and local payment types (MB Way, Multibanco, direct debit).
- **Q6 — income:** income and spending are both categorized in full. This is larger than the PO's recommendation and was chosen by the user.
- **Market research:** Claude's own web research, deep, focused on Portugal.

The assumption that users are in Brazil was wrong: the product is for people with accounts in Portuguese banks.

## Decisions on open requirement points (2026-12-26, from the user)

- **Point 1 — a new rule versus an existing rule that also matches:** what is already defined has priority. The older rule stays valid and wins; a new rule does not override it. This replaces the PO's working definition "longest text wins" wherever the two conflict. The PO must update S-003 and the architect SP-006 (and SP-010 through it).
- Points 2 to 6 are still open for the PO.

## Requirement points resolved (2026-12-27)

Revision round by the PO. Points and readings are those of [[plan]] "Open requirement points". Nothing was left for the user. Changes are recorded in [[prd]] "Change history" (version 2).

| # | Point | Decision | Decided by | Criteria changed |
|---|---|---|---|---|
| 1 | New rule versus an existing rule that also matches | The older rule wins, whatever the text length; age is the creation order and is kept when a rule is edited; starting rules are the oldest, in the order of the starting list. The new rule is still created; before and after confirming, the person is told how many matching transactions stay with which older rule and that she must change or delete that rule for the new one to apply. "Longer text wins" and its tie-break are withdrawn. | User (principle); PO (wording, message) | S-003/AC-2, AC-3, AC-4 revised; AC-7 rewritten; AC-10, AC-11 added; S-004/AC-8, AC-9, AC-10 clarified; PRD §4 item 4, A4 |
| 2 | Changing a category's kind | Allowed for every category except "Por categorizar", starting ones included, after a confirmation that states how many transactions will count differently; transactions and rules stay; leaving "Despesa" removes the fixed-commitment mark. | PO | S-004/AC-11 added |
| 3 | Source of transactions moved by a category deletion | All go to the receiving category the person chose, with no re-evaluation at that moment; set by hand stays set by hand; the others are decided by no rule until a rule created or changed later matches them. The confirmation gives both counts. | PO | S-004/AC-5 clarified |
| 4 | Label of the kind of "Por categorizar" | "Por categorizar (conta como receita ou despesa conforme o sinal)"; no fixed-commitment mark. | PO | S-004/AC-1 clarified |
| 5 | Equal rows against earlier imports | By count, **not** the literal reading: of *m* equal rows in the file, as many are skipped as the account already holds (*n*); *m − n* are added. The literal reading could drop a real second purchase silently. | PO | S-002/AC-11 added; PRD A5 |
| 6 | Formula cell in Excel | The stored value when the file has one, otherwise empty; never the formula text, never evaluated; a row left without date or amount is rejected with its reason. | PO | S-002/AC-9 clarified |
| R1 | "How many transactions a rule currently matches" | Confirmed: the transactions the rule currently decides (not those set by hand or decided by an older rule). Added: the rules list is ordered oldest first. | PO | S-004/AC-7 clarified |
| R2 | "The last 12 months with data" | Confirmed: twelve calendar months ending at the most recent month with data. Added: with less than twelve months of data the range starts at the earliest month with data. | PO | S-007/AC-9 clarified |
| R3 | A deleted import and the import history | Confirmed: it leaves the history; nothing about it is kept. | PO | S-008/AC-1 clarified |
| R4 | New version of the starting rules in an existing store | Confirmed: only through "delete all data"; an update never touches the person's categories, rules or transactions. | PO | S-008/AC-5 clarified |

Specs the architect must revise: SP-006 (precedence, preview and message — point 1), SP-010 (precedence reused, list order, message on create/change), SP-007 (point 5, differs from its assumption), SP-008 (new S-004/AC-11; AC-5 confirmation counts; points 2–4 otherwise confirm its assumptions), SP-013 (short-history range), SP-004 and SP-002 (starting rules applied and stored in list order, oldest wins). SP-005 and SP-014 hold assumptions that were confirmed; only the criteria references change.
