---
id: T-065
title: Opened by double click
spec: SP-017
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-065 Opened by double click

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

SP-017 Behavior 1 to 5: the version compiled in; `session.html` and `session.version`; opening the page with the command of the system; the texts of the window; a second opening, also of another version; the code in a refusal and the wait for Enter on Windows.

## Contracts and boundaries

- Works in `platform/startup.rs`, `session.rs`, `refusal_text.rs`. No dependency, no `unsafe`. The command to run is built by a pure function and run through a parameter, so that no test opens a browser.
- `session.html` is escaped, has no script and is written, removed and cleaned after a crash with the other session files. It is written before anything opens it.
- T-055 also adds a `Cause`: whoever writes `logging.rs` and `refusal_text.rs` changes only its own lines.

## Acceptance criteria covered

SP-017/TC-2, TC-3, TC-5 (except the log and `SIGHUP`); TC-1 (the command).

## Required tests

- Unit: text for each case; command for each system; no token and no port in it; versions.
- Business, real process: TC-2 with both versions; refusal in a window and captured; data folder open to others: nothing opened.
- The tests of SP-002 and SP-015 on captured output pass unchanged; the texts that changed are listed in the notes.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
