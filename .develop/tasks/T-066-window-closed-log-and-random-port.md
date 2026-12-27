---
id: T-066
title: Window closed, log and random port
spec: SP-017
story:
owner: dev-backend
status: done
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

**2026-12-27, dev-backend.** SP-017 Behavior 6 to 8.

- **Stop** (`platform/stop.rs`, new): Ctrl+C and TERM as before; `SIGHUP` only in a window; on Windows closing the window, ending the session and shutting down. Deadline 5 s, 3 s on Windows. A second Ctrl+C still ends the wait; a second `SIGHUP` does not, because the terminal and its shell may both send it for one closed window.
- **Log:** in a window, `bank-classifier.log`, owner-only, replaced once the lock is held. If it cannot be made the product starts without a log.
- **Port:** 49152 to 65535 from the random bytes of `uuid`, 50 attempts, then the system.
- Files: `platform/{stop,startup,logging,files}.rs`, `tests/business/sp017_window.rs`.
- Tests of T-065 and T-066: 11 in `sp017_window.rs`, and unit tests in `window.rs`, `session.rs`, `startup.rs` and `refusal_text.rs`. The business tests were seen to fail before the code; the one on captured output, which had to pass before too, was seen to fail with the code changed in a copy, as were ten other changes. The new unit tests were written with the code and not each seen to fail.
- `scripts/pipeline` and `scripts/start` unchanged. Its publication functions (stop, no other instance, install, start, smoke check) were run in a scratch folder with the release program and a temporary data folder: all passed, also after a `SIGHUP` and for a second publication. The whole pipeline was not run: it needs a commit.
- `cargo llvm-cov --workspace --fail-under-lines 80` on the shared tree (with the unfinished work of T-020 and T-028), twice in a row at the end: 88 + 238 + 87 passed, 1 ignored, 0 failed; 98.8% of lines. One earlier run failed in `sp015_tc11`: under load the test client gave up after 10 s, which cancels the import it waits for. `post_statement` in `process.rs` now waits 60 s. Clippy with warnings as errors, format and secret scan clean.

**Not verified**
- Only on Windows: closing the window, ending the session and shutting down within the time the system gives; that ports reserved by the system are refused and skipped; the permissions inherited by the files. Only on the Mac: that closing the Terminal window sends `SIGHUP` to the program.

**Skipped or deviated**
- Captured and **without** `nohup`, `SIGHUP` still ends the program, as before this spec. TC-5 can be read as asking otherwise; "exactly as today" was followed.
- In a window, the warning that the data folder is open to others is written before the lock, so it is in no log (Behavior 7 says so).

**Only the user can do**
- None.

**2026-12-27, dev-backend, after the checks of cycle 07.**

- **C18.** `bank-classifier.log` has at most 5 MB. When a line does not fit, the file becomes `bank-classifier.earlier.log`, in the place of the one before, and a new one begins: 10 MB in all, the newest lines kept. The log of the start before is also kept there, and the reason of a start that was refused is written again in each new file of the next start, so a flood does not take it away. After that next start it is no longer carried on. A refusal before the lock is still in no log, only in the window (Behavior 7). Exercised in a terminal: 200 000 requests with no token, see the reply of the task.
- **Opened again while the first is stopping** (review, 4). The session files now go when the stop begins, and not at its end. In a window, a start that finds the folder taken and no address says "Aguarde um momento…" and waits up to 8 s (6 on Windows) for the lock, then starts normally. If the other one gets an address meanwhile, it was starting, and its page is opened. If the time passes: "O Classificador Bancário ainda não acabou de abrir ou de fechar noutra janela. Os seus dados não foram alterados. Espere um minuto e abra este programa outra vez. Se voltar a acontecer, reinicie o computador.", code 2, and Enter on Windows. Captured output does not wait, as before.
- **C17.** The comment in `session.rs` says what the history of the browser keeps and why it is harmless once the program has stopped.
- Files: `platform/{logging,startup,session,stop,window,refusal_text}.rs`, `tests/business/sp017_window.rs`.
- Tests: 5 unit, 3 business, 1 changed (the log of a window). The ones for the log, the wait and the text were seen to fail before the code; the one for a folder whose instance has an address passed before too, because the earlier code never waited.
- `cargo llvm-cov --workspace --fail-under-lines 80` in a private copy, the staged tree with these files on top, because another dev is in the middle of `importing` and `http.rs`: 93 + 242 + 87 passed, 1 ignored, 0 failed; 98.8% of lines. On the shared tree two tests of `importing` fail with that work: `sp003 s001_ac2` and `sp007 s002_ac4`. Clippy clean in the copy, also for Windows and for the Mac (product code only).
- Not verified: Windows and macOS, by running. Skipped or deviated: "Aguarde um momento…" is a line that Behavior 3 does not list. Only the user can do: none.
