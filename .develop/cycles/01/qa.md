# QA — cycle 01

## Scope

SP-001, tasks T-001 to T-004. The product was run with `sh scripts/start` in a pseudo-terminal (release executable of 01:03, newer than every production source file), on temporary data folders and free ports, and opened in Chromium. `scripts/pipeline` was not run.

**Scope check.** Every item of Behavior 1 to 11 is present, except the publication itself (TC-1, below). Behavior 12: times are in T-002; the token cost is declared there as not measurable by the agent.

## Test runs

The full suites are in `verify.md` and were not repeated, except those affected by the tests added here.

| Suite | Command | Result |
|---|---|---|
| unit and business, Rust | `cargo test --manifest-path backend/Cargo.toml --workspace` | 29 and 20 passed, 1 ignored on purpose (it rewrites the contract file) |
| UI | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 7 passed, Chromium only |
| accessibility | `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e:a11y` | 4 passed, Chromium only |
| format, clippy, eslint, typecheck | as in `config.yml` | clean |

**Tests added or changed**
- `web/e2e/start.spec.ts`: a wrong or old token shows only the "open from the start-up address" screen; the three screens fit 320 px.
- `backend/app/tests/business/sp001_startup.rs`: a start that should be refused and is not now fails after 20 s. Before, with the loopback check broken, the TC-2 test did not end (ended by hand after 10 minutes).

## Acceptance criteria

"Broken on purpose" means: the rule was removed in a throwaway copy and the test named failed.

| Criterion | Status | Evidence |
|---|---|---|
| SP-001/TC-1 | pending publication | Provable only after the commit, by the orchestrator |
| SP-001/TC-2 | met | `sp001_tc2_*`, broken on purpose; by hand `0.0.0.0`, `::`, `localhost`: exit 2, `listen_address_not_loopback`, no folder created |
| SP-001/TC-3 | met | `sp001_tc3_*` (3 tests), `Host` and `Origin` checks each broken on purpose |
| SP-001/TC-4 | met | `sp001_tc4_*` (3 tests), broken on purpose; by hand: no token, wrong token, token in the query 401; right token 204; health 200 |
| SP-001/TC-5 | met, except finding 3 | `sp001_tc5_*`, `no-store` and `X-Frame-Options` broken on purpose |
| SP-001/TC-6 | met | `sp001_tc6_*` (2 tests), panic hook and route label broken on purpose; the output of the whole walk holds no token in a log line and no raw path |
| SP-001/TC-7 | met in Chromium; **Firefox and WebKit not verified** | `e2e/start.spec.ts`, `App.test.tsx`, broken on purpose (fragment kept, token not sent); walk below; no request left the loopback address |
| SP-001/TC-8 | met | `harness.test.ts`, broken on purpose; the real Playwright run pointed at a default folder (under a temporary home) stopped in the set-up and created nothing |
| SP-001/TC-9 | met, by running the scripts; no automated test | IBAN in a tracked file, `.csv` and `.XLSX` outside the fixtures: exit 1; clean index: exit 0. Audit with the clock 8 days ahead, and with no database and no network: exit 2 |
| SP-001/TC-10 | met | `sp001_tc10_*` (3 tests), contract broken on purpose |

## The product, used as a person would

| Step | Result |
|---|---|
| Open with the link | Home screen, token gone from the address; only the token in session storage, nothing in local storage or cookies (`evidence/qa-01-home.png`) |
| Reload; open a deep address | Still the home screen |
| No token, second tab with the bare address | "Abra a aplicação…" (`qa-03-no-token.png`); the link opened in that tab continues to the home screen |
| Wrong token, malformed token, link of an earlier start | Same screen (`qa-05-wrong-token.png`); the token leaves the address |
| Ctrl-C with tabs open | Stops at once, exit 0, token file removed |
| Page left open after the stop | "A aplicação deixou de responder…" (`qa-06-not-responding.png`) once it checks the session again; nothing makes it check by itself |
| Start again | New token; the old tab asks for the new address and accepts it |
| Port taken by another program | Exit 2, `port_unavailable`, no token file left |
| Started twice, same folder and port | Exit 2; the first keeps working, but its token file is gone: finding 2 |
| Started twice, same folder, other port | Both run; the second replaces the token file and removes it when it stops: finding 2 |
| Keyboard only | No interactive control exists yet; Tab traps nothing |
| 320 px | No sideways scroll on the three screens (`qa-02`, `qa-04`, `qa-07`) |
| Dark mode | Not promised in SP-001; the page stays light and readable |
| Logs | JSON lines with fixed names, codes and numbers; the browser console shows only the expected 401 and refused connection |

## Findings

| # | Type | Severity | Destination | Description | How to reproduce |
|---|---|---|---|---|---|
| 1 | defect | medium | dev-backend; architect to add it to SP-002 | An unfinished request blocks the stop. Expected: Ctrl-C stops the process and removes `session.token`. Actual: it was still running 12 s after two SIGINT and one SIGTERM, with the token file in place, and stopped only when the client closed. Same with a body announced and never sent. Idle connections and open Chromium tabs do not cause it. Also in `review.md`; SP-002 does not cover it. | Start; connect and send `GET / HTTP/1.1` + `Host: ` without ending the line; press Ctrl-C |
| 2 | design | medium | dev-backend, in SP-002 | A second start on the same folder removes the token file of the running instance, so its address can no longer be read. The code does what SP-001 orders; SP-002 Behavior 1a and its TC-7 already correct it. | `sh scripts/start` twice with the same settings |
| 3 | requirement | low | architect | TC-5 says "any response", but the HTTP library's own answers to a request it cannot parse lack the headers (declared in T-002; `security.md` accepts it). Record the exception in the spec. Read in those records, not repeated here. | Send a line that is not HTTP |
| 4 | usability | low | architect or po | When the start is refused, the person in the terminal sees only `{"cause":"port_unavailable","event":"start_refused"}`; nothing in Portuguese says what to do. SP-001 asks only for the code. | Start with the port taken |

None blocks the foundation: it holds no data, 1 and 2 have a way out (end the process, start again), and 3 and 4 are not departures from what the spec asks of the product's own responses and start.

## Not verified

- TC-1: pending publication, by the orchestrator after the commit.
- TC-7 in Firefox and WebKit: not installed here.
- macOS and Windows.
- A screen reader: only the automated axe scan was run.

## Skipped or deviated

- The full suites were not repeated, as instructed; `vitest` was run only in the throwaway copy.
- TC-9 has no automated test; it depends on running the scripts by hand.

## Only the user can do

- Install Firefox and WebKit (`pnpm --dir web exec playwright install`) where TC-7 is to be verified in full.

## Verdict

VERDICT: APPROVED
