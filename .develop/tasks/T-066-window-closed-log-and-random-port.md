---
id: T-066
title: Window closed, log and random port
spec: SP-017
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-065]
date: 2026-12-27
---

# T-066 Window closed, log and random port

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

SP-017 Behavior 6 to 8: the stop when the window is closed on each system, with its deadline; `bank-classifier.log` in a window; the random port.

## Contracts and boundaries

- Works in `platform/startup.rs`, `logging.rs`, `files.rs`. After T-065, same files.
- `SIGHUP` is listened to only in a window. The whitelist of the log does not change.
- [[0015-free-port-at-each-start-and-one-instance-per-data-folder]], amendment of 2026-12-27.

## Acceptance criteria covered

SP-017/TC-4 (macOS and Linux), TC-5, TC-6.

## Required tests

- Business, real process: `SIGHUP` in a window, captured and under `nohup`; the log of a window has the lines of today and no personal data (repeat the test of SP-001 on the file); a second start leaves the log of the first; 20 ports.
- The Windows code compiles: `cargo check` for a Windows target when this machine can; otherwise say so, T-068 proves it.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
