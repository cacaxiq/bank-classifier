# Bank Classifier

See where your money goes. Load the statement you export from your bank; the application sorts the transactions into categories, groups the ones that belong together and shows the month and how it evolves.

It runs on your own computer. There is no account to create, and your data does not leave the machine.

> **Status: usable, and still growing.** Works today: CSV statements of a checking account and of a credit card, categories with rules that learn from your corrections, your own categories, the monthly report and its evolution, undoing a rule or an import, and deleting an account or everything. Still to come: groups by merchant and Excel files. Progress is in [`.develop/specs/plan.md`](.develop/specs/plan.md).

**To use it on Windows or on a Mac, follow the [guide in Portuguese](docs/guia-de-utilizacao.md).** It says where to download the program, how to open it the first time and how to copy your data. It needs a GitHub account.

## What the first version will do

- Import statements in CSV and Excel, recognizing the columns and remembering them for each bank.
- Skip transactions that were already imported when two exports overlap.
- Categorize with rules that learn from your corrections. No AI, and every rule is visible and editable.
- Handle a checking account and a credit card without counting the card bill twice.
- Group payments by merchant, and show the month and its evolution.
- Delete an import, an account or everything.

The interface is in Portuguese (Portugal) and amounts are in euro.

## Supported statements

The import is designed around real CSV exports from **Millennium bcp** (checking account and credit card, "Saldos e movimentos"). Their structure is described in [bank-export-formats.md](.develop/research/bank-export-formats.md): encoding, header position, columns, date and number formats.

Other banks will work by telling the application which column is which. Bank Classifier is not affiliated with or endorsed by Millennium bcp or any other bank.

## Your data

- **Nothing real is in this repository.** The exports used to learn the format stay outside it. No account number, name, description, amount or balance from them was copied here; every test file is synthetic.
- Never attach a real statement to an issue or a pull request. Describe the format instead, or change every name and value first.
- Statement files and samples are kept out by `.gitignore` and by the secret scan that runs before each delivery.

## How it is built

A Rust program that serves a React interface on your own computer and keeps the data in a local SQLite file. The design and the reasons behind it are in [architecture.md](.develop/architecture.md) and the [decision records](.develop/adr/).

It is being built by [Develop Agent](https://github.com/cacaxiq/develop-agent), a team of AI agents. Requirements, decisions, specifications and the evidence of each check are kept in [`.develop/`](.develop/).

## License

[MIT](LICENSE)
