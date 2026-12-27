# Review — cycle 03

Scope: SP-003 version 3, tasks T-041, T-042, T-009, T-037, T-010, T-011 and T-043. Reviewed: the staged change in `backend/`, `contracts/` and `web/`. The full verification was not repeated (`verify.md`: PASSED). Experiments ran on a copy of the staged files in a temporary folder, with invented data only.

## Blocking

None.

## Suggestions

In 1 to 4 the code does what the letter of the spec says; the rule itself leaves a gap. None of them happens with the structure of the real exports recorded in `bank-export-formats.md`. Each was confirmed with a probe on the product's reader and preview.

1. **`backend/core/src/importing/row.rs:82` (architect, then dev-backend; before SP-005): a row whose columns moved can be imported with a wrong amount.** Behavior 6 rejects a row only when a field *beyond the header* is not empty. When the last cell of the row is empty, the extra field is empty too and nothing is noticed.
   - Confirmed: under `Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo`, the row `05-03-2026;05-03-2026;LOJA;12;-5.00;Débito;` is read as "LOJA", **+12,00 €** instead of -5,00 €. With a balance in the last cell it is rejected, as TC-7 asks.
   - It needs a description with `;` followed by a number, and an empty last cell. Empty cells become common with the debit and credit columns of SP-005.
   - For example, also reject a row with more fields than most rows of the file. Rows that only end in extra `;` in the whole file must stay accepted.
2. **`backend/core/src/importing/table.rs:97` (architect; SP-005): in a file without a header row, the first movement is lost without being told.** It becomes the header.
   - Confirmed: `01-02-2026;X;-1.10` followed by `02-02-2026;Y;-1.00` gives the columns "01-02-2026", "X" and "-1.10", and an ignored count of 0. The person can map them, and the first movement is neither imported nor listed as left out.
   - The only sign is the odd names in the selects. The spec lists this file as "not seen". A header line that has a readable date and a readable amount could be refused or announced.
3. **`backend/core/src/importing/table.rs:100` (architect; SP-005): with unknown header names, a line of account data can be taken as the header and shown.** This is against the intent of S-001/AC-14.
   - Confirmed: `Conta;0000MARCA;EUR`, then another line with three fields, then a header with unknown names. The columns returned are "Conta", "0000MARCA" and "EUR". The person cannot choose another header until SP-005.
   - It needs a bank with unknown names and with account data of three or more filled fields.
4. **`backend/core/src/importing/table.rs:130` (architect, dev-backend): removing the text in parentheses can propose the wrong column.**
   - Confirmed: with `Data (valor);Data (lançamento);…` the value date is proposed, which Behavior 4 says never happens. With `Montante (USD);Montante (EUR)` the dollars are proposed.
   - The choice is visible and can be changed. Propose nothing for a role when two columns match the same name, and never match a date whose parentheses say "valor".
5. **Card export before SP-011 (orchestrator, for the user): do not import it yet.** The spec leaves it out on purpose, but the screen accepts it: TC-4 proposes its columns, so purchases enter as money in. "Como vai ser lido" shows this, but an import cannot be deleted until SP-014. A line in the delivery message is enough.

## Checked, no finding

- **Amounts.** Text to integer cents with no floating point. Correct: `-0,45`, `- 1 234,5 €`, `-€3,10`, no-break spaces, `+1.234,00`. Refused rather than guessed: `5,00-`, `(5,00)`, a typographic minus, `1,234`, and `1.500` in a file without commas. In a file written `1,234.56`, every value with decimals is refused and told.
- **Decimal convention.** Decided from every row, also in the preview. Leaving out the rows with moved columns (declared in T-009) is right: such a cell is not an amount.
- **Dates.** Day before month, two and four digits, days that exist. Stored as ISO text and shown as `dd/mm/aaaa` by reordering the text, so no time zone can move a day.
- **Encodings.** The five steps of Behavior 2, in order and strict; no replacement characters.
- **Rows.** Every line below the header is imported, rejected with its reason, or counted as outside the table. Each line is read by itself; two stray quotes in one line reject that line only. Equal rows are kept.
- **Storage.** The file is read outside the unit of work. The import, the transactions and the assignments are in one transaction, and the account is checked again inside it. A failure of the event undoes everything.
- **Receiving.** Size measured while receiving, order of the checks as in Behavior 1, only the two `POST` routes exempt, after the `Host`, `Origin` and token checks.
- **Logs and answers.** Only identifiers, numbers and closed codes; library messages stop at the adapters. Lines outside the table leave the reader as a number only, except as in suggestion 3.
- **Interface, by reading the code and its tests.** A late answer is dropped in both steps; "Importar" works only with the reading of the current choice; the file is copied to memory once, so each step sends the same bytes; the lost session is handled in one module; texts of the file are inside `<bdi>`.
- **Design.** `core` has no HTTP, SQL, CSV or JSON; ports in `core`, adapters in `app`; Importing reaches Categorization only through the event. No rule specific to a person or a bank: header names are data.
- **Tests fail when the code is wrong.** Thirteen faults put in one at a time, each caught: day and month swapped; sign dropped; one decimal read as cents; moved rows deciding the convention; thousands groups of any size; convention from the first ten rows; two-field rows dropped at the end; failure of the event ignored; rejected count; UTF-16 byte order; control characters accepted; file over the limit accepted; unknown account accepted. The unchanged copy passed.
- **Scope.** Every item of the seven tasks is there. What goes beyond the spec is declared in the delivery notes.

## Not verified

- Firefox and WebKit (not installed): "three engines" in T-043 is proved in one. macOS, Windows and a real screen reader.
- The interface was not driven by me: QA was doing it at the same time.
- The real files: I did not open them. Their counts are those in T-010.
- `.develop/board` and the generated and lock files, as instructed. Unstaged changes to records and `.gitleaks.toml` were seen but are not part of the staged work.

## Skipped or deviated

- The full suites and the linter were not run in the repository, as instructed. The Rust tests ran in the temporary copy, for the faults above.

## Only the user can do

- None.

VERDICT: APPROVED
