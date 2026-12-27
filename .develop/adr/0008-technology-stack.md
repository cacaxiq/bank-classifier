---
id: "0008"
title: Technology stack
status: accepted
date: 2026-12-26
revised: 2026-12-26
author: architect
---

# 0008 Technology stack

**State of this record.** Front end: decided by the user (OQ-2). Back end: **decided by the user on 2026-12-26 (OQ-1): Rust** — variant `rust`. The variant `python` described below is the alternative not chosen and is kept as the record of the comparison.

## Context

`stack` and `tools` in `config.yml` are empty; there is no preferences file and no organization policy. The architect chooses from the requirements and, where they do not clearly favour one option, takes the candidates to the user. In the first round the back-end candidates were Python, TypeScript on Node.js and .NET, with Python recommended. The user then asked whether Rust could be an option and asked for the evaluation to be redone with Rust as a full candidate.

Requirements that weigh on the choice:

- reading **untrusted** `.xlsx` and `.xls` without executing or evaluating anything (SR-5, [[S-002-excel-import-and-remembered-mapping]] AC-9);
- Windows-1252 text, exact money, an embedded store ([[0003-embedded-relational-store-money-in-cents]]);
- a loopback process that serves the API and the built interface ([[0001-local-web-application-on-loopback]]);
- runs on the person's computer with as little to install as possible; the only persona is not technical ([[prd]] §2);
- must not block later publication;
- small project, built test-first with business tests, by a team of agents: cost and speed of building count;
- a dependency chain that can be audited;
- what is on the build machine (checked 2026-12-26): cargo and rustc 1.100.1 with clippy and rustfmt, a C compiler, Python 3.13, uv, Node.js 22, pnpm. No .NET SDK.

Facts checked on 2026-12-26 (crates.io and PyPI registries; calamine's published source):

- calamine 0.41.0, MIT, released 2026-12-24, about 25.6 million downloads; reads `.xlsx` and `.xls`; no `unsafe` in its source; resolves only standard XML entities and character references; the release notes name hardening against malformed files as the theme. It is a 0.x library and removes API between releases.
- axum 0.8.9 (MIT), tokio 1.55.0 (MIT), rusqlite 0.44.0 (MIT, `bundled` compiles SQLite in), csv 1.4.0 (Unlicense OR MIT), encoding_rs 0.8.44 ((Apache-2.0 OR MIT) AND BSD-3-Clause), utoipa 6.0.0 (MIT OR Apache-2.0, emits OpenAPI 3.1.0), cargo-deny 0.22.3, cargo-llvm-cov 0.9.4. Full list with licences: [[architecture]] §9.3.
- openpyxl 3.1.5 was released 2024-06-28, xlrd 2.0.2 on 2025-06-14, defusedxml 0.7.1 on 2021-03-08; fastapi 0.168.5, uvicorn 0.58.0 and pydantic 2.14.4 are current.
- Resolved without building: the Rust runtime dependencies bring 122 packages on Linux; the Python ones 19.
- Not reachable from this machine, so **not** checked: the RustSec and OSV advisory databases, docs.rs.

## Decision

**Decided — both variants**

| Layer | Choice |
|---|---|
| Front end (user, OQ-2) | TypeScript, React, React Router, Vite; no state, chart, i18n or CSS library |
| Front-end tests | Vitest + Testing Library; Playwright + axe-core |
| Front-end quality | ESLint with typescript-eslint and jsx-a11y; `pnpm audit`; gitleaks |
| Store | SQLite |
| Other | Charts as SVG drawn from the table's data; the product's own money and date formatter (the built-in pt-PT number format does not group four-digit amounts, so it cannot produce `1 234,56 €`) |

**Proposed — back end, variant `rust` (recommended)**

| Layer | Choice |
|---|---|
| Back end | Rust stable; axum on tokio; serde |
| Store driver | rusqlite with SQLite compiled in; plain SQL migrations embedded |
| Readers | calamine (`.xlsx` and `.xls`, values only), csv, encoding_rs |
| Structure | Two crates: `core` (domain and application; chrono and thiserror only) and `app` (adapters, composition root, the executable). Synchronous ports; use cases run on a blocking thread |
| Tests and quality | `cargo test`, axum-test, cargo-llvm-cov; clippy, rustfmt; cargo-deny; utoipa for the contract test |
| Deployable | One executable with the interface, migrations and starting data inside |

**Proposed — back end, variant `python`**

| Layer | Choice |
|---|---|
| Back end | Python 3.13, FastAPI, uvicorn, pydantic; the standard library's `sqlite3`, `decimal`, `csv` and codecs |
| Readers | openpyxl (`.xlsx`, read-only, values only) with defusedxml; xlrd (`.xls`) |
| Tests and quality | pytest + pytest-cov, httpx; ruff, mypy; pip-audit |
| Package manager | uv |
| Deployable | The package and the built interface, run by the Python runtime |

**Recommendation: `rust`, with moderate confidence (about 60 to 40 over `python`).**

1. The main untrusted-input path gets one actively hardened, memory-safe library for both Excel formats, instead of three slow-moving ones.
2. The normal build output is one file a non-technical person can run with nothing installed. This is the advantage .NET had in the first round, without its obstacle (the SDK is absent; the Rust toolchain is present).
3. The compiler enforces the dependency rule (separate `core` crate) and the value objects (`Money`, kinds, sources), which fits "exact to the cent".

What it costs: more code and a compile step in every test cycle — estimated, not measured, at 30–60% more agent time and tokens on the back-end tasks (15–30% of the project); 122 packages against 19; 0.x libraries whose APIs move; one executable per operating system, each built on that system.

`python` is the right choice if the lowest cost and the shortest time for this first project come first and running from a terminal is acceptable.

## Alternatives

**Back end**

- **TypeScript on Node.js with Fastify.** One language and one toolchain for everything. Not recommended because the only Node library that reads `.xls`, SheetJS (`xlsx`), is at 0.18.5 on the public registry, a version with published vulnerabilities when reading crafted files; the corrected versions are distributed only from the vendor's site, outside the registry and outside `audit` (checked in the first round). That is the product's main untrusted-input path.
- **.NET (ASP.NET Core) with ExcelDataReader and Microsoft.Data.Sqlite.** One library for both Excel formats; ships as a single self-contained executable. Technically sound. Not recommended because the SDK is not on the build machine, and Rust now gives the same single-file result with a toolchain that is.
- Within Rust: **actix-web** instead of axum (no advantage here; axum is maintained within the tokio project); **sqlx** instead of rusqlite (asynchronous and compile-time-checked queries, but more machinery than one local user needs); **rust_decimal** for money (not needed: amounts go from text to integer cents in one tested function); **tower-http**, **tracing**, **directories**, **async-trait** (each replaceable by a few lines of own code — left out to keep the list short).

**Front end** (closed by the user's decision)

- **Svelte.** Less code, smaller output; smaller ecosystem of accessible patterns and fewer references.
- **Pages rendered by the back end.** One toolchain fewer; weaker for the mapping and correction interactions and for building front and back in parallel against a contract.

## Consequences

- Two languages in the repository in either variant; the contract (`contracts/openapi.yaml`) and generated types keep them in step.
- The domain and application layers import none of the edge libraries, so changing the HTTP framework, the readers or React touches adapters only. In the `rust` variant the build enforces this.
- Variant `rust`: the foundation adds the `llvm-tools` component, cargo-llvm-cov and cargo-deny; a parser crash on a hostile file must be contained (blocking thread, error `file_not_readable`), with a business test; `.xls` test files are small invented binaries kept in the repository; the cost estimate is checked at the end of SP-001 and the question returns to the user if it was exceeded by much.
- Variant `python`: to run the product, uv and Node.js must be present; a packaged executable is a later, separate step; the dependency rule is kept by lint and review.
- Whichever is chosen, [[architecture]] sections 1–5, 7 and 8 and ADRs 0001–0007 and 0009 stand; section 10.1 lists every line that differs.
