# Infrastructure

One environment, `local`: this computer, loopback only ([[0009-local-delivery-pipeline-as-a-local-script]]). No hosting, no account, no secret to configure.

| | |
|---|---|
| Address | `http://127.0.0.1:<port>`: a free port chosen by the system at each start ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]]), opened with the start-up token in the fragment ([[0010-start-up-token-on-the-loopback-api]]) |
| Data folder | Linux `$XDG_DATA_HOME/bank-classifier` or `~/.local/share/bank-classifier`; macOS `~/Library/Application Support/bank-classifier`; Windows `%LOCALAPPDATA%\bank-classifier` |
| Files in it, owner-only | `bank-classifier.sqlite` (the data) and `bank-classifier.sqlite.before-migration` (copy made before a migration); `session.address` and `session.token` (while running); `instance.lock` (always empty; never delete it); `pipeline.pid` and `pipeline.log` (instance started by the pipeline) |

## Settings (environment variables, all optional)

- `BANK_CLASSIFIER_DATA_DIR` — another data folder.
- `BANK_CLASSIFIER_PORT` — a fixed port, 1 to 65535. Leave it unset. **Risk:** with a fixed port, another account on this computer can listen on it while the product is stopped and plant a script in the browser that later sees the requests of the real product, the token included (finding C1).
- `BANK_CLASSIFIER_ADDRESS` — only `127.0.0.1`, the default, is accepted.
- Tests only: `BANK_CLASSIFIER_E2E_ENGINES`, for example `chromium` — runs the end-to-end tests in the engines named, on a computer that cannot have all three. Without it a missing browser fails the run. The run and `deploy.md` say what was left out.

## Tools

cargo/rustc with clippy, rustfmt and `llvm-tools`; a C compiler; cargo-llvm-cov; cargo-deny; gitleaks; Node.js 22.22.2 or later with pnpm; the Playwright browsers; git.

## Build and start by hand

```sh
pnpm --dir web install --frozen-lockfile && pnpm --dir web build && cargo build --manifest-path backend/Cargo.toml --release
sh scripts/start
```

The interface is embedded in the executable, so `web/dist` must exist before any cargo command. The terminal shows the address to open. One instance runs per data folder: a second start, also while the instance of the pipeline is up, shows the address of the one running, changes nothing and ends with exit code 2.

## How a commit is published

`sh scripts/pipeline` publishes the tip of `main`: clean checkout, every `verify` command of `config.yml`, `ledger.sh verify`, `audit.sh`, then replaces the instance an earlier run started, runs the smoke check and writes `deploy.md` in the latest cycle. A failed check stops it before it touches what is running. It never stops an instance started by hand: it fails, with nothing replaced, and asks to stop that one first. The instance it starts does not print its address; to see it:

```sh
cd ~/.local/share/bank-classifier && echo "$(cat session.address)/#token=$(cat session.token)"
```

## Before every commit and every push

The GitHub remote is public. After staging, and again before a push:

```sh
sh scripts/secret-scan
```

It looks at staged content, changed tracked files, untracked files that are not ignored, and the history, with UTF-16 decoded. It refuses secrets, IBANs, card, tax and phone numbers, and statement files (`.csv`, `.xls`, `.xlsx`) or `.env` files outside `backend/app/tests/fixtures` and `web/e2e/fixtures`. It also refuses, whatever the name, a file outside those folders with the shape of a statement: five or more rows that start with two dates, or a line that starts with a title such as "EXTRATO DA CONTA". A test that needs an invented sample keeps it under five rows with the title inside an indented string, or puts it in a fixture folder. Exit code 1: something was found; 2: the scan could not be done, which is not a pass. The text inside `.xlsx` files of the fixture folders is compressed and is **not** searched: build them from invented values. `sh scripts/secret-scan-test` proves the scan.

## Rolling back

`sh scripts/pipeline <earlier commit>` — the same checks, then the earlier version runs. Not for versions before SP-002: they do not write `session.address`, so the smoke check fails.

An earlier version refuses a store that a later one has updated (`store_newer_than_program`) and does not touch it. To go back: stop the product, then put `bank-classifier.sqlite.before-migration` in the place of `bank-classifier.sqlite`, both in the data folder. Everything entered since the update is lost, so keep a copy of the newer file first.

## Logs and health

JSON lines on standard output — in the terminal, or in `pipeline.log` of the data folder (replaced at each start). `GET /api/health` answers `{"status":"ok"}`. No metrics: nothing would read them.
