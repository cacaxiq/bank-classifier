---
id: T-083
title: Incomplete months on the report screens
spec: SP-020
story:
owner: dev-frontend
status: in-review         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-27
---

# T-083 Incomplete months on the report screens

Spec: [[SP-020-months-that-look-complete]]

## What to do

SP-020 Behavior 4 to 7. The sentence about an account behind is one component, used by "Evolução" and "Relatório".

## Contracts and boundaries

- Consumes `accounts_behind`; starts on the contract, with invented answers, and needs T-082 only for the end-to-end tests. The rule of Behavior 1 and 2 is not repeated in the interface: it draws from `in_doubt_from`.
- Works in `screens/evolution`, `EvolutionScreen`, `screens/report`, one new component, `screens/import/Confirmation.tsx`, and its own lines of `messages.evolution`, `messages.report`, `messages.import`, `components.css` and the gallery. `MonthColumns` keeps its properties.
- The tests of SP-013 that hold the sentence that goes away, or "Mês incompleto", change to the new text and prove the same. No other test is changed.
- The same dev-frontend goes on to T-036.

## Acceptance criteria covered

SP-020/TC-1, TC-3 to TC-9 (as seen).

## Required tests

- Unit: the marks of each month from the answer; the options of "De" and "Até"; when the coincidence is said.
- UI: TC-1 and TC-5 to TC-9 — three engines. Accessibility as in the spec.
- Seen by the dev at 320 px, with a category followed and an account behind: at most two sentences about what is missing before the chart.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-frontend.** SP-020 Behavior 4 to 7.

- `screens/AccountsBehind.tsx`: the one sentence, with "Importar ficheiro" (that account chosen) and the detail, for both screens; each gives its own text. The detail is left out for the only checking account **with movements**, as in T-082.
- `screens/evolution/partial.ts`: what is missing in each month, drawn from `in_doubt_from`; the rule is not repeated. A month knows two things apart: movements of every kind missing (everything can be higher), or purchases of a card (only what was spent).
- `range.ts`: "De" and "Até" always have the two months in use. `Confirmation.tsx`: coincidence only for one or two rows. "Os movimentos vão…" and its two variants are gone.
- Seen at 320 px with a category followed and an account behind: two sentences before the chart, how much has no category and which account stopped. To keep it so, the note about older card bills goes to the panel of all the months in that case; without an account behind it stays where it was.
- A card in the first month of all the data has its note only when it begins on day 8 or later: before it there is nothing to compare with.
- "Another card has movements in that month" is told from its first and last movement: the interface does not know of a gap in the middle, which this spec leaves out.
- `schema.gen.ts` generated again; three samples in the gallery, and `rowsOf` can stop the card.

**New texts** (`messages.evolution`, `messages.report`): those of the spec, word for word, and one that is only heard: the button is "Importar ficheiro para «conta»", because there can be one for each account.

**Tests changed.** Of SP-013, as the task says: `EvolutionScreen.test.tsx`, `reports.spec.ts`, `year.spec.ts` (the sentence that went away is now looked for beside the month). `partial.test.ts` follows the new shape. Also `ImportScreen.test.tsx`, SP-019/TC-2: its case of 6 rows had the sentence of coincidence that Behavior 7 takes away.

**Results** (own copy of the tree with the back end of T-082 and T-035, own target folder, Chromium only): `e2e/incomplete-months.spec.ts` 3 passed (TC-1, TC-5, TC-6 and TC-7 in one story; TC-8; TC-9), and 3 of 3 when repeated; the whole suites are in the notes of T-036, which ran them last. The three SP-020 tests cover axe in both themes at 1280 and 320 px with the marks, with a category followed and in "Relatório", and the detail by keyboard.

**Afterwards:** an account counts for the detail when it has `last_movement_date`, so an empty second one promises nothing (seen to fail first).

**Evidence** in `.develop/cycles/09/evidence/`, from the gallery with invented data: `evolution-card-stopped-1280-light.png`, `evolution-card-stopped-category-320-dark.png`.

**For the architect.** SP-020/TC-9 says "given 2 of 28, Then it does [speak of coincidence]". The program never tells 2 of 28: with one or two rows it tells only when they are more than half of the file (SP-019 Behavior 1). The end-to-end test uses 2 of 3; the unit test has 2 of 28.

- **Not verified:** Firefox and WebKit (not installed here), Windows and macOS; a real screen reader; real files.
- **Skipped or deviated:** TC-9 as said above; the note about older card bills changes panel when an account is behind; a category with a total of zero in a marked month has nothing to draw, so only the note says that it may be incomplete (`MonthColumns` keeps its properties).
- **Only the user can do:** none.

### After QA of cycle 09 (findings 2 and 3)

- The sentence says "podem faltar". The detail, now for every account, is "E se não faltar nada?": import its newest file again. It also says the limit of the rule: an account more than five weeks behind is not settled by that. Two notes became statements about what is here: "sem compras de outro cartão", "sem movimentos de uma conta à ordem".
- `partial.ts` no longer works out where a card begins: it draws `months_before_card`. A card that takes the place of another has no mark, note, line or sentence (unit, screen, gallery sample `evolution-replaced-card`, and end to end with the old card 159 days back).
- **Open, for the architect:** between about 35 and 90 days after its last movement the *replaced* card is still told as behind, and the months after it are marked with "sem compras de outro cartão", although the new card is there and every bill has its other side. Seen end to end at 46 days. The rule is in `accounts_behind.rs`.
- Not tested end to end: that a new import settles it, because every import of a test is of the same day.
