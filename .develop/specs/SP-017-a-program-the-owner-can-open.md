---
id: SP-017
title: A program the owner can download and open
type: feature
status: in progress
order: 9
wave: 7
depends_on: [SP-015]
story:
owners: [infra, dev-backend, dev-frontend]
priority: 1
estimate: L
change: C-011
version: 3
external:
date: 2026-12-27
---

# SP-017 A program the owner can download and open

## Goal

A person who is not technical downloads one file, opens it with a double click and uses the product, on Windows or on a Mac (Apple or Intel). The file was built and tested by GitHub Actions on those systems.

## Scope

Included: what the program does when it is opened from a window (browser, texts, stop, log); a random port; the interface texts that speak of a terminal; the workflow that builds and tests; the guide in pt-PT.

Not included: an installer, an icon, a menu entry, automatic updates or a notice of a new version; a paid certificate (signing, notarization); a public release; Linux packages; a button that stops the program; starting with the computer. `scripts/pipeline` and `scripts/start` stay as they are.

## Behavior

Read [[0018-one-file-per-system-built-by-github-actions]], [[architecture]] sections 4.2, 7.2 and 8, [[0010-start-up-token-on-the-loopback-api]] and [[0015-free-port-at-each-start-and-one-instance-per-data-folder]].

"In a window" means that standard output is a terminal: the black window Windows opens for the program, or the Terminal window of the Mac. Captured output (the pipeline, the tests) behaves **exactly as today**: JSON lines on standard output, no browser, no waiting, no log file.

**1. The contract between the tasks** (nothing in the HTTP contract changes).

| What | Value |
|---|---|
| File for Windows | `Classificador-Bancario.exe`, x86-64, downloaded as it is |
| File for the Mac | `Classificador-Bancario-Mac.zip`, holding one executable `Classificador-Bancario` for both processors |
| Version | text compiled in from `BANK_CLASSIFIER_BUILD` (`option_env!`), `<date of the commit>-<7 characters of the commit>`, for example `2026-12-28-7be7f93`; without it, `desenvolvimento` |
| `session.html` | in the data folder, beside `session.address` and `session.token`, with their life and permissions |
| `session.version` | the same; holds the version |
| `bank-classifier.log` | in the data folder, owner-only, only when the program runs in a window |

**2. The browser opens by itself.** On Windows and macOS, in a window, once the program answers, it opens `session.html` in the default browser. The page leads at once to `http://127.0.0.1:<port>/#token=<token>` (`<meta http-equiv="refresh">`, no script) and has a link "Abrir o Classificador Bancário" for a browser that does not follow.
- **The address with the token is never an argument of a command**: the arguments of a process can be read by other accounts of the computer, and they are who the token stops. The argument is the path of the file, which only its owner can read.
- Commands of the system, by full path, no shell and no dependency: `/usr/bin/open <file>`; `%SystemRoot%\explorer.exe <file>`.
- When the data folder can be read or written by others (`open_to_others`), nothing is opened: the window says to use the address.
- On Linux nothing is opened; the terminal shows the address, as today.

**3. What the window says**, and nothing else (no JSON lines):

> Classificador Bancário, versão 2026-12-28-7be7f93
> A aplicação abriu no seu navegador. Deixe esta janela aberta enquanto a usa.
> Para terminar, feche esta janela. Os seus dados ficam guardados.
> Se a página não abriu, copie este endereço para o navegador:
> http://127.0.0.1:…/#token=…

When nothing was opened, the second line is "Abra este endereço no navegador e deixe esta janela aberta enquanto usa a aplicação:", with the address, and the last two are left out.

**4. Opened again while it is running** (`already_running`): the page of the running instance is opened in the browser, by its `session.html` and under the condition of Behavior 2, and the new process ends with code 2, as today, changing nothing. The window says "O Classificador Bancário já está aberto. Abrimos a página no seu navegador." and does not wait. This is how she comes back after closing the tab.
- **When `session.version` is another version**, nothing is opened and the window waits (Behavior 5): "Está aberta outra versão do Classificador Bancário. Feche a janela dela e abra este programa outra vez."

**5. A start that is refused** shows the text of SP-015, then "Código: `<cause>`" (and the number of the migration, when there is one), because the last line of the log is no longer above it: the texts that name "a última linha do registo mostrada acima" name "o código abaixo" instead. On Windows, where the window goes away with the program, it ends with "Prima Enter para fechar esta janela." and waits, only when standard input is a terminal too. The Terminal of the Mac stays open by itself.

**6. Stopping.** Closing the window is a stop like Ctrl+C: running requests end, the session files go, `app_stopped` is logged.
- Windows: closing the window, ending the session and shutting down (`ctrl_close`, `ctrl_logoff`, `ctrl_shutdown` of tokio). Windows gives about 5 seconds, so the deadline is 3 seconds there.
- macOS and Linux: `SIGHUP`, **only when in a window**. The pipeline starts the program with `nohup`, which ignores `SIGHUP`; listening to it would undo that and end the published instance with its terminal.
- Closing the tab stops nothing. A window closed at any moment loses nothing already saved.

**7. The log.** In a window, the JSON lines go to `bank-classifier.log`, replaced at each start, opened once the lock is held (a second start must not empty the log of the first). It has what standard output has today and no personal data. Lines before the lock are not written: the code is in the window. Nothing is written to the window after Behavior 3, which also avoids a program that stops when somebody selects text in a Windows console.

**8. A random port.** Without `BANK_CLASSIFIER_PORT`, the program chooses a port at random between 49152 and 65535 (random bytes of `uuid`, already approved), tries up to 50 that are taken or reserved, and only then asks the system for one. The way Windows and macOS choose was never verified, and a port that can be guessed is finding C1.

**9. Data on each system.** The folder does not change ([[infra]]) and is not beside the program, so replacing or deleting the program never touches it.
- **macOS:** as Linux: folder `700`, files `600`.
- **Windows:** the program sets no permission. `%LOCALAPPDATA%` gives access to the account, to SYSTEM and to the administrators, and what is created in it inherits that. It is verified on the runner. A folder chosen with `BANK_CLASSIFIER_DATA_DIR` is not checked on Windows; the guide does not mention that setting.

**10. A new version** is a new file, opened in place of the old one after its window is closed. The migration makes its copy, as in SP-015. An older version refuses newer data, as today.

**11. Interface texts** that send her to a terminal:
- Without a token: "Abra a aplicação a partir do programa." and "Abra o Classificador-Bancario com duplo clique. Se ele já estiver aberto, abre-se uma página nova. O endereço completo também está na janela do programa e muda em cada arranque."
- The program stopped: "Abra o Classificador-Bancario outra vez: abre-se uma página nova. Esta já não volta a funcionar: pode fechá-la." Heading and second paragraph stay.

**12. The workflow** `.github/workflows/program.yml`.
- **Runs** on a push to `main` that touches `backend/`, `web/`, `contracts/`, `scripts/check-program.mjs` or the workflow, and by hand (`workflow_dispatch`). Never on `pull_request`: the repository is public.
- **Permissions:** `contents: read` for the whole workflow and nothing else. No secret is used. `persist-credentials: false` in the check-out.
- **Actions:** only `actions/checkout`, `actions/upload-artifact` and `actions/download-artifact`, all of GitHub, each named by its 40-character commit with the version in a comment. On 2026-12-27: `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1), `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (v7.0.2), `9000827ccba6bdab643e8b6fd33ac0654aef8333` (v8.0.2). Rust and Node.js are in the images; pnpm is installed at the version of `package.json`. No cache.
- **Machines:** `windows-2025`, `macos-15` (Apple), `macos-15-intel`, never `-latest`. Each job has a time limit; a newer run cancels the older one.
- **Build**, with `--locked` and `--frozen-lockfile`, the interface first. Line endings are not converted on Windows (`core.autocrlf false` before the check-out). Windows with the C runtime inside (`-C target-feature=+crt-static`), so nothing has to be installed. The Mac file is built once on `macos-15` for both processors, joined with `lipo`, signed *ad hoc* (`codesign -s -`; without it an Apple processor refuses to run it), put in a zip that keeps the permission to run, with `MACOSX_DEPLOYMENT_TARGET=11.0`.
- **Tests on each of the three machines:** the Rust suite, the interface suite, and the end-to-end suite in the three engines, **run on the very file that is delivered**. Then `scripts/check-program.mjs` (Node.js, no dependency): the checks TC-8 to TC-10. A test that cannot exist on a system says so with `cfg` and a reason; none is weakened.
- **Artifacts:** the two files of Behavior 1, uploaded only after every job passed, unzipped (`archive: false`), kept 90 days. Nothing else is uploaded: no log, report, screenshot or data folder. The summary of the run gives the version and the SHA-256 of each file.
- **Data:** the workflow has only what is in the repository, whose fixtures are invented. It prints no token.

**13. The guide**, `docs/guia-de-utilizacao.md`, in pt-PT, at most two pages, for a person who never opened a terminal; the README links to it and stops saying that nothing is usable. In this order: which file; how to download it (signed in to GitHub, the page of the run, "Artifacts"); opening it the first time on Windows and on the Mac, with what appears (Behavior 14); what the window is; how to stop; where the data is and how to copy it; how to put a copy back; a new version; when something goes wrong (the code in the window). It says that there is no other copy of the data, and that the files of the bank must not be sent to anybody nor put in GitHub.
- **Copying the data**, with the program closed. Windows: write `%LOCALAPPDATA%` in the address bar of the Explorer, copy the folder `bank-classifier`. Mac: in the Finder, "Ir" → "Ir para a pasta…", `~/Library/Application Support`, copy the folder `bank-classifier`. Putting it back is the same way round.

**14. The file is not signed, and the system will say so.** What the person sees and does:

| System | What appears | What to do |
|---|---|---|
| Windows, in the browser | the download may be held as "not commonly downloaded" | Keep it: menu "…" of the download → "Manter" |
| Windows, first opening | SmartScreen: "O Windows protegeu o seu PC" | "Mais informações" → "Executar mesmo assim". Once per file |
| Windows 11 with **Smart App Control** on | the program is blocked, with no way to allow only this one | Stop and tell us. The guide does **not** say to turn the protection off |
| macOS 15 or later | "… não foi aberto", Apple could not verify it; the buttons are to close and to move to the bin | Close, **not** the bin. System Settings → Privacy & Security → Security, "Open Anyway", within about an hour; the password of the Mac; open again and confirm. Once per version |
| macOS 11 to 14 | the same warning | Ctrl+click on the file → "Abrir" → "Abrir" |

The names in Portuguese change with the version of the system and could not be read in the pages of Apple and Microsoft from here. The guide describes where each button is and gives the Portuguese and the English name; T-069 confirms them as far as it can, and marks those it could not.

## Acceptance criteria

- **SP-017/TC-1** — Given the program just started in a window, When `session.html` is opened as a file in Chromium, Firefox and WebKit, Then the product is shown, with the token taken from the address; and the command that opens it has the path of the file and neither the token nor the port among its arguments.
- **SP-017/TC-2** — Given a running instance, When the program is opened again in a window, Then it opens the page of the running one and ends, and store, session files and log of the first are unchanged; When the running one is another version, Then nothing is opened and the text of Behavior 4 is shown.
- **SP-017/TC-3** — Given a start that is refused, in a window, Then the text and the code are shown, and on Windows it waits for Enter.
- **SP-017/TC-4** — Given the program in a window, When the window is closed (`SIGHUP`; `ctrl_close`), Then it ends within its deadline, the session files are gone, and a movement saved before is there at the next start.
- **SP-017/TC-5** — Given captured output, also under `nohup`, Then standard output is as before this spec, there is no `bank-classifier.log`, no browser command runs, a refusal does not wait, and `SIGHUP` does not end the program; `scripts/pipeline` publishes without a change.
- **SP-017/TC-6** — Given 20 starts, Then every port is between 49152 and 65535 and they are not consecutive; Given ports that are taken, Then the start succeeds with another.
- **SP-017/TC-7** — Given the workflow file, When it is checked by a test in the repository, Then its permissions are `contents: read` only, every `uses:` has a 40-character commit and is one of the three approved, there is no `pull_request`, no `secrets.`, no label `-latest`, and only the two files are uploaded; the test is shown to fail for each of these.
- **SP-017/TC-8** — Given the files of a run, Then the Windows one needs only libraries that Windows has (no `VCRUNTIME140.dll`), the Mac one holds `x86_64` and `arm64`, passes `codesign --verify`, needs only libraries of the system, and can be run after being unzipped.
- **SP-017/TC-9** — Given a clean account of the runner, When the file is opened as the Explorer and the Finder do, Then the data folder is the default one, its permissions are those of Behavior 9 (read with `icacls` and `stat`), and within 60 seconds the log shows a page that presented the token; When the window is closed, Then the program ends. On a machine that does not allow this, the summary of the run says which part was not verified.
- **SP-017/TC-10** — Given data made by the previous version of the program, When it is closed and the new file is opened, Then accounts, movements, categories and rules are all there.
- **SP-017/TC-11** — Given a commit on `main`, Then the run on the three machines passes, with the end-to-end suite in the three engines, and offers exactly the two files.
- **SP-017/TC-12** — Given the guide, Then every step of Behavior 13 and 14 is there, it asks for no command in a terminal, and a person who did not write it follows it with no other help. The owner is that person: until then it is "not verified".

**When it is accepted.** TC-8, TC-9 and TC-11 exist only after the first push. The gate of the cycle proves the others; the spec is accepted when a run is green. A failure on a system is corrected under the same change record.

## Contracts and data

- No operation, code or schema of the HTTP contract changes. No migration, no new crate or npm package.
- New files in the data folder: `session.html`, `session.version`, `bank-classifier.log`.
- New in the repository: `.github/workflows/program.yml`, `scripts/check-program.mjs`, `docs/guia-de-utilizacao.md`.

## Tasks

1. [[T-065-opened-by-double-click]] — dev-backend
2. [[T-066-window-closed-log-and-random-port]] — dev-backend, after T-065: same files
3. [[T-067-interface-texts-and-opening-page-in-three-engines]] — dev-frontend, after T-065
4. [[T-068-build-and-test-on-windows-and-mac]] — infra, after T-066 and T-067
5. [[T-069-guide-for-the-owner]] — infra, after T-068

## Tests

- Unit: texts of the window for every case; the command for each system; the choice of port with taken ports; comparison of versions.
- Business, real process: TC-2 to TC-6, with the `script` command where a terminal is needed (it differs between Linux and macOS). What needs a Windows console is in `check-program.mjs`.
- UI: TC-1; the two changed screens — three engines.
- Accessibility: axe on the two changed screens and on `session.html`.
- On the runners: TC-8 to TC-11.

## Depends on

- SP-015: the refusals explained in the terminal, and the copy before a migration, which a new version relies on.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New. Why: QA of cycle 06 approves the use with real files, and the product runs only in the container of the team. "Starting by a command in a terminal, with an address that changes each day, is the hardest part for a person who is not technical." Windows and macOS were "not verified" in every cycle. Change record: to be opened by the orchestrator.

- **Version 2 — 2026-12-27.** Security of cycle 07, finding C19 (board 42) and its conditions for the workflow. Where this differs from Behavior 12 and 13 and from TC-7 and TC-11, this wins. Nothing of it is built yet, and it is closed before the first file is offered to the owner.
  - **Why:** a pull request from a fork can bring its own version of the workflow, with its own trigger, and offer a file with the name of the program on the same page of GitHub.
  - **Triggers by allowed list:** the test accepts exactly `push` to `main` and `workflow_dispatch`, and refuses anything else. A run by hand on another branch offers no file.
  - **Permissions** are checked in each job too. No `${{ github.event… }}` and no name of a branch inside a `run`.
  - **An untested file never has the final name.** What passes between machines is called `por-testar`, kept 1 day. A last job, which needs all the others, compares its SHA-256 with that of the build and only then uploads the two files. TC-7 and TC-11 allow that one.
  - **The guide leads to the right run:** a link to the runs of `program.yml` filtered by event `push`, branch `main` and success. It says never to accept the file from a link, a message or a pull request, and to compare the version in the window with the one in the summary of the run.
  - `packageManager` has the hash of pnpm; the summary has the versions of Rust and Node.js.
  - `check-program.mjs` never prints the window, `session.*` or the address of the page, also when a check fails; the token is masked.
  - On the runners, the page is opened by the real `open` and `explorer.exe`, with a space and accents in the path.
  - **Only the owner can do**, before the first push of the workflow: on GitHub, Settings → Actions → General, approval of workflows from forks for **all external contributors**, and read-only workflow permissions.
  - Tasks updated: T-068, T-069.

- **Version 3 — 2026-12-27.** Behavior 12 and TC-11: the end-to-end suite runs in Chromium and Firefox on the three machines, and in WebKit on the two Macs. WebKit is the engine of Safari, which nobody has on Windows; there it is a test build whose Tab behaves differently. The six journeys that failed only there were read one by one, and none showed a fault of its own. Decided by the team under the owner's autonomy grant.
