# Security — cycle 01

Date: 2026-12-27. Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]. Pipeline, dependencies and personal data are in `security/foundation.md` (F1–F3).

## Scope

Cycle: uncommitted `backend/`, `web/` (without `node_modules`, `dist`), `contracts/`. The release executable of 01:03 was run (no source file was newer) with a temporary data folder and a free port.

## Audit engine

`security-review` was invoked; its diff was empty (untracked code) and it gave no findings. Manual checklist and tests on the running product instead.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets | `sh scripts/secret-scan`, and gitleaks on all 257 files that would be committed | exit 0; no leaks |
| dependencies | `sh scripts/dependency-audit` | exit 0; 1 warning, `chrono` unmaintained (C4) |

## What was exercised

| Test | Result |
|---|---|
| `/api/session`: no token, wrong token, token in the query, in a cookie, two `Authorization` headers | 401 each; right token 204 |
| `Host`: foreign (also with the right token), without port, missing, repeated | 403 each |
| Changing request: `Origin` missing, foreign, `null`; preflight from a foreign origin | 403 each; no cross-origin header in the responses inspected |
| Path traversal: plain, encoded, backslash, double slash, NUL; `/session.token`, `/.env` | always the interface's page; files come from inside the executable |
| Ways around the `/api` prefix: `/API/`, `/%61pi/`, `//api/`, `/api//session`, `/api/../api/session` | page without data, or 401 |
| Documentation pages | none; under `/api` 401 |
| Body of 20 kB, declared and chunked; body that is not JSON | 413, 413, 415 |
| `Content-Length` with `Transfer-Encoding`; `CONNECT`, `TRACE`, `OPTIONS *`; 2 MB request line; garbage | one answer (404); 403 each; 431; 400 |
| Files, started with `umask 000` | folder 700, `session.token` 600, removed on a clean stop |
| Addresses `0.0.0.0`, `::`, `localhost` | refused, exit 2; the socket listens on 127.0.0.1 only |
| Log of the session (standard output and error) | token 0 times; paths, hosts and garbage sent 0 times; standard error empty |

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| C1 | medium | `backend/app/src/platform/settings.rs:12` (fixed port), `web/src/api/client.ts:12-17`, ADR 0010 | The origin `http://127.0.0.1:8765` belongs to whoever listens on the port. While the product is stopped, another account can listen there and leave a service worker in the person's browser. It stays after the real product starts and sees every API request, token included. **Reproduced in Chromium**: worker planted by a stand-in server, product started on the same port, start-up address opened; the home screen looked normal and the worker held the live token. | Another account on a shared computer listens on 8765. Marta opens a bookmark or an old tab while the product is stopped. The next time she uses it, the worker captures the token or the responses; from SP-002 on, that is her bank data. This is the person ADR 0010 was meant to stop. | Decide in ADR 0010. Suggested: a random free port at each start (the full address is already printed each time), so that a planted worker does not match the origin. Answering worker-script requests with a script that unregisters itself helps only after the first load. Add the scenario as an end-to-end test. | architect, then dev-backend and dev-frontend |
| C2 | low | `backend/app/src/platform/startup.rs:27-38, 63` | The token file is written before the port is bound. Reproduced: a second start on the same folder fails with `port_unavailable` and removes the token file of the running instance, which keeps answering. | No disclosure; the person can no longer read the address and has to restart. | Already specified in the ADR 0010 amendment and T-005 (bind first, remove only its own token). Verify there. | dev-backend (SP-002) |
| C3 | low | `backend/app/src/platform/startup.rs:122-125` | An existing data folder open to others is accepted in silence. Reproduced with mode 777; the token file itself is still 600. | Another account can delete or replace files in the folder, later the store too. | Already in T-005 (`data_folder_readable_by_others`); report **writable** by others as well. | dev-backend (SP-002) |
| C4 | low | `backend/core/Cargo.toml` (`chrono`) | Unmaintained since RUSTSEC-2026-0543, no fixed version. No known vulnerability; no product code uses it yet. | A future flaw would have no fix. | Choose the replacement (`jiff` or `time`) before SP-002 uses it; a new dependency needs the user's yes. | architect |

Read and in order: token of 244 random bits, compared without early exit, hidden from debug output; log function without a free-text parameter; interface renders text only, lint forbids raw HTML; the token leaves the address on load and is the only thing stored in the browser.

## Not verified

- C1 in Firefox and WebKit (not installed), and with a second operating-system account: the stand-in server ran under the same account.
- The panic log line in the release executable: there is no route that panics. Covered by a business test, which was read and not re-run.
- macOS and Windows.
- A connection that sends its body slowly is held with no time limit seen in the code; only a stall of 4 seconds was tried. Local denial of service, not counted as a finding.

## Skipped or deviated

- Responses the HTTP library gives by itself (400, 431) lack the protection headers. They have no body of the product; recorded by the developer, accepted.
- The test suites were not run again; `verify.md` was taken as the record.

## Only the user can do

- None for this cycle (see `security/foundation.md`).

## Verdict

4 findings: 0 critical, 0 high, 1 medium, 3 low. Nothing reaches `security.block_on: high`. C1 needs a decision before real transactions are served (SP-002 and SP-003).

VERDICT: APPROVED
