# Infrastructure

One environment, `local`: this computer, loopback only ([[0009-local-delivery-pipeline-as-a-local-script]]). No hosting, no account, no secret to configure.

| | |
|---|---|
| Address | `http://127.0.0.1:<port>`: a free port chosen at random at each start ([[0015-free-port-at-each-start-and-one-instance-per-data-folder]]), opened with the start-up token in the fragment ([[0010-start-up-token-on-the-loopback-api]]) |
| Data folder | Linux `$XDG_DATA_HOME/bank-classifier` or `~/.local/share/bank-classifier`; macOS `~/Library/Application Support/bank-classifier`; Windows `%LOCALAPPDATA%\bank-classifier` |
| Files in it, owner-only | `bank-classifier.sqlite` (the data) and `bank-classifier.sqlite.before-migration` (copy made before a migration); `session.address` and `session.token` (while running); `instance.lock` (always empty; never delete it); `pipeline.pid` and `pipeline.log` (instance started by the pipeline). Also while running: `session.html`, the page that opens in the browser, with the token, and `session.version`. Only when opened in a window: `bank-classifier.log` and `bank-classifier.earlier.log`, up to 5 MB each. On Windows the program sets no permission: the folder has those of `%LOCALAPPDATA%` |

## Settings (environment variables, all optional)

- `BANK_CLASSIFIER_DATA_DIR` — another data folder.
- `BANK_CLASSIFIER_PORT` — a fixed port, 1 to 65535. Leave it unset. **Risk:** with a fixed port, another account on this computer can listen on it while the product is stopped and plant a script in the browser that later sees the requests of the real product, the token included (finding C1).
- `BANK_CLASSIFIER_ADDRESS` — only `127.0.0.1`, the default, is accepted.
- Build only: `BANK_CLASSIFIER_BUILD` — the version compiled in; without it, `desenvolvimento`.
- Tests only: `BANK_CLASSIFIER_E2E_PROGRAM` — the file the end-to-end tests run, for example the delivered one. `BANK_CLASSIFIER_E2E_ENGINES`, for example `chromium` — runs the end-to-end tests in the engines named, on a computer that cannot have all three. Without it a missing browser fails the run. The run and `deploy.md` say what was left out.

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

## The program for Windows and Mac

`.github/workflows/program.yml` ([[0018-one-file-per-system-built-by-github-actions]]) runs on a push to `main` that touches the product, its tests' script or the workflow, and by hand. Records alone start nothing. It has no secret, can only read the repository and publishes nowhere.

1. **Build**, on `windows-2025` and `macos-15`: `por-testar-windows` and `por-testar-mac`, kept 1 day.
2. **Test**, on `windows-2025`, `macos-15` and `macos-15-intel`: the Rust and interface suites, the end-to-end suite on that file, and the measured suite, and `scripts/check-program.mjs`, which opens it as a person does. The program of `por-testar` is compared with the build first. **Browser engines:** Chromium and Firefox on the three machines, WebKit on the two Macs only. WebKit is there for Safari, which nobody has on Windows; its test build for Windows leaves the links out of the keyboard, so what failed there was about no browser a person uses. Safari is therefore not verified on Windows, and does not have to be.
3. **Offer**, only on `main` and only when all of the above passed: compares the SHA-256 again and gives the two files their names, `Classificador-Bancario.exe` and `Classificador-Bancario-Mac.zip`, kept 90 days. The summary has the version and the SHA-256.

To give a program to the owner: the newest run of [the list the guide links to](https://github.com/cacaxiq/bank-classifier/actions/workflows/program.yml?query=event%3Apush+branch%3Amain+is%3Asuccess), and read "NOT VERIFIED" in its summary first. To go back, an earlier run of that list; "Rolling back", below, says what happens to the data.

`scripts/workflow-test.mjs`, in `verify`, says what may be in the workflow: change it together with the workflow, with a security look. It holds a fingerprint of every step: after a change that was read, it prints the new one to write there. To update an action, take the commit from `git ls-remote --tags https://github.com/actions/<name>`. `check-program.mjs` uses the default data folder, so it runs only in GitHub Actions, and refuses when that folder exists or a `BANK_CLASSIFIER_*` setting is set. Runs and their logs are public: no real file and no token may ever be in them.

**The measured suite** (`pnpm --dir web measured`, SP-022) goes through the journeys and the limits on the delivered file, one test at a time, in Chromium only. The summary of the run has one table for each machine, "Measured on …": measure, value, target, "met" or "not met". One target not met, a measure that cannot be read, or none at all fails the machine, and no file is offered. Compare a figure with the same machine of an earlier run: the Intel Mac is the slowest. A target is not raised to pass. The job of a machine ends at 54 minutes, so that a run stays under an hour.

**When a run hangs.** GitHub keeps the log of a step that ended and none of one that never did. So each suite has a time limit of its own, the end-to-end suite is one step for each engine, and lines are passed on at once. The last step, "What passed on this machine", runs also after a run that was cancelled or took too long, and lists the end-to-end tests that finished; numbers are given at the start of a test, so one that misses did not finish. If the whole machine stops answering, only the logs of the steps that had ended are left: they say in which engine it was.

**`node scripts/criteria-check.mjs`**, in `verify`, lists the 86 criteria of the stories, each with the files whose tests name it, and fails when one has none or when a file names one that does not exist. A test names a criterion at the start of its title or of the comment right above it, or in the name of its function. That the test proves it is for QA to read.

**Settings on GitHub that only the owner can change, needed before the first push of the workflow:** Settings → Actions → General: approval for **all external contributors**, and read-only workflow permissions. The owner says that both are saved (2026-12-27); the team cannot read them.

**A run of a stranger's pull request.** GitHub asks for approval before it starts. Nobody approves it before the team has read all its changes, `.github/` first: it can bring its own workflow.

## Before every commit and every push

The GitHub remote is public. After staging, and again before a push:

```sh
sh scripts/secret-scan
```

It looks at staged content, changed tracked files, untracked files that are not ignored, and the history, with UTF-16 decoded. It refuses secrets, IBANs, card, tax and phone numbers, and statement files (`.csv`, `.xls`, `.xlsx`) or `.env` files outside `backend/app/tests/fixtures` and `web/e2e/fixtures`. It also refuses, whatever the name, a file outside those folders with the shape of a statement: five or more rows that start with two dates, or a line that starts with a title such as "EXTRATO DA CONTA". A test that needs an invented sample keeps it under five rows with the title inside an indented string, or puts it in a fixture folder. Exit code 1: something was found; 2: the scan could not be done, which is not a pass. The text inside `.xlsx` files of the fixture folders is compressed and is **not** searched: build them from invented values. `sh scripts/secret-scan-test` proves the scan.

## Rolling back

`sh scripts/pipeline <earlier commit>` — the same checks, then the earlier version runs. Not for versions before SP-002: they do not write `session.address`, so the smoke check fails.

An earlier version refuses a store that a later one has updated (`store_newer_than_program`) and does not touch it. To go back: stop the product, then put `bank-classifier.sqlite.before-migration` in the place of `bank-classifier.sqlite`, both in the data folder. Everything entered since the update is lost, so keep a copy of the newer file first.

**The one time an earlier version is opened on purpose:** `journal_uncertain` right after an update. A version up to 2026-12-27-120b005 that was killed in the middle of a write leaves a journal that a later one cannot tell to be of this store; it refuses and changes nothing. Open the earlier version once, close it, and go on with the new one. So whoever updates keeps the old program until the new one has opened once (guide, section 6). Otherwise, or with `store_damaged`, put back a copy of the **whole** data folder, never one file.

## Logs and health

JSON lines: on standard output when it is captured (`pipeline.log` of the data folder, replaced at each start); in `bank-classifier.log` of the data folder when the program runs in a window. `GET /api/health` answers `{"status":"ok"}`. No metrics: nothing would read them.
