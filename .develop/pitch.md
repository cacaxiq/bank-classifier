---
id: pitch
title: Pitch — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: po
---

# Pitch — Bank Classifier

## Problem

A person with accounts in Portuguese banks cannot tell from the statement where the money goes. The statement is a flat list of cryptic lines; the same shop appears under different descriptions; bills, installments and loan payments are mixed with everyday spending; and a card bill paid from the checking account looks like one more expense. Doing this by hand in a spreadsheet is tedious, so most people never do it.

## For whom

One individual with **personal** accounts (checking account and credit card) in Portuguese banks, who is willing to download a statement file once a month and does not want to hand bank credentials or bank data to a third party.

## Value proposition

Drop in the file your bank gives you; get, in minutes, a report in Portuguese of what came in, what went out and where it went — by category, by merchant and month by month — that gets more accurate every time you correct it, with your data never leaving your computer.

## Existing alternatives (research)

**How this was researched — read before trusting it.** `research.tool: none`, so this is the PO's own web research (search only), focused on Portugal. Page fetching was blocked in this session (`www.boonzi.pt`, `www.deco.proteste.pt`, `www.comparaja.pt` did not resolve — the hosts are outside the session's allowed network). Everything below therefore comes from **search-result summaries, not from pages opened and read**; vendor pricing pages were not seen. Prices are indicative and several are old or from affiliate sites. Nothing was invented; where sources disagree or are old, it says so.

| Alternative | How data gets in | Price (as found) | What matters for us |
|---|---|---|---|
| **Boonzi** (Portuguese desktop software) | Copy/paste or import of the e-banking statement; the user maps each statement column; auto-categorization. Said to handle "the main Portuguese banks" [S1][S2][S3] | Old figures only: one-off licence €34.71 for 3 computers (article ~4 years old); free "Light" version with ads after a 30-day trial; a 2014 source says €39.90 + €2/month for mobile [S4][S5]. Current price **not found** | The closest product to this idea, and local. No evidence found of recent updates or of its current status; reviews not found [S6] |
| **Wallet by BudgetBakers** | Bank sync (Premium) and CSV/XLS/OFX import through the web app [S7][S8] | PT App Store listing shows in-app purchases of €5.99, €22.99 and €59.99 (lifetime); may be outdated [S9] | Bank sync is the dominant complaint: connections break, support slow; users also cannot create their own main categories [S10][S11]. Portuguese bank list not confirmed |
| **Money Manager, Toshl Finance, Gastos** (the three DECO PROteste assessed, April 2025) | Mainly manual entry; Money Manager has no automatic integration with Portuguese banks [S12][S13] | Free plans; Toshl paid plan reported between ~$20 and ~$40/year, sources conflict [S14] | DECO found no evidence they share sensitive data with third parties [S12]. Manual entry is the cost |
| **Spendee, YNAB** | Bank sync as a paid feature; YNAB direct import for "select US, Canadian, UK and EU banks" [S14] | Spendee Premium $5.99/month or $35.99/year; YNAB $14.99/month or $109/year [S14] | Budgeting tools first; Portugal coverage not confirmed; not in pt-PT focus |
| **Bank apps: BPI, novobanco, ActivoBank, Caixadirecta, Dabox (CGD)** | Automatic, including other banks' accounts through PSD2/SIBS aggregation (ActivoBank: 17 national banks) [S15][S16][S17][S18] | Free for the bank's customers | BPI and novobanco categorize automatically into predefined categories; Dabox had 8 categories / 46 subcategories and "learns" (2019 sources — current status not verified) [S15][S17][S18]. This is the strongest free alternative |
| **Actual Budget, Firefly III** (open source, self-hosted) | CSV/OFX/CAMT import with rules; most self-hosters do a periodic CSV import [S19][S20] | Free; you host it | Local and rule-based like this idea, but technical to install, English-first, not built around Portuguese statements |
| **A spreadsheet** | Manual | Free | The real incumbent for people who do this at all |

**Open Banking (PSD2) as a way in.** It exists in Portugal (the bank apps above use it), but for an independent product it needs a regulated provider. The free tier most hobby projects used (GoCardless Bank Account Data, ex-Nordigen) is reported closed to new sign-ups [S21][S22]. This supports the user's decision to start with file import.

**What users complain about** (evidence is thin and mostly international): bank sync breaking and slow support [S10][S11]; rigid categories [S10]; bank-side categorization being confusing [S23]; a Portuguese bank's spreadsheet export arriving empty (one complaint, Banco CTT) [S24]. No Portuguese user-forum evidence was found — that search returned Brazilian content only.

**How this idea differs.** (1) Local: no bank credentials, no third party holds the data. (2) Built for Portuguese statements: pt-PT, euro, decimal comma, MB Way / Multibanco / direct-debit wording, any bank through column mapping. (3) Categories and rules are the person's own, visible and editable, and they learn from corrections — against fixed bank categories. (4) Checking account and card together without double counting. Be honest about it: Boonzi already claims (1)–(3) in some form, and the bank apps give automatic categorization for free with zero effort. The difference is real but narrow.

## Business model

None in the MVP: it is a local tool for the person who runs it, at no cost beyond the build. The user asked that it be **publishable later**; if that happens, the realistic models are a one-off licence (Boonzi's model, ~€35–60 by the figures above) or a low yearly subscription (~€20–40, where Toshl and Spendee sit). The research gives no evidence that people in Portugal will pay for file-based categorization when bank apps do it for free. Treat revenue as unproven.

## How success is measured

- **Categorization rate:** by the third monthly import from the same bank, at least 85% of transactions are categorized without the person touching them (measured as: 1 − share left in "Por categorizar" or corrected by hand).
- **Time to report:** first file to first report in under 5 minutes; a later month from the same bank in under 1 minute (no mapping again).
- **Corrections fall:** the number of manual corrections per import decreases from one month to the next.
- **Totals are right:** income, spending and balance per month match the bank statement to the cent, with card bill payments counted once.

## Critical view

**Strengths**
- Clear, common problem; small and well-bounded first version.
- Local data removes the biggest objection to this kind of product (handing over bank access) and most of the regulatory weight.
- No dependence on any bank API, provider or contract.

**Weaknesses**
- Monthly manual download is friction; bank apps need none.
- The differentiation against Boonzi and bank apps is narrow.
- Works only as well as the description text allows.

**Weakest assumptions**
1. **Every Portuguese bank offers a usable CSV or Excel export of personal-account and card movements.** Not confirmed: found for Millennium bcp (Excel) [S25] and Abanca [S26]; for Caixadirecta personal accounts the search found **no** confirmation [S27]; card movements often come only as a PDF statement [S27]. If the user's own bank does not export, the product is useless to them.
2. **The description is enough to categorize.** MB Way transfers and transfers to a person's name say nothing about what was bought; these will stay uncategorized or need a manual choice every time.
3. **People keep importing every month.** Abandonment after the first report is the normal fate of these tools.
4. **Column mapping is simple enough for a non-technical person.** Real exports have title rows, separate debit/credit columns, balance columns and footers.

**Main risks**
- *Export formats* (assumption 1 and 4) — mitigation: get real sample files from the user's banks before the import stories are specified.
- *Double counting and transfers* — wrong totals destroy trust faster than a wrong category; covered by a dedicated story and by the "matches the statement to the cent" measure.
- *Scope growth* — full income categorization (the user's choice, larger than recommended), grouping, commitments, two account types and reports are already a lot for a "small" project; the MVP below is at the upper limit of small.
- *Publication* — the day it is published it stops being a household tool: GDPR applies in full to whoever operates it (controller duties, privacy notice, erasure, breach notification), plus authentication and hosting in the EU. Not a cost of the MVP, but a real cost later.

## Recommendation: **go, with changes**

Go — as a small local product, which is what was asked and is cheap to validate. The commercial case is **not** demonstrated and should not be assumed. The changes:

1. **Before the import stories are specified, the user provides one real export file per bank and account type they use** (with amounts and names altered if they prefer). This tests the weakest assumption for almost nothing.
2. **"Bills, installments and financing" are identified through categories marked as fixed commitments**, which the person can edit, not through automatic detection of recurring payments. Automatic detection is on the roadmap as "next". This is the one place where the MVP is simpler than what the idea could be read to mean — approve or reject it explicitly.
3. **Publication is a separate, later decision** with its own go/no-go; the MVP only avoids choices that would block it.

## Suggestions (not in scope until accepted)

| # | Suggestion | What it brings | What it costs |
|---|---|---|---|
| 1 | Import of PDF statements | Covers banks and cards that only give a PDF — possibly the only way in for some cards | High: unreliable extraction, per-bank layouts, heavy testing |
| 2 | Automatic detection of recurring payments (subscriptions, installments) | Finds commitments the person forgot; a "subscriptions I pay" view | Medium: detection logic plus a review screen; false positives need handling |
| 3 | Export of the report (PDF and Excel) | Share with a partner or accountant; keep a record | Low to medium |
| 4 | Backup and restore of all data to one file | Protection against losing months of corrections; also the portability answer if published | Low |
| 5 | Password and encryption of the local data | Protects financial data on a shared or stolen computer | Medium; a lost password means lost data |
| 6 | Monthly budget per category with a warning when exceeded | Turns the report into a tool for acting, not only looking | Medium; moves the product toward budgeting, which is crowded |
| 7 | Split one transaction across categories (for example a supermarket purchase that includes fuel) | More accurate categories | Low to medium; complicates the correction flow |
| 8 | Ready-made column mappings for the main Portuguese banks | Removes the mapping step for most people | Low per bank, but needs real files from each bank and upkeep when banks change them |

## What a deeper study would add

Opening and reading the vendor pages (current Boonzi price and status, Wallet's Portuguese bank list); app-store reviews in Portugal; Portuguese forums and Portal da Queixa on personal-finance apps; a check, bank by bank, of what personal homebanking exports (format, columns, card movements); traffic and download estimates (the Similarweb and Ahrefs connectors failed to connect in this session); and interviews with five to ten people who track their spending today.

## Sources

Consulted on 2026-12-26 through web search; summaries only, pages not opened.

- [S1] Doutor Finanças, on Boonzi — https://www.doutorfinancas.pt/?p=22274
- [S2] Boonzi, "Boonzi Desktop v1.16: novo sistema de importação" — https://www.boonzi.pt/boonzi-desktop-v1-16-novo-sistema-de-importacao/
- [S3] Boonzi, "O Boonzi passo-a-passo: guia de iniciação" — https://www.boonzi.pt/o-boonzi-passo-a-passo-guia-de-iniciacao/
- [S4] Poupa e Ganha, on Boonzi — https://poupaeganha.pt/boonzi/
- [S5] Observador (2014), "Saiba como controlar as despesas num smartphone" — https://observador.pt/2014/07/01/saiba-como-controlar-as-despesas-do-mes/
- [S6] SaaS Browser, Boonzi listing — https://saasbrowser.com/saas/343603/boonzi
- [S7] TechRadar, Wallet review — https://www.techradar.com/reviews/wallet-finance-management
- [S8] Expatica, budgeting apps guide — https://www.expatica.com/lu/finance/money-management/best-budgeting-apps-luxembourg-2174850/
- [S9] App Store Portugal, "Wallet - Finanças pessoais" — https://apps.apple.com/pt/app/wallet-finan%C3%A7as-pessoais/id1032467659
- [S10] Trustpilot, budgetbakers.com — https://no.trustpilot.com/review/budgetbakers.com
- [S11] Finder UK, Wallet by BudgetBakers review — https://finder.com/uk/wallet-budgetbakers-review
- [S12] DECO PROteste, "Apps de finanças pessoais: 3 opções seguras" — https://www.deco.proteste.pt/familia-consumo/orcamento-familiar/noticias/apps-financas-pessoais-3-opcoes-seguras-gerir-seu-dinheiro
- [S13] Santander Salto, "Apps para controlar despesas em Portugal" — https://www.santander.pt/salto/apps-para-controlar-despesas-portugal
- [S14] Pricing round-ups (affiliate-style, USD): https://getfinny.app/blog/ynab-pricing-2026 · https://venture-lab.org/2026/best-budgeting-apps-2026/ · https://pocketclear.app/blog/cheapest-budgeting-apps-2026.html
- [S15] Pplware, "App do banco BPI permite aceder a contas de outros bancos" — https://pplware.sapo.pt/informacao/app-bpi-acesso-bancos/
- [S16] App Store, ActivoBank — https://apps.apple.com/mx/app/activobank/id344521216
- [S17] App Store, novobanco — https://apps.apple.com/us/app/novobanco/id1523033450?l=en
- [S18] ECO (2019), "Saiba como funciona a Dabox, a nova app da Caixa" — https://eco.sapo.pt/2019/09/25/saiba-como-funciona-a-dabox-a-nova-app-da-caixa
- [S19] Beancount.io, Firefly III vs Actual Budget — https://beancount.io/blog/2026/07/26/firefly-iii-vs-actual-budget-self-hosted-open-source-budgeting-guide
- [S20] Firefly III data importer — https://github.com/firefly-iii/data-importer
- [S21] Firefly III documentation, GoCardless import — https://docs.firefly-iii.org/how-to/data-importer/import/gocardless/
- [S22] Invoice Ninja forum, "GoCardless/Nordigen service no longer available" — https://forum.invoiceninja.com/t/gocardless-nordigen-service-no-longer-available-alternative-needed/22576
- [S23] Tecnoblog community (Brazil), on bank categorization — https://tecnoblog.net/comunidade/t/itau-super-app-estreia-controle-de-gastos/147944?tl=ja
- [S24] Portal da Queixa, Banco CTT export complaint — https://portaldaqueixa.com/brands/banco-ctt/complaints/banco-ctt-erro-na-exportacao-de-movimentos-bancarios-e-falta-de-resolucao-pelo-apoio-ao-cliente-161894026
- [S25] Millennium bcp, Digital News (Excel export) — https://ind.millenniumbcp.pt/pt/negocios/Documents/Digital_News_agosto.pdf
- [S26] Abanca, "Em que formatos posso descarregar os dados?" — https://www.abanca.pt/pt/empresas/ajuda/em-que-formatos-posso-descarregar-os-dados/
- [S27] CGD, Documentos Digitais and account statement pages — https://www.cgd.pt/Particulares/Documentos-Digitais/Pages/DocumentosDigitais-Adesao.aspx · https://www.cgd.pt/Particulares/Contas/Contas-a-Ordem/Pages/Extracto.aspx
- [S28] GDPR Article 2 (household exemption) and recital 18 — https://gdpr-text.com/pt/read/article-2
- [S29] EDPB, "O que são dados pessoais?" (special categories) — https://www.edpb.europa.eu/sme/learn-the-basics/data-protection-basics_pt
