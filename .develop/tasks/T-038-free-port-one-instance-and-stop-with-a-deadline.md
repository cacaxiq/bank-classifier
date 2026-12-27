---
id: T-038
title: Free port, one instance and stop with a deadline
spec: SP-002
story: 
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
