---
id: "0010"
title: Start-up token on the loopback API
status: accepted — decided by the user on 2026-12-26 with the approval of the architecture (security finding F1)
date: 2026-12-26
author: architect
---

# 0010 Start-up token on the loopback API

## Context

The design audit ([[design]], finding 1) showed that "protected by the computer's user account" was true of the store file and not of the API: a loopback port is reachable by every operating-system account and every local program on the computer, and the `Host` and `Origin` checks of [[0007-protect-the-loopback-api-from-other-web-pages]] bind only browsers. On a computer with two accounts logged in, the other account could read every transaction or call "delete all data" while the product runs. [[prd]] §7 says only the person using the computer may see the data. ADR 0007 had rejected a token as "sign-in in disguise"; the audit offered two ways out — a token, or the risk accepted in writing — and the user chose the token.

## Decision

1. **A random token is generated at every start** of the process: two version-4 UUIDs (244 random bits from the operating system's random source, through the already approved `uuid` crate — no new dependency). It lives in the process's memory, is never logged and never appears in a query string.
2. **Every request under `/api` must carry it** as `Authorization: Bearer <token>`, compared in constant time. The only exception is `GET /api/health`, which answers "up" and nothing else. A missing or wrong token gives `401` with the code `session_required`. The built interface (static files) is served without it: it contains no data.
3. **How the person's browser gets it, with nothing to type:**
   - the process writes the token to `session.token` in the storage folder, readable by the owner only, replaced at each start and removed on a clean stop;
   - when its standard output is a terminal, it prints the address `http://127.0.0.1:<port>/#token=<token>`; `scripts/start` shows the same address. When the output is captured (the pipeline, the tests) the token is not printed;
   - the interface reads the token from the address fragment — a fragment is never sent to a server — removes it from the address at once, keeps it in the tab's session storage and sends it on every request;
   - without a valid token the interface shows one screen, in pt-PT, saying to open the product from the address shown at start-up. It shows no data.
4. The pipeline's smoke check and the end-to-end harness read the token from `session.token` in their own storage folder.
5. This is **not** sign-in: no account, no password, nothing stored between runs. [[0004-owner-on-every-record-no-sign-in-in-mvp]] stands.

## Alternatives

- **Accept the risk in writing** (the audit's option b). Rejected by the user.
- **A cookie set on the first page load.** Rejected: whoever loads the first page gets the cookie, so another account would too; and cookies on loopback are shared across ports, so another local web server could receive it.
- **A cookie exchanged for the token from the fragment** (`HttpOnly`, `SameSite=Strict`). Keeps the token away from scripts and survives new tabs. Rejected for now: same-site does not distinguish ports on loopback, so the `Origin` rule would have to carry more weight, and it adds an endpoint. Reconsider if new tabs losing the session annoys the person.
- **A per-user socket instead of a TCP port.** The right tool on systems that have it; browsers cannot open one.
- **The process opens the browser itself.** Friendlier than a printed address. Not designed: needs a dependency outside the approved list.

## Consequences

- The API is as protected as the store file: whoever can read the token file could read the store anyway. Programs running as the person's own account are **not** stopped — stated as a residual risk in [[architecture]] §7.4.
- Opening the product from a bookmark, in a second browser, or in a tab left open across a restart shows the "open from the start-up address" screen. The person starts from `scripts/start` (or the address the executable prints) every time.
- A tab opened by hand at the plain address has no token; links opened in a new tab may or may not carry the session storage, depending on the browser. Accepted.
- The token in session storage can be read by script running in the product's origin. The content security policy allows only the product's own scripts; a script that ran there could call the API anyway.
- Built and tested in the foundation (SP-001): missing token, wrong token, token in a query string (ignored), health without token, constant-time comparison, token absent from every log line.
- On publication the token is replaced by sign-in and session protections ([[architecture]] §7.5).

**Amended 2026-12-27 (SP-002).** The port is bound **before** the token file is written, and on a clean stop the file is removed only when it still holds the process's own token. In the order first built, a second start on the same data folder replaced and then removed the token file of the running instance.

**Amended 2026-12-27 (security finding C1, SP-002).** [[0015-free-port-at-each-start-and-one-instance-per-data-folder]]: the port is a free one chosen at each start, the address is published in `session.address` beside the token file, and a lock on the data folder allows one instance. A second start therefore never reaches the token file; removing it only when it holds the process's own token stays as a safeguard.

**Amended 2026-12-27 (SP-017).** The process opens the browser itself, on Windows and macOS, when it was started in a window. It needs no dependency: a command of the system opens `session.html`, a file only its owner can read, which leads to the address with the token. The address itself is never an argument of a command, because other accounts can read those. The alternative "the process opens the browser itself", rejected above for needing a dependency, is taken in this form.
