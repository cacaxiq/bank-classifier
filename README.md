# Bank Classifier

See where your money goes. Load the statement you export from your bank; the application sorts the transactions into categories, groups the ones that belong together and shows the month and how it evolves.

It runs on your own computer. There is no account to create, and your data does not leave the machine.

> **Status: the planned first version is built.** The way it was planned and checked is in [`.develop/specs/plan.md`](.develop/specs/plan.md); what was never tried is [below](#not-proven).

**To use it on Windows or on a Mac, follow the [guide in Portuguese](docs/guia-de-utilizacao.md).** It says where to download the program, how to open it the first time and how to copy your data. It needs a GitHub account.

## What it does

- Import statements in CSV and Excel (`.xlsx` and `.xls`), with one amount column or separate debit and credit, recognizing the columns and remembering them for each account.
- Skip transactions that were already imported when two exports overlap.
- Categorize with rules that learn from your corrections. No AI, and every rule is visible and editable.
- Handle a checking account and a credit card without counting the card bill twice.
- Group payments by merchant, and show the month and its evolution, saying which months may be incomplete.
- Delete an import, an account or everything.

The interface is in Portuguese (Portugal) and amounts are in euro.

## Supported statements

The import is designed around real CSV exports from **Millennium bcp** (checking account and credit card, "Saldos e movimentos"). Their structure is described in [bank-export-formats.md](.develop/research/bank-export-formats.md): encoding, header position, columns, date and number formats.

For other banks you tell the application which line has the column names and which column is which. Bank Classifier is not affiliated with or endorsed by Millennium bcp or any other bank.

### Not proven

- **No spreadsheet of a real bank was tried**, nor a file of any other bank, nor a real one with separate debit and credit columns: only invented ones. Prefer CSV when your bank offers it, and look at "Como vai ser lido" before importing.
- No screen reader was used by a person; keyboard and automatic accessibility checks were.
- The program has no paid certificate: Windows and macOS warn before the first opening, and Windows with Smart App Control on blocks it.

## Your data

- **Nothing real is in this repository.** The exports used to learn the format stay outside it. No account number, name, amount or balance from them was copied here, nor anything that says who, where or how much; the only texts in common are the bank's own wording. Every test file is synthetic.
- Never attach a real statement to an issue or a pull request. Describe the format instead, or change every name and value first.
- Statement files and samples are kept out by `.gitignore` and by the secret scan that runs before each delivery.

## How it is built

A Rust program that serves a React interface on your own computer and keeps the data in a local SQLite file. The design and the reasons behind it are in [architecture.md](.develop/architecture.md) and the [decision records](.develop/adr/).

It is being built by [Develop Agent](https://github.com/cacaxiq/develop-agent), a team of AI agents. Requirements, decisions, specifications and the evidence of each check are kept in [`.develop/`](.develop/).

## License

[MIT](LICENSE)
