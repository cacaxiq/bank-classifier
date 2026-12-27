# Infrastructure

One environment, `local`: this computer, loopback only ([[0009-local-delivery-pipeline-as-a-local-script]]). No hosting, no account, no secret to configure.

| | |
|---|---|
| Address | `http://127.0.0.1:8765`, opened with the start-up token in the fragment ([[0010-start-up-token-on-the-loopback-api]]) |
| Data folder | Linux `$XDG_DATA_HOME/bank-classifier` or `~/.local/share/bank-classifier`; macOS `~/Library/Application Support/bank-classifier`; Windows `%LOCALAPPDATA%\bank-classifier` |
| Files in it | `session.token` (while running), `pipeline.pid` and `pipeline.log` (instance started by the pipeline) — owner-only |

## Settings (environment variables, all optional)

- `BANK_CLASSIFIER_ADDRESS` (default `127.0.0.1`), `BANK_CLASSIFIER_PORT` (default `8765`), `BANK_CLASSIFIER_DATA_DIR`.
- Tests only: `BANK_CLASSIFIER_E2E_ENGINES`, for example `chromium` — runs the end-to-end tests in the engines named, on a computer that cannot have all three. Without it a missing browser fails the run. The run and `deploy.md` say what was left out.

## Tools

cargo/rustc with clippy, rustfmt and `llvm-tools`; a C compiler; cargo-llvm-cov; cargo-deny; gitleaks; Node.js 22.22.2 or later with pnpm; the Playwright browsers; git.

## Build and start by hand

```sh
pnpm --dir web install --frozen-lockfile && pnpm --dir web build && cargo build --manifest-path backend/Cargo.toml --release
sh scripts/start
```

The interface is embedded in the executable, so `web/dist` must exist before any cargo command. The terminal shows the address to open. Do not run `scripts/start` while the instance of the pipeline is up: the port is taken.

## How a commit is published

`sh scripts/pipeline` publishes the tip of `main`: clean checkout, every `verify` command of `config.yml`, `ledger.sh verify`, `audit.sh`, then replaces the instance an earlier run started, runs the smoke check and writes `deploy.md` in the latest cycle. It stops at the first failure, before touching what is running. The instance it starts does not print its address; to see it:

```sh
echo "http://127.0.0.1:8765/#token=$(cat ~/.local/share/bank-classifier/session.token)"
```

## Rolling back

`sh scripts/pipeline <earlier commit>` — the same checks, then the earlier version runs.

## Logs and health

JSON lines on standard output — in the terminal, or in `pipeline.log` of the data folder (replaced at each start). `GET /api/health` answers `{"status":"ok"}`. No metrics: nothing would read them.
