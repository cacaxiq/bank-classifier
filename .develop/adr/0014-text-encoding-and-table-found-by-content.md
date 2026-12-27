---
id: "0014"
title: Text encoding and table found by content
status: accepted
date: 2026-12-27
author: architect
---

# 0014 Text encoding and table found by content

## Context

Real exports are UTF-16 little endian **without** a byte-order mark, start with ten or twelve lines of account data (account number and balances) and end with a sentence. The first design read UTF-8 or Windows-1252 with the header on the first line.

## Decision

1. **Encoding.** A byte-order mark decides. Without one, the presence of a zero byte separates the two families: none → UTF-8 if valid, otherwise Windows-1252; some → UTF-16 only, with the byte order given by the side the zeros are on (at least half of the pairs on one side, at most 1% on the other), strict decoding and no control characters. Otherwise the file is refused.
2. **Table.** The header is the first line, among the first 50 with content, that has at least three filled fields and known names for date, description and amount; without known names, the first such line followed by one with as many fields. Lines above it, and single-field lines after the last row, are outside the table: counted, never shown, stored or logged.
3. **Mapping.** Proposed from a data file of header names, by equality of the normalized text. The person sees it applied to the first rows and can change it.

## Alternatives

- **A statistical detection library.** A new dependency that answers with a probability; the zero-byte rule is exact for this kind of file.
- **Trying UTF-16 when UTF-8 fails.** Any Windows-1252 file of even length can decode as UTF-16 into nonsense. Rejected.
- **A ready-made format per bank.** Out of the MVP ([[prd]] §5), and header names cover it without naming a bank.
- **Asking the person for the header row every time.** Shows her account number on the screen for no reason, and asks a question the file answers.

## Consequences

- UTF-16 text whose characters are mostly outside the Latin range would be refused without a mark; no Portuguese statement is like that.
- A bank with other header names needs three clicks once per account; adding its names is a change of data.
- The finding and proposing functions work on rows of cells, so the spreadsheet reader reuses them (SP-005).

## Amendments

**2026-12-27, from cycle 03 (built by SP-005).** The header without known names was the first line of three filled fields followed by one as long. That took the first movement of a file without a header, and could take a line with the account number. It becomes the line right above the first line that looks like a movement (a readable date and a readable amount), and never a line with four or more digits in a field; without one the file is refused with `header_missing`. Alternative: accept a file without a header, with columns named by position; rejected because the remembered mapping finds its columns by name (SP-007). Two columns that match the same name, and a date whose parentheses say "valor", are no longer proposed.
