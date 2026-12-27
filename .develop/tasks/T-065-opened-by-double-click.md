---
id: T-065
title: Opened by double click
spec: SP-017
story:
owner: dev-backend
status: done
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

**2026-12-27, dev-backend.** SP-017 Behavior 1 to 5.

- New `platform/window.rs`: the version, the command that opens the page (a pure function; run through a parameter), the texts of the window, the second opening, the wait for Enter. `session.rs` writes `session.address`, `session.version`, `session.html` and, last, `session.token`. `startup.rs` decides once whether there is a window. `refusal_text.rs` has the texts of refusals and the line of the code.
- **Texts changed:** in a terminal there is no JSON line any more; a refusal ends with "Código: `<cause>`", or "Código: migration_failed (migração N)"; "a última linha do registo mostrada acima" is now "o código abaixo"; the text of a normal start is that of Behavior 3. `sp015_refusals.rs` was changed for this, only in its terminal half. The tests on captured output pass unchanged.
- **Opened again with no page to open** (Linux, folder open to others, first instance still starting): the text of SP-015, "já está a correr", with the address when it is safe. The spec gives none for this. On Windows it waits for Enter, or the address would vanish.
- A running instance without `session.version` counts as another version.
- Exercised: release program in a terminal; `session.html` opened as a file in Chromium leads to the product with the token accepted.
- Files: `platform/{window,session,startup,refusal_text,mod,settings,token}.rs`, `testing/mod.rs`, `tests/business/{sp017_window,sp015_refusals,process,main}.rs`.
- `cargo llvm-cov --workspace --fail-under-lines 80` on the shared tree (with the unfinished work of T-020 and T-028), twice in a row at the end: 88 + 238 + 87 passed, 1 ignored, 0 failed; 98.8% of lines. One earlier run failed in `sp015_tc11`: under load the test client gave up after 10 s, which cancels the import it waits for. `post_statement` in `process.rs` now waits 60 s. Clippy with warnings as errors, format and secret scan clean.

**Not verified**
- Only on Windows: that `explorer.exe <file>` opens the default browser, also when the folder has a space, a comma or an accent; the accents in the console; that the window waits for Enter. Only on the Mac: `/usr/bin/open`, and `script` with the arguments of macOS in the tests. Firefox and WebKit: T-067.
- The code compiles for Windows (msvc, gnu) and for both Macs: `cargo clippy --target`, with the C compiler replaced by an empty one, because nothing is linked. On Windows only one lint is left, an unused import in `sp006_rules.rs`, which is not of these tasks.
- For T-068: the unit tests of `settings.rs` that use paths such as `/home/someone` with the rules of this system should fail on Windows, where they are not complete paths.

**Skipped or deviated**
- New files `window.rs` and `stop.rs`, not named in the task, to keep apart what depends on the system.

**Only the user can do**
- None.
