---
id: "0018"
title: One file per system, built and tested by GitHub Actions, opened by double click
status: accepted — points 1 and 2 approved by the owner on 2026-12-27; the rest decided by the team under the autonomy grant
date: 2026-12-27
author: architect
---

# 0018 One file per system, built and tested by GitHub Actions, opened by double click

## Context

The product runs only in the Linux container of the team. The owner has a computer with Windows or macOS, we do not know which, and is not technical. An executable has to be built on its own system ([[architecture]] §10.1), and no cycle could verify either. In OQ-3 the owner chose the pipeline as a local script, with no hosted pipeline ([[0009-local-delivery-pipeline-as-a-local-script]]). The repository is on GitHub and public.

## Decision

1. **GitHub Actions builds and tests the program** on Windows, on a Mac with an Apple processor and on one with Intel. The local pipeline stays, unchanged, as the gate of every commit. The hosted machines add systems and browser engines; they publish nowhere.
2. **Three actions of GitHub** (`checkout`, `upload-artifact`, `download-artifact`, all MIT), named by commit. No action of others. The workflow can only read the repository, uses no secret and never runs for a pull request.
3. **The owner downloads a workflow artifact**, not a release. Needs no permission to write in the repository and publishes nothing in the owner's name. `archive: false` gives the file itself, so there is no zip around it.
4. **One file, in a window.** Windows: the `.exe`. Mac: one executable for both processors, in a zip that keeps the permission to run. The black window, or the Terminal, is what shows the address and the problems, and closing it is how the program stops.
5. **The browser opens by itself through a file** that only its owner can read and that leads to the address with the token.
6. **Not signed**, except *ad hoc* on the Mac. The guide says what the system will show.

## Alternatives

- **A GitHub release.** A shorter link, no sign-in, no limit of 90 days. Needs `contents: write` and publishes an unsigned program for anybody. It is the way to go when somebody else is to use the product; the same files would be attached.
- **Building in this container for the other systems.** Without the tools of Apple it does not work for the Mac, and nothing would be tested where it runs.
- **An `.app` for the Mac and no window on Windows**, with a button in the interface to stop. Nicer to look at. Opening an `.app` that is already running opens nothing, a refusal has nowhere to be shown without a dependency, and a program with no window goes on for days unseen. To be weighed again after the owner has used this one.
- **An installer.** Another tool, administrator questions and the same warnings.
- **A paid certificate.** About 99 USD a year for Apple, and more for Windows (figures not verified today). It is the only thing that removes the warnings. For the owner to decide if other people are to use it.
- **The address with the token as the argument of the command that opens the browser.** Simpler. The arguments of a process are visible to other accounts on macOS and Linux, and the token exists because of them ([[0010-start-up-token-on-the-loopback-api]]).

## Consequences

- An artifact of a public repository can be downloaded by anybody signed in to GitHub, and is deleted after 90 days. It holds the program and the starting data, never data of a person.
- The owner has to be signed in to GitHub to download it.
- **Windows 11 with Smart App Control on blocks an unsigned program with no exception for one file.** If that happens the choices are a certificate, another computer, or turning the protection off, which we do not advise.
- On macOS, each version has to be allowed again in the settings.
- The runs, their logs and the test results are public. Nothing personal can be in them: the workflow has only the repository.
- The hosted run is also the independent re-run that ADR 0009 said was missing, for the tests. The ledger and the audit stay local.

**Note (2026-12-27):** WebKit is tested on the two Macs only; see SP-017, last version.
