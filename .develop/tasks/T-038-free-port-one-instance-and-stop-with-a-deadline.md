---
id: T-038
title: Free port, one instance and stop with a deadline
spec: SP-002
story: 
owner: dev-backend
status: done
depends_on: []
date: 2026-12-27
---

# T-038 Free port, one instance and stop with a deadline

Spec: [[SP-002-store-starting-data-shell-and-first-account]]

## What to do

- `platform/settings.rs`: the port is optional and has no default; only `127.0.0.1` is accepted.
- `platform/startup.rs`: the steps of SP-002 Behavior 1a in that order, leaving a clear place for step 6 (store and migrations, T-005); `instance.lock`; `session.address`; the message for a second start; no session file left after a failure.
- The request protection is built with the port read back from the listener.
- The stop of Behavior 1b: 5 seconds, second signal, session files removed on every path, removal failures logged. Mind the runtime: dropping it waits for blocking threads.
- The data-folder check of Behavior 1, for read **and** write access of others, on systems that have such permissions.
- Behavior 1e: the answer to a panic and the separate cause for an unreadable body. Write the panic guard with what is approved (a `tower` layer from a new crate is not).
- The new causes in the closed set of `platform/logging.rs`; `unexpected_error` in `contracts/openapi.yaml`, with the generated types.
- Update the SP-001 tests that name the default port, accept `::1` or expect the old order. Say in the notes which changed and why.

## Contracts and boundaries

- Creates: files `instance.lock`, `session.address`; problem code `unexpected_error`.
- Provides to T-005 the place where the store is opened; to T-039 and T-040 the file `session.address`.
- No new dependency: `std::fs::File::try_lock` (Rust 1.89 or later); features of tokio already approved may be turned on.

## Acceptance criteria covered

SP-002/TC-7 (the store part is completed by T-005), TC-9 (address, `Host` and `Origin`), TC-10, TC-11, TC-13.

## Required tests

- Unit: settings (no port, valid, `0`, too high; the refused addresses); text of the terminal lines, second start included.
- Business, with real processes: TC-7; two instances on two folders get two ports; session files left by a killed process are replaced; TC-10; TC-11 with folder modes readable only and writable only; TC-13. No token on standard output when it is captured, in the second start either.

## Delivery notes

### For T-039 (scripts) and T-040 (harness): how to find the address

- After a start, the data folder of the process (`BANK_CLASSIFIER_DATA_DIR`, or the default per-user folder) holds two owner-only files, neither with a line break at the end:
  - `session.address` — exactly `http://127.0.0.1:<port>`: no `/` at the end, no token. Use it as the base of every request and as the value of `Origin`.
  - `session.token` — 64 lower-case hex characters. Send it as `Authorization: Bearer <token>`.
- Address for a browser: content of `session.address` + `/#token=` + content of `session.token`.
- They are written in that order (address, then token) after the port is bound and before the first answer. Files left by a crash are removed first, but in the first moments of a start the old ones may still be there, and a file may be seen just created and still empty. So: **read both files again at every attempt and accept the start only when `GET <address>/api/session` with the token answers `204`**; stop trying when the process has ended.
- Do not set `BANK_CLASSIFIER_PORT`, and remove it from the environment passed on: without it the system chooses a free port. There is no default number any more. `0` is `setting_invalid`; a fixed port that is taken is `port_unavailable`.
- Do not set `BANK_CLASSIFIER_ADDRESS` either; anything but `127.0.0.1` stops the start.
- Exit codes: `0` after any stop by signal; `2` for every refused start, with one line `{"cause":"…","event":"start_refused"}` on standard output (`already_running` when the folder is in use). The order of the keys is not a promise: read the line as JSON.
- Stop with `SIGTERM` or `SIGINT`: normally immediate, at most 5 seconds more when a connection is busy, at once on a second signal. Both session files are gone after it; `instance.lock` stays, always empty, and must never be deleted.
- A folder that others can read or write gives an extra line `{"cause":"data_folder_readable_by_others","event":"warning"}` before `app_started`. Create a test folder with mode `0700` (`mkdtemp` does; `mkdir` does not).
- `contracts/openapi.yaml` gained `unexpected_error`: `web/src/api/schema.gen.ts` must be regenerated (`pnpm --dir web api:types`), or `pnpm --dir web typecheck` fails. Not done here: `web/` is being changed by another task.

### Done

- `platform/settings.rs` (optional port, one address), `platform/startup.rs` (order of Behavior 1a, stop of 1b), new `platform/session.rs` (lock, session files) and `platform/files.rs` (owner-only files, folder check), `platform/protection.rs` (`body_unreadable`), `platform/http.rs` (panic guard, `unexpected_error`), `platform/logging.rs` (new causes), `testing.rs`.
- Features `sync` and `time` of tokio turned on; `rust-version = "1.89"` stated because of `File::try_lock`. No new crate.
- The session files belong to one value that removes them when it is dropped, so no way out of the process skips the removal.
- Step 6 (store) has its place marked in `startup::prepare`, between the bind and the token.

### Tests

`cargo test --manifest-path backend/Cargo.toml --workspace`: 33 unit and 34 business tests pass, 1 ignored on purpose (it rewrites the contract file); run three times in a row. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean. Run by hand in a pseudo-terminal on a temporary folder: address shown, second start shows the address of the first, interrupt ends with 0 and no session file.

New: `tests/business/sp002_startup.rs`. Changed tests of SP-001, and why:
- `settings.rs`: no default port, `::1` and `127.0.0.2` now refused (Behavior 1a);
- `startup.rs`: the test that showed `localhost` for `::1` is gone with that address;
- `sp001_startup.rs`: `::1`, `127.0.0.2` and port `0` added to what is refused; no test fixes a port unless it is about the setting;
- `sp001_logging.rs`: the provoked panic used to cut the connection without an answer; it now expects `500` and the request line, from the real process instead of a server built by the test;
- `process.rs`: finds the address in the session files; test folders are created with mode `0700`.

### Not verified
- Windows and macOS (the Windows signal code was not even compiled).

### Skipped or deviated
- A log event `warning` was added: the spec gives the causes `data_folder_readable_by_others` and `token_file_unavailable` (at the stop) but no event to carry them.
- "Other accounts" is judged by the permission bits of group and others; access-control lists are not read.
- The generated types in `web/` were not regenerated (see above).

### Only the user can do
- None.
