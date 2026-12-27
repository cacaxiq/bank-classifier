---
id: "0013"
title: Date library — time instead of chrono
status: accepted
date: 2026-12-27
author: architect
---

# 0013 Date library — time instead of chrono

## Context

`chrono` (R11) was approved for dates, months and UTC instants. The advisory database marks it unmaintained since 2026-09-14 (RUSTSEC-2026-0543, no fixed version), found by the dependency audit of the foundation. No code uses it yet.

## Decision

`chrono` leaves the approved list and `time` 0.3 (MIT OR Apache-2.0, 0.3.55 of 2026-08-01) takes its place, without default features and with `std` only. It is one of the two replacements the advisory names, and it is already in the lock file through another crate, so the tree does not grow. `core` depends on `time`, `thiserror` and `unicode-normalization`. The version must be 0.3.47 or later (RUSTSEC-2026-0009).

calamine is used **without** its `dates` feature, which depends on `chrono`; its own `ExcelDateTime::to_ymd_hms_milli` gives the date of a cell.

The replacement was asked for by the orchestrator on 2026-12-27; the approved list changes, so it is reported to the owner.

## Alternatives

- **jiff.** Also maintained and named by the advisory. Its strength is time zones, which the product does not need: the interface formats local time in the browser.
- **No library.** The product needs little (valid calendar dates, months, UTC now), but calendar arithmetic of our own is code to test and maintain for no gain.

## Consequences

- SP-002 replaces the line in `backend/core/Cargo.toml` before the first use. After SP-002 no code of ours and no dependency of the executable uses `chrono`. *(Corrected on 2026-12-27, see "Amendments".)*
- [[0008-technology-stack]] names chrono in one row; this record supersedes that name.

## Amendments

**2026-12-27 — review of cycle 02.** This record said that `chrono` must not be in `backend/Cargo.lock` after SP-002. That cannot be met: `axum-test`, an approved development dependency, brings it through `expect-json`. It is compiled only for the tests and is not in the executable; the audit goes on naming it as unmaintained, which is a warning and not a failure. What must hold: `cargo tree --manifest-path backend/Cargo.toml -e normal -i chrono` finds nothing. Replacing `axum-test` for this was weighed and refused: it is how every business test calls the API.
