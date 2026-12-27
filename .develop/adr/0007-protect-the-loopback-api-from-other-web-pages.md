---
id: "0007"
title: Protect the loopback API from other web pages
status: accepted
date: 2026-12-26
author: architect
---

# 0007 Protect the loopback API from other web pages

## Context

There is no sign-in ([[0004-owner-on-every-record-no-sign-in-in-mvp]]) and the API listens on loopback ([[0001-local-web-application-on-loopback]]). Any page the person has open in the same browser can send requests to a loopback address: cross-site form posts and file uploads are sent without asking, and DNS rebinding lets a hostile page read responses. Without protection, a web page could read every transaction or call "delete all data" ([[prd]] §7: only the person at the computer may see the data).

## Decision

At the HTTP adapter, before any use case:

1. Reject any request whose `Host` is not the product's own loopback address and port.
2. Reject any request that changes data (every method except `GET`/`HEAD`) whose `Origin` is not the product's own origin.
3. Never send cross-origin permission headers.
4. Send a content security policy that allows only the product's own origin and no inline script, and forbid framing.

## Alternatives

- **A secret token generated at start-up and required on every request.** Stronger against other local programs too. *Rejected in the first version of this record and later adopted — see "Amendments".* The reasoning at the time: the interface needs a way to obtain it (a link with the token, a cookie), which is sign-in in disguise; other local programs running as the same user can read the store file anyway.
- **Do nothing; it is only local.** Rejected: this is the best-known weakness of local web tools and the data is bank data.

## Consequences

- A small, testable middleware in the foundation, with tests for a foreign `Host`, a foreign `Origin` and a missing `Origin` on a changing request.
- Tools that call the API without an `Origin` (scripts) are refused on changing requests; the tests send it.
- On publication this is replaced by sign-in plus the usual cross-site protections.

## Amendments

**2026-12-26 — after the design audit ([[design]], findings 1 and 9) and the user's approval.**

- The start-up token rejected under "Alternatives" is **adopted**, as an addition to this record and not a replacement: [[0010-start-up-token-on-the-loopback-api]]. The argument used here against it covered programs running as the same user; it did not cover other accounts on the same computer.
- The decisions above are made exact (finding 9):
  - The listening address is accepted only as an IP literal and the process refuses to start unless it is a loopback address after parsing. A host name is never accepted.
  - Accepted `Host` values: `127.0.0.1:<port>` and `localhost:<port>`. Accepted `Origin` values: `http://` followed by one of the same two. A changing request with no `Origin` is refused.
  - A JSON body is accepted only with `Content-Type: application/json`.
  - Every response carries `X-Content-Type-Options: nosniff`, `Cross-Origin-Resource-Policy: same-origin`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY` and the content security policy `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`. Every `/api` response also carries `Cache-Control: no-store`.
  - The interface keeps no financial data in browser storage; the only thing it keeps is the start-up token, in session storage.
- Each rule has a test in the foundation (SP-001).

**2026-12-27 — [[0015-free-port-at-each-start-and-one-instance-per-data-folder]].** The listening address is accepted only when it is `127.0.0.1`. `<port>` in the rules above is the port obtained by the bind. The `400` and `431` answers the HTTP library gives by itself, to requests it cannot parse, do not carry the headers of this record; they hold no data of the product. Accepted.

**2026-12-27 — security audit of cycle 02, finding C8.** The content security policy gains `font-src 'self'`: the two fonts of the design system are files of the product. The policy in force, in full, replacing the one quoted above: `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`. The two upload routes of SP-003 accept `multipart/form-data` instead of JSON; `Host`, `Origin` and token are checked on them as on the others. Accepted.
