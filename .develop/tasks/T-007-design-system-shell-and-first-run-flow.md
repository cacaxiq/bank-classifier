---
id: T-007
title: Design system, shell and first-run flow
spec: SP-002
story: S-001
owner: dev-ux
status: done
depends_on: []
date: 2026-12-26
---

# T-007 Design system, shell and first-run flow

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Write `.develop/ux/design-system.md`: tokens by role, type and spacing scales, the shell (product name, navigation, main region, skip link), base components with every state (button, text field with label, hint and error, select, table with caption, message, confirmation dialog), focus style, the number, date and month formats of SP-002 Behavior 9.
- Define the first-run flow and the home screen with accounts (Behavior 10) and the copy in pt-PT (Portugal, not Brazil): screen texts, the reusable error messages, the generic failure message.
- State the navigation order for the screens the later specs add (Movimentos, Importar, Grupos, Relatório, Evolução, Categorias, Regras, Contas, Histórico, Definições) so each spec only switches its entry on.

## Contracts and boundaries

- Creates: `.develop/ux/design-system.md` (tokens, components, copy). Implemented by T-008.
- No dependency may be added (no CSS framework, no component library — [[architecture]] §9.1).

## Acceptance criteria covered

S-001/AC-1 (wording and flow).

## Required tests

- Contrast of every text and control pair checked against AA and listed.
- Keyboard order of the first-run flow written out.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**Done (2026-12-27).** Direction "Azulejo", chosen among three in autonomous mode; the other two and how to change it are in [[design-system]]. Flows, keyboard order and copy in [[flows]]. By the orchestrator's brief the tokens and base components are also in code, with a dark theme and 320 px, which this task and SP-002 did not ask for.

**Files.** `.develop/ux/design-system.md`, `.develop/ux/flows.md`; `web/src/styles/` and `web/src/styles.css`; `web/src/components/`; `web/src/assets/fonts/` (two fonts, OFL 1.1); new texts in `web/src/messages/pt-PT.ts`; `web/gallery/` (development only, not in the build); `web/package.json` and lock (`@types/react`, `@types/react-dom`, approved as C19 and C20; `web/src/react.d.ts` removed); `web/tsconfig.json`, `web/eslint.config.js` (test files may hold invented texts), `web/vite.config.ts` (`css: true` for tests).

**Commands and results.**
- `pnpm --dir web test --coverage`: 153 passed (133 new); lines above the limit of 80%.
- `pnpm --dir web lint`: clean. `pnpm --dir web exec tsc --noEmit`: clean.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test`: 8 passed — axe with no violation on every component, dialog and composition, light and dark, 1280 and 320 px; keyboard order; focus of dialogs; local fonts; no outside request. Repeated four times: 32 passed.
- The production build served with the product's content security policy: no violation. With the fonts added and no `font-src`: refused, see below.

**Not verified** — Firefox and WebKit (not on this computer); the interface inside the release executable and `pnpm e2e`, because the back end was being changed at the same time; a real screen reader; `pnpm typecheck` stops at `api:check` until the types follow the contract that is being changed.

**Skipped or deviated**
- The product shows the system typeface for now. The content security policy in `backend/app/src/platform/http.rs` has no `font-src`, so the browser refuses even local fonts. Once it has `font-src 'self'`, add `@import './styles/fonts.css';` to `web/src/styles.css`.
- `gallery:test` is not part of `verify.test` in `config.yml`: that file is outside this task.
- Wording added for a name over 80 characters: SP-002 gives none.
- The screens in the gallery are compositions with invented data; T-008 builds the real ones.

**Only the user can do** — none.
