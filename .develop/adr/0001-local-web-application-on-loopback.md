---
id: "0001"
title: Local web application — one process on loopback serving API and interface
status: accepted
date: 2026-12-26
author: architect
---

# 0001 Local web application on loopback

## Context

[[prd]] §6: the product runs on the person's computer (Windows, macOS, Linux), is used through a desktop browser, works offline, stores its data in one place on disk the person is shown (SR-3, [[S-008-delete-my-data]] AC-7), and must not block later publication as an online service (pitch change 3).

## Decision

One process on the person's computer listens on the loopback address and serves both the HTTP API and the built interface. The browser is the only client. Data is in one store file in the per-user data folder.

## Alternatives

- **Everything in the browser, no process** (storage in the browser). Nothing to start, trivially publishable as static files. Rejected: browser storage is not "a place on the computer" the person can be shown, back up or inspect; it is tied to one browser profile and can be evicted; and publication would still need a server to be written from nothing.
- **Desktop shell (Tauri, Electron).** Feels like an installed program. Rejected: the PRD asks for use through a browser; a shell adds packaging per operating system and a second runtime for no requirement.
- **Separate API and interface servers.** Rejected: two things to start and a cross-origin setup, for one user on one machine.

## Consequences

- Publication is the same deployable behind sign-in with a different store adapter — a deployment decision, as required.
- The loopback address is reachable by any page in the person's browser: see [[0007-protect-the-loopback-api-from-other-web-pages]].
- The person starts a process before using the product; an installer is not in scope.
