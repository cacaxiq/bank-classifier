# Review of the workflow and the guide — cycle 07

Scope: T-068 and T-069 of SP-017 (version 2), uncommitted in this clone, against ADR 0018. Experiments ran in a copy, `/tmp/tmp.P7Yr5cwOqI`, with invented data. Nothing was run on GitHub. The security of the workflow is the subject of another report.

| Task | Result |
|---|---|
| T-068, workflow, checks and changed tests | Approved. No blocking finding |
| T-069, guide | **Sent back**: finding 1, one sentence |

## Blocking

1. **`docs/guia-de-utilizacao.md`, point 3, second item (infra): on a Mac, a person who follows it word for word throws away a good program.** It says "A primeira linha da janela diz a versão. Tem de ser a que anotou. Se não for, feche a janela e não use esse ficheiro."
   - On a Mac the window is the Terminal, which writes its own lines first: the last sign-in ("Last login: …") and the path of the program followed by "; exit;". The program writes after them and does not clear the window (`window.rs`, `show`). The first line is never the version.
   - From the code of the program and from how the Terminal opens a file; no Mac was available to see it.
   - It is blocking because the sentence orders her to stop, at the first opening, and the guide is all the help she has (TC-12).
   - What would close it: "Procure a linha que começa por «Classificador Bancário, versão»", and that on a Mac there are other lines above it.

## Suggestions

2. **Guide, point 5, "Para repor a cópia" (architect, infra; dev-backend for the program): on a Mac, a copy that comes back from a pen can leave the data folder open to other accounts, and then the page no longer opens by itself.** Many pens (FAT, exFAT) keep no permissions, so the folder probably comes back with others; this was not seen on a Mac. What follows was confirmed, with the program built to behave as on a Mac and a folder in mode 755: no page opens, the window gives the address to copy, and a second double click shows neither page nor address. So "ela volta", in point 3, is no longer true, and she cannot correct it without a terminal. SP-017 Behavior 13 asks for this way of copying. Two ways out: she copies what is *inside* her copy into the folder that is there, or the program takes the folder back when it is the default one, as it already does with the store.
3. **Guide, point 3 (infra):** after a second double click on a Mac, a second window stays, with "já está aberto". The guide does not say which one can be closed, and closing the other ends the program.
4. **Guide, point 4, step 4 (infra):** it says to see whether purchases appear as "saídas", not what to do when they do not, nor that a short card file asks what the positive amounts are. One sentence: change the answer about positive amounts, or check the account.
5. **Guide, point 1, step 5 (infra):** on the first day the page also lists `por-testar-windows` and `por-testar-mac`. Say to leave them. Point 5 says that she would lose "as categorias e as regras"; she would lose the movements too, and the bank gives only some months back.
6. **`scripts/workflow-test.mjs` (infra): it proves what the workflow may do, not that it still tests.** It accepted the workflow without the Rust suite, without the end-to-end suite, without `check-program.mjs`, without the Intel Mac, with one engine only, and with `|| true` after a suite. TC-7 does not ask for this, but TC-11 rests on it, and the job that offers the files looks only at whether the others passed. Require the three machines and the lines of the four checks.

## Checked, no finding

- **The workflow against Behavior 12 and version 2.** Triggers, permissions, the three actions by commit, machines, time limits, cancelling, `--locked` and `--frozen-lockfile`, the C runtime inside, both processors with `lipo`, the signature after it, macOS 11, the version from the commit, the hash of pnpm. The suites run on the file delivered. A suite that fails also fails its step behind the `sed`, because `shell: bash` stops at an error inside a pipe. Only the last job gives the final names, after comparing the SHA-256, on `main` and when every job passed. Its own test: 50 passed.
- **`check-program.mjs` fails when the program is wrong.** The real script, with stand-ins for the commands of macOS and a program built to behave as on a Mac. A right program: 11 of 11, three times. Each of these made it end with 1, in the check meant for it:
  - the page does not open; it does not open from a folder with a space and accents; it does not open the second time;
  - the program does not hear that the window was closed; takes 12 seconds to end; leaves the session files;
  - another version is not told apart; the version is not the one of the build; the window does not say what it should;
  - the data of the other version is not found; `session.html` can be read by others;
  - the zip lost the permission to run; one processor only; a library that is not of the system; needs macOS 15; no valid signature.
- On a machine that opens no page at all, the three checks of the page are "NOT VERIFIED" and the run passes, as TC-9 allows. **Whoever gives the file to the owner has to read that line first**, as `infra.md` says.
- It refuses without `CI` and when the data folder exists. No token was in the output of any of the runs. Its reader of Windows libraries gave the same names as `objdump` for two programs.
- **The changed tests are not weakened.** The limit of file size, in bytes, is the same as before: 32 768 and 6 144 000 with `dash`, `bash` and `bash --posix`, whose units differ. If the unit could not be measured the test would fail and not pass. The tests touched, and those of the window, pass here, and with the journal turned off five of them fail. `settings.rs` has the same cases with paths of the system. In `logging.rs` the earlier log is closed first, as when a process has ended. The `^D` taken out of `sp017_window.rs` is only what `script` adds.
- **Guide against the product.** Names of files, folders, screens and buttons are those of the code and of the workflow. The order is that of Behavior 13, the warnings those of Behavior 14, and it says never to turn off the protection. It asks for no command.

## Not verified, skipped, only the user

**Not verified:** everything that only GitHub, Windows or macOS can show: TC-8, TC-9 and TC-11, the PowerShell part of `check-program.mjs`, the upload without a zip, the names of the buttons in the systems, the link to the list of runs. The end-to-end suite on the three engines.

**Skipped or deviated:** the Windows half of `check-program.mjs` was read and not run, besides its reader of libraries. The commits of the actions were not looked up again. The full suites were not rerun.

**Only the user can do:** the two settings of GitHub Actions before the first push, if not done yet; then follow the guide with no other help (TC-12).

VERDICT: REJECTED
