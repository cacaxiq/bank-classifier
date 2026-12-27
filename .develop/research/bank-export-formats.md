---
id: bank-export-formats
title: Bank export formats seen in real files
status: accepted
date: 2026-12-27
---

# Bank export formats seen in real files

Structure only. The files themselves stay outside the repository (`BANK_CLASSIFIER_SAMPLES_DIR`); no description, amount, account number or balance from them is ever copied here, into a fixture, a test name, a log or a report.

## Millennium bcp — checking account, "Saldos e movimentos", CSV

Seen in four exports covering one year, 476 rows.

| Aspect | What the file has |
|---|---|
| Encoding | **UTF-16 little endian, without a byte-order mark** |
| Lines | CRLF; every other apparent line in a byte-wise reader is an artefact of UTF-16 |
| Delimiter | `;`, no quotes |
| Before the header | 12 lines: bank address, title, "EXTRATO DA CONTA À ORDEM Nº ;<account number>", network, currency, four balances, "Data de:", "Data até:", blank lines |
| Header | **line 13**: `Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo` |
| Dates | `dd-mm-yyyy`, two columns (booking date, value date) |
| Amount | one signed column, **decimal point**, no thousands separator: `-9999.99` |
| Type | `Débito` or `Crédito`, always consistent with the sign |
| Balance | after the row, may be negative; the chain balance[i] = balance[i+1] + amount[i] holds for every row |
| Order | newest first |
| After the rows | one footer sentence with the bank address, then blank lines |
| Descriptions | up to 47 characters, about a quarter with trailing or repeated spaces; 7 carry a dd/mm inside |
| Leading words | COMPRA, TRF, TRF., DD, PAG, PAGSERV, LEV, IMPOSTO, VIS, COM.MAN.CONTA, SUBSCRICAO, JUR, MBW |

## Millennium bcp — credit card, "Saldos e movimentos", CSV

Seen in one export covering four months, 67 rows. Same encoding, line ends and delimiter as the checking account.

| Aspect | What the file has |
|---|---|
| Before the header | 10 lines: title "EXTRATO DA CONTA CARTÃO ;-"; currency, used balance, available balance and credit limit all shown as `-`; "Data de:", "Data até:" |
| Header | **line 11**: `Data de lançamento ;Data valor;Descrição;Rede;Montante` (the first name has a trailing space) |
| Amount | last column, decimal point. **The sign is the opposite of the checking account:** purchases, taxes and fees are positive; payments of the bill and refunds are negative |
| Network | `Visa` for purchases, `-` for everything else |
| Balance, type | not present |
| After the rows | the same footer sentence as the checking account |
| Order | not strictly newest first |
| Identity | no card or account number in the file |
| Duplicates | rows that are identical in every column exist inside one file, with no balance to tell them apart |

**The bill.** Every payment seen in the checking account in the same period (`VIS PAGAMENTO CARTAO`) has a row of equal amount on the card (`PAGAMENTO …`, negative), booked 2 to 13 days earlier. Pairing needs the amount and a window of days, not the same date.

## What it proves

- Exports **overlap**: two pairs of files repeat 33 and 45 rows. Skipping duplicates is needed on the first day of use.
- Two pairs of rows are equal in date, description and amount and are **different movements** (the balance differs). Skipping by equality alone would lose real money; counting, or the balance when present, does not.
- The metadata carries the full account number. It must not be shown, stored or logged.

## Not seen yet

An `.xls` or `.xlsx` export, and any other bank.
