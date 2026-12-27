# Review — cycle 01

Scope: SP-001, tasks T-001 to T-004. Reviewed: the uncommitted `backend/`, `web/`, `contracts/`, `scripts/`, `.gitignore` and `.gitleaks.toml`. The suites were not run again (`verify.md`: PASSED). Targeted checks were run on a copy of the release executable, with temporary data folders and free ports.

## Blocking

None.

## The token file written before the bind: does not block SP-001

- **Where:** `backend/app/src/platform/startup.rs:31` (the token file is replaced before the bind at line 68) and `startup.rs:63` (it is removed after the failed bind). **Severity:** suggestion here, required in SP-002. **To:** dev-backend.
- **Problem, confirmed:** a second start on the same folder and port exits with code 2 and `port_unavailable`, the token file is gone, and the first process is still alive.
- **Scenario:** the pipeline leaves the product running in the background, where the address is not printed, so `session.token` is the only way to learn the token. The interface's own hint (`web/src/messages/pt-PT.ts:11`) sends the person to `scripts/start`. Running it removes the file, and no new tab can enter until the product is restarted.
- **Why it does not block:** the code does what SP-001 Behavior 3 orders; the foundation holds no data; a restart recovers; and the architect has already written the new order in SP-002 (Behavior 1a) with its own criterion (SP-002/TC-7).
- **Condition:** it must not slip past SP-002. Until then, whoever hands over the running product should give the command the pipeline prints at its end, not `scripts/start`.

## Suggestions

1. **`backend/app/src/platform/startup.rs:77` (dev-backend): an unfinished request blocks the stop.** The graceful stop has no time limit, and a second interrupt is ignored. Confirmed: with one connection holding half a request line, the process was still running after two interrupts (9 s) and `session.token` was still there. Any local program can cause this without the token; the pipeline would then stop with "process did not stop". Silent and idle keep-alive connections do not cause it. Limit the wait, or let a second interrupt end the process. SP-002 changes this code but does not mention this case, so it needs adding there.
2. **`scripts/secret-scan:16` (infra, orchestrator): the pass in `verify.md` did not cover this cycle's code.** The script scans the git index and the history, and no file of `backend/`, `web/`, `contracts/` or `scripts/` is in either yet. I ran the same gitleaks rules over all tracked and untracked, non-ignored files: no leak, and no `.csv`, `.xls` or `.xlsx` by name. The script should at least warn when untracked files exist, and the step should be run again once the files are staged.
3. **`web/eslint.config.js:19` (dev-frontend): the lint rules have gaps.** Confirmed that these pass: `<p>{'Texto fixo'}</p>`, `window.fetch(...)` in a component, and `insertAdjacentHTML(...)`. The last one matters from the first screen that shows statement text (SR-6).
4. **`backend/app/src/platform/startup.rs:63` (dev-backend): a failed removal of the token file is swallowed.** Nothing tells the person that the file stayed behind. Log it with `token_file_unavailable`.
5. **`backend/app/src/platform/protection.rs:62` (dev-backend): every error while reading a body is answered and logged as `body_too_large`.** A client that disconnects halfway gives a false cause in the log. Separate the two before the upload routes of SP-003.
6. **`backend/app/src/platform/http.rs:127` (architect, dev-backend): a panic in a handler closes the connection without an answer or a `request` log line.** The interface would then say that the application stopped and must be restarted, although it is still running. No handler can panic today; decide on a `500` problem before SP-003.
7. **`backend/app/src/platform/settings.rs:105` (architect): `127.0.0.2` is accepted but cannot be used.** The `Host` rule refuses every request to it, and the terminal prints `127.0.0.1`, where nothing listens. Accept only addresses that work. In the same revision, record that the HTTP library's own `400` lacks the Behavior 4 headers, since TC-5 says "any response".
8. **Unused items (dev-backend, dev-frontend):** the axum feature `query` (`backend/app/Cargo.toml:22`) and `@testing-library/user-event` (`web/package.json:30`). Both are approved, but nothing uses them yet.

## Checked, no finding

- Order of the request checks, exact `Host` and `Origin` values, repeated headers, token comparison, body limit, response headers.
- The log takes no free text; the panic hook writes file and line only; utoipa is behind the test-only feature.
- Token handling in the interface, the three states, and the harness guard on the default data folder.
- Dependencies are on the approved list. The `matched-path` feature adds no crate.
- Every criterion from TC-2 to TC-8 and TC-10 has a test that names it. TC-9 was exercised by running the scripts (T-001).
- Nothing specific to one user is hard-coded.

## Not verified

- **TC-1 is not met** (T-004 is blocked): the pipeline has never run from start to end. It waits for the commit on `main` and the `foundation` approval. This is declared, and is not a code finding, but SP-001 cannot be closed without it.
- TC-7 in Firefox and WebKit: not installed here (accepted).
- macOS and Windows.
- The pipeline's publication steps were reviewed by reading only.

## Skipped or deviated

- The full suites and the linter were not run again, as instructed.
- `chrono` was not judged: it is being replaced.

## Only the user can do

- Approve `@types/react` and `@types/react-dom` before SP-002 (T-003), unless the autonomy grant in `state.md` is taken to cover it.

VERDICT: APPROVED
