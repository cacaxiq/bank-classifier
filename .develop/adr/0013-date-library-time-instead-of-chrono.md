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

- SP-002 replaces the line in `backend/core/Cargo.toml` before the first use. After SP-002, `chrono` must not be in `backend/Cargo.lock`; the audit warning disappears with it.
- [[0008-technology-stack]] names chrono in one row; this record supersedes that name.
