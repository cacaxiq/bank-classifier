---
id: "0015"
title: A free port at each start, one instance per data folder
status: accepted
date: 2026-12-27
author: architect
---

# 0015 A free port at each start, one instance per data folder

## Context

The security audit of cycle 01 (finding C1, reproduced in Chromium) showed a way around the start-up token of [[0010-start-up-token-on-the-loopback-api]]. A browser keeps service workers and storage per origin, and the origin of the product was always `http://127.0.0.1:8765`. While the product is stopped, another account on the computer can listen on that port; if the person opens a bookmark or reloads an old tab, the page served plants a service worker, which later sees every request of the real product, the token included.

A fixed port gives nothing in return: the address already changes at every start, because it carries the token, so it can never be bookmarked.

The fixed port also did one useful thing by accident: a second start failed because the port was taken. Without it two processes could open the same store.

## Decision

1. **The operating system chooses a free port at every start** (bind to port 0, read the port back). `BANK_CLASSIFIER_PORT` remains as an explicit setting for whoever needs a fixed port; there is no default number any more. Whoever sets it takes C1 back, and `infra.md` says so.
2. The request protection of [[0007-protect-the-loopback-api-from-other-web-pages]] is built **after** the bind, with the port obtained. Its rules do not change.
3. **The address is published in a file**, `session.address` (`http://127.0.0.1:<port>`, no token), next to `session.token`: owner-only, written after the bind, removed on a clean stop. The pipeline, the smoke check and the end-to-end harness read the address there; none of them knows a port number.
4. **One instance per data folder**, by an exclusive lock on the file `instance.lock`, held while the process lives and released by the operating system even after a crash (`File::try_lock` of the standard library, Rust 1.89 or later — no dependency). A second start ends with the cause `already_running`, changes nothing, and in a terminal shows the address of the running instance.
5. **The listening address is `127.0.0.1` and nothing else.** `127.0.0.2` could be set but every request to it was refused; with `::1` the product printed `localhost`, which a browser may resolve to `127.0.0.1`, where another account can listen on the same port and read the token from the address.
6. **Nothing in the interface may rely on browser storage between runs.** Each start is a new origin with empty storage. Only the token is stored, in the tab's session storage. What must be remembered goes to the store, through the API.

## Alternatives

- **Keep the port and answer worker-script requests with a script that unregisters itself.** Works only after the first load, when the worker already saw the token.
- **`Clear-Site-Data` on the first page.** The planted worker answers the navigation, so the header may never arrive.
- **A random host name per start (`<random>.localhost`).** An origin nobody can guess, which would close even the residual risk below. Not chosen: the three engines and the operating systems do not resolve such names alike, and a name that is not resolved locally would be sent to a name server.
- **The process picks the port with its own random numbers.** Avoids depending on how the system chooses. Not chosen: more code, no measured gain on Linux, where the ports obtained were scattered over the whole range.

## Consequences

- A worker planted on one port is useless unless a later start receives the same port: about one chance in 14 000 to 28 000 per start on Linux. **Residual risk, accepted:** someone who gets the person to open a page of theirs could plant workers on many ports at once, which raises that chance; and an old tab reloaded after the product stops can still show a stranger's page, as any page can. Neither gives access to a token of a running instance by itself. How Windows and macOS choose the port was not verified; Windows may choose in sequence, which would make the next port guessable — to check before the product is offered there.
- The person sees no difference: `scripts/start` prints the full address, as before.
- Tests need no reserved port, so two runs do not collide.
- Browsers keep a little empty state for each old origin. Nothing personal is in it.

## Amendments

**2026-12-27 (SP-017).** The process now chooses the port at random between 49152 and 65535, with the random bytes it already uses for the token, tries again when it is taken, and only after 50 attempts asks the system. This replaces point 1 of the decision and takes the last alternative, rejected then for having no measured gain on Linux: the product is now offered on Windows and macOS, whose way of choosing was never verified. The chance of meeting a planted port is about one in 16 000 on every system. Beside the two session files there are now `session.html` and `session.version`, with the same life.
