---
id: design-system
title: Design system — "Azulejo"
status: in-review
date: 2026-12-27
---

# Design system

Standard used: `design-baseline` (neither Impeccable nor UI UX Pro Max is installed); chart colours checked with the data visualisation validator available to the author. Flows and copy: [[flows]]. Code: `web/src/styles` and `web/src/components`. See it all with `pnpm --dir web gallery`.

## Direction

**Chosen: Azulejo.** Modern Portuguese tile: cobalt, night blue and glaze white, one ochre accent, and a wall of geometric tiles that appears where there is little to read — first run, empty states, the highlighted balance. Around it everything is quiet: white panels on a cool ground, one action colour, large tabular figures. It serves this product because it belongs to where Marta lives, blue is read as calm and trust in matters of money, and the ornament sits outside the data, so tables stay plain and fast to read.

| Considered | Idea | Why not |
|---|---|---|
| **Talão** | The bank slip: warm paper, ruled lines, serif headings, amounts in a monospaced face | Pleasant for a report, tiring for a list of 50 movements; looks like the past, and the owner asked for something modern; no natural dark theme |
| **Painel noturno** | Dark first, glowing gradients, a chart in every card, like a trading application | Impressive in a picture, anxious in use: it suggests constant watching, while Marta looks once a month; hard to tell from any other finance template |

**To change it later.** Colours, type and radii live only in `web/src/styles/tokens.css`; the ornament only in `web/src/components/Azulejo.tsx` and `Brand.tsx`. Another direction changes those three files and `fonts.css`, not the screens.

## Theme

The theme follows the computer, through `light-dark()`. There is no switch in the interface: the product keeps nothing in the browser between runs (SP-002 Behavior 1d), so a choice would be forgotten at each start. SP-002 Behavior 8 asked for a light theme; the dark one was added on the orchestrator's instruction. `data-theme` on the root element forces a theme, for the gallery only.

## Tokens

Components use roles, never values; a test fails on a raw colour outside `tokens.css`.

| Role | Use |
|---|---|
| `background`, `surface`, `surface-sunken`, `surface-hover` | Page; panels and fields; disabled fields and row under the pointer; quiet hover |
| `border`, `border-control` | Lines between rows; the boundary of something one can operate (3:1) |
| `text`, `text-muted` | Everything read; labels of figures, hints, column headers |
| `primary` with `-hover`, `-active`, `on-primary`; `primary-soft`, `on-primary-soft` | The one main action and links; the current navigation entry and information messages |
| `money-in`, `money-out` with `-soft` | Amounts. Money out is the colour of text, not red: spending is not an error |
| `success`, `warning`, `danger` with `-soft`; `danger-hover`, `on-danger` | Messages, field errors, destructive buttons |
| `focus` | 2 px ring, 2 px away; ochre in the dark theme |
| `hero`, `on-hero`, `on-hero-muted` | The one featured figure |
| `tile-*` | Ornament only; never carries information |
| `chart-1` to `chart-3`, `chart-grid` | Chart marks in this order: money out, money in, difference. Always with text labels: in the dark theme 2 and 3 are close for a person with tritanopia |

- **Type.** Bricolage Grotesque for headings and headline figures, Hanken Grotesk for the rest; 12, 14, 16, 18, 20, 24, 30, 36 px and one fluid size for the featured figure; weights 400 and 600; line height 1.5, headings 1.2; reading text up to 38 rem. Both fonts are local files under the SIL Open Font License 1.1, recorded in `web/src/assets/fonts/README.md`.
- **Space.** 4, 8, 12, 16, 24, 32, 48, 64 px.
- **Radius.** Control 10 px, panel 20 px, full.
- **Elevation.** Two levels: raised (panels) and overlay (dialogs).
- **Motion.** 150 ms for a press, 220 ms to enter; only `opacity` and `transform`. With reduced motion nothing moves.
- **Breakpoints.** 640 px (gutters), 832 px (welcome in two columns), 1024 px (navigation at the side). Tables and figures answer to the width of their own place, not of the window. Everything works at 320 px, below the 768 px SP-002 asks for.

### Contrast

WCAG 2.2 ratios, rounded down, in the order of the grounds. `web/src/styles/tokens.test.ts` checks every pair in both themes.

| Foreground | On | Needed | Light | Dark |
|---|---|---|---|---|
| `text` | `background`, `surface`, `surface-sunken`, `surface-hover`, `primary-soft`, `success-soft`, `warning-soft`, `danger-soft` | 4.5 | 14.9 · 16.6 · 15.6 · 14.1 · 13.9 · 14.7 · 15.0 · 14.5 | 16.1 · 14.4 · 15.3 · 12.3 · 11.1 · 12.3 · 11.9 · 13.2 |
| `text-muted` | `background`, `surface`, `surface-sunken`, `surface-hover` | 4.5 | 6.0 · 6.7 · 6.3 · 5.7 | 9.0 · 8.0 · 8.5 · 6.8 |
| `primary` | `background`, `surface`, `surface-sunken`, `surface-hover` | 4.5 | 6.7 · 7.5 · 7.0 · 6.3 | 9.4 · 8.4 · 8.9 · 7.2 |
| `primary-hover` | `background`, `surface`, `surface-sunken`, `surface-hover` | 4.5 | 8.9 · 9.9 · 9.3 · 8.4 | 11.6 · 10.4 · 11.0 · 8.9 |
| `money-in` | `background`, `surface`, `surface-sunken` | 4.5 | 5.9 · 6.6 · 6.2 | 10.3 · 9.1 · 9.7 |
| `money-out` | `background`, `surface`, `surface-sunken` | 4.5 | 14.9 · 16.6 · 15.6 | 16.1 · 14.4 · 15.3 |
| `danger` | `background`, `surface`, `danger-soft` | 4.5 | 5.8 · 6.5 · 5.7 | 10.1 · 9.0 · 8.2 |
| `on-primary` | `primary`, `primary-hover`, `primary-active` | 4.5 | 7.5 · 9.9 · 12.3 | 8.8 · 10.9 · 12.8 |
| `on-danger` | `danger`, `danger-hover` | 4.5 | 6.5 · 8.9 | 9.1 · 11.1 |
| `on-primary-soft` | `primary-soft` | 4.5 | 7.6 | 8.7 |
| `on-hero` | `hero` | 4.5 | 11.4 | 12.1 |
| `on-hero-muted` | `hero` | 4.5 | 7.9 | 8.4 |
| `border-control` | `background`, `surface`, `surface-sunken` | 3 | 3.4 · 3.8 · 3.5 | 5.0 · 4.4 · 4.7 |
| `focus` | `background`, `surface`, `surface-sunken`, `surface-hover`, `primary-soft`, `success-soft`, `warning-soft`, `danger-soft` | 3 | 6.7 · 7.5 · 7.0 · 6.3 · 6.2 · 6.6 · 6.8 · 6.5 | 12.2 · 10.9 · 11.6 · 9.3 · 8.4 · 9.3 · 9.0 · 10.0 |
| `success` | `success-soft`, `surface` | 3 | 5.9 · 6.6 | 7.8 · 9.1 |
| `warning` | `warning-soft`, `surface` | 3 | 6.4 · 7.0 | 9.0 · 10.9 |
| `money-in` | `money-in-soft` | 3 | 5.7 | 7.0 |
| `text` | `money-out-soft` | 3 | 14.1 | 10.9 |
| `text-muted` | `money-out-soft` | 3 | 5.7 | 6.0 |
| `chart-1` | `surface` | 3 | 7.5 | 5.5 |
| `chart-2` | `surface` | 3 | 4.3 | 5.3 |
| `chart-3` | `surface` | 3 | 3.5 | 5.6 |

`border` only separates rows and `tile-*` only decorates, so neither has a minimum. Disabled controls are exempt.

## Money, dates, months

Formatted only by `web/src/format` (T-008), as SP-002 Behavior 9: `1 234,56 €`, `-1 234,56 €`, `05/03/2026`, `março de 2026`. In the interface:

- figures are tabular and aligned on the right, under a header aligned the same way; they never wrap;
- direction is told by the minus sign, by an arrow (in ↙, out ↗) and by a word for a screen reader; colour comes on top;
- a positive amount has no plus sign, except in a difference between months (SP-013);
- totals of spending are written as positive amounts under the label "Despesas".

## Shell

`Shell` has the skip link, the name (link to the start), the navigation and the main region; `Page` has the only first-level heading, an optional line under it, the main action, and the title of the tab ("Contas · Classificador Bancário"). From 1024 px the navigation is a column on the left; below, a "Menu" button opens it in place. A change of screen closes the menu and moves the focus to the main region. The entry of the screen already shown closes the menu too, and starts a finished task again ("Importar" with a result).

**Navigation order**, in `web/src/components/navigation.ts`. The spec that delivers a screen sets its `ready` to true and changes nothing else; a group without entries is not shown, and without any entry there is no navigation.

| Group | Entries |
|---|---|
| Dia a dia | Movimentos, Importar, Grupos |
| Análise | Relatório, Evolução |
| Organização | Categorias, Regras, Contas, Histórico, Definições |

## Components

Hover, focus and pressed exist for everything that can be operated.

| Component | Variants and states | Rules |
|---|---|---|
| `Button`, `ButtonLink`, `IconButton` | primary, secondary, quiet, danger; with icon; busy; waiting; disabled | A verb and its object. One primary per screen. Busy keeps the focus and ignores a second press. A link that looks like a button goes somewhere; a button does something |
| `TextField`, `SelectField` | empty, filled, hint, error, disabled | Label above, hint under it, error below the field with what to do. The error is announced and linked |
| `FileField` | empty, chosen, error, disabled | The browser's own input, invisible over a box that says the name and the size in pt-PT; the whole box can be pressed. The name breaks, never cut. Its own reading of what is chosen is replaced by the description, which has the name and the size |
| `CheckboxField` | off, on, disabled | One thing to confirm. The box and its label are pressed as one, 44 px high. What it confirms is said right before it and read with it (`describedBy`). In a `confirmation`, the warning and the box share one ground; the warning says when not to go on, and then when it is right to confirm |
| `Table` | rows, loading, refreshing, empty; a column with a `tag`, a `hint`, a field (`align="control"`) or the buttons of the row (`align="actions"`); a row with a note; `narrow="stack"`, `"brief"`, `"keep"` or `"scroll"` | Always a caption, hidden only when a heading says the same. One `rowHeader` column. `stack` makes each row a block in a narrow place and keeps the table's meaning; `brief` does the same without labels, for values that explain themselves (date and amount, description, category), and makes a long list half as tall; `keep` is for two short columns; `scroll` is for the raw file, with cells of class `raw`: at most two lines, the whole text for a screen reader. `tag` marks the whole column in use and says what for. `rowNote` puts a reason, with the warning icon, in place of the cells. `hint` says under a header what the column means. The buttons of a row are quiet; the one that takes away is the last, in the colour of labels, and turns to *danger* only under the pointer. *Refreshing* keeps the old rows, faded only if the answer takes over 200 ms |
| `ChoiceField` | off, on, disabled; with a hint | One of a few options, all in sight; more than four belong in a select. The browser's own radio buttons in a group with a name: one stop of the keyboard, the arrows choose. The one chosen has the dot, a ground and strong text. Below 480 px the dot goes above the text, so that they stay in one row |
| `CategoryPick` | with a category, none (`none` says what to do), waiting for Enter, saving | The select of a category in a row, for a movement and for a group. A choice in the open list counts at once; with the list closed, letters and arrows only choose, and it waits for Enter or for leaving the field |
| `CategorySelect` (`screens/transactions`) | uncategorised, with a category, set by hand, waiting for Enter, saving | The category of a row, changed there. What has none has the boundary of a field, so what is left to do is seen at a glance; the others show it under the pointer. Named "Categoria de «descrição»". A choice in the open list is saved at once; with the list closed, letters and arrows only choose, and "Prima Enter para guardar" says so: Enter or leaving the field saves, Escape goes back. "Definida manualmente" is under it, with its icon, and "Criar regra", which offers the rule again: small, 24 px high, underlined. Neither is there on a movement without a category |
| `RuleDialog`, `RulePreviewBlock`, `RuleCreatedMessage` (`screens/rules`) | preview: ready, on its way, text too short, failed; message: nothing held back (*success*), something held back (*warning*) | The dialog starts at the end of the text; Enter creates, Escape declines. The movement just corrected is above the text. In the preview the number that changes is the largest text, then up to five descriptions of those that change, with how many when more than one, and "E mais N."; what an older rule keeps is apart, under a line. A description takes two lines at most (`clamped`); the whole is there for a screen reader and under the pointer. A rule that changes nothing now says that it is saved, never "0 movimentos" The old numbers stay until the new ones arrive |
| `RuleFormDialog`, `RuleEditor`, `RuleSavedMessage` (`screens/rules`) | new, changed; the states of the preview | One form for the rule offered, a new one and one that changes: text, direction, category when it is not settled, preview. For a rule that exists the preview says how many *stay* with it and how many leave it, as the application counts them. The numbers of a new rule wait for typing to stop, and before a category is chosen they say "a categoria que escolher" |
| `CategoriesPanel`, `RenameForm` (`screens/categories`) | rows of a kind, none, loading; a name being written, refused, saving; a mark being saved | One `Panel` and one table for each kind, with the name, the number and the buttons in the same places. The number is the link to the movements. "Compromisso fixo" is only the box where the header is in sight, 44 px to press; it is saved when pressed, shows the new state at once and goes back if it was not saved. The name is written in its row, already selected: Enter saves, Escape gives up, "Cancelar" and "Guardar" take the place of the buttons. Below 50 rem each row is a block, because three buttons leave no room for columns: name; kind and number; mark; buttons. "Por categorizar" has one button, and why under its kind |
| `CategoryDialog`, `KindDialog`, `CategoryDeletion` (`screens/categories`) | new, name refused, failed; kind not chosen, counting, counted, not counted; what goes, receiver gone, failed | A question about a category reads its numbers when it opens and does nothing until they are there. *Kind:* first the choice, none chosen, then what it changes; "Mudar tipo" is primary, because it can be changed back. The focus follows the row to its new table. *Deletion:* how many move and how many rules go; where to, with what that changes in the totals; the rules, in a frame of their own when they are more than five, cut in the middle of a line to show that there are more; how to keep one. When there is nothing to move the select is not there |
| `LeftByHand` (`screens/rules`) | one, many, "Mais N" after the movement corrected | In the message of a rule changed, deleted or undone: how many movements chosen by hand stay, the way to them right after, then up to five names. The message is then a *warning* |
| `choice-long` | — | Around a `ChoiceField` whose options do not fit side by side in a phone: one under the other |
| `RulesPanel` (`screens/rules`) | all, limited, nothing found, none of her own, loading, refreshing | "Procurar", "Categoria" and "Só as que criei (N)" above the table; beside the heading how many are shown, announced. The position is the one in the whole list, whatever limits it. What she created has the mark "Criada por si". In a narrow place each rule is: position, direction and number; text; category; buttons |
| `ImportsPanel` (`screens/history`) | pages, empty, loading, refreshing | The name of the file has the most room. In a narrow place the three numbers are side by side |
| `watchPresses` (`components/presses.ts`, in `Shell`) | — | For every screen. What is clicked has the focus in Safari too, which does not give it. The second click of a double click does nothing when something else is there by then, or the same button with another name |
| `badge` | — | One or two words that mark a row; never the only place where something is said |
| `restOnHeading` (`components/focus.ts`) | — | See "Working through a list" |
| `FilledText` | — | A text of the catalogue with elements in its places, for what goes inside `<bdi>` |
| `Message` | info, success, warning, danger; with title; with an action; closable | Icon and spoken kind. *danger* interrupts, the others wait. About a rule it names it, «texto» → Categoria; once another correction came after it, it says only "Regra criada antes". An action ("Anular regra", "Devolver o movimento") is beside the title, before the text, so that it is in sight when the text is long. Never disappears by itself. About something done in a long list it goes in `notice`, above the list, which stays in sight while she scrolls and takes at most 40% of the height |
| `Dialog`, `ConfirmDialog` | idle, busy, failed | Render only while open. Escape closes, a click outside does not. The confirmation starts on "Cancelar", so that Enter twice changes nothing. Its title asks with the name of the thing; the first line (`consequence`) is the number that goes, larger; then what stays and what is lost, and that it is final. A number that can have changed is read when the question opens; until it is there the danger button is `waiting`: it takes the focus and does nothing. A question taller than the window starts at its title. The buttons stay in reach at the bottom when the dialog is taller than the window; below 480 px they share one line while they fit |
| `Amount` | in, out; `named` | Receives text already formatted. `named` puts the word "Saída" or "Entrada" in sight, where the sign is what she has to check: "Como vai ser lido" |
| `Category` | spending ●, income ■, internal transfer ◇, uncategorised (dashed circle, italic) | The shape tells the kind, the text the name. With `to`, the name is a link to its movements |
| `CategoryTotals` | spending, income; loading, empty | The totals of one side as a table, largest first, each with a bar. All bars of a side start at the same line and have one colour (`chart-1` money out, `chart-2` money in): the length compares, and name, share and total are always written. No pie and no colour for each category. What is uncategorised has an open bar, as its mark. The smallest total is still seen, and is no longer than it needs to be. A total below zero has no bar; a side of zero, or where more was given back than spent, has no shares. Over 30 rem name, bar and share are one line, below it the bar goes under the name. Each name is a link to its movements, in the colour of text with a quiet line, so that twelve links do not turn the table blue |
| `CategoryTotals`, other uses | without shares; places (`headers.count`) | Fixed commitments: no share, because they are not the whole. Places: the name the bank gives, a column with the number of movements, and no mark; in a narrow place the number goes under the bar, with its unit. All the rows share one grid, so that the bars have one line and one scale whatever the amounts |
| `MonthColumns` | two columns and a strip; one column; scrolling; one month; all at zero | See "Charts by month" |
| `MissingPurchases` | sure of the card, not sure | One sentence in sight: how many payments, how much, from before when, and that purchases are missing. The reason and what to do are behind "Porquê?" |
| `AccountsBehind` (`screens`) | card, checking account; the only checking account, with a detail of its own; several; with a bill that proves it | An account whose statement stops before the others: one sentence with its name and the day, that says what *may* be missing, "Importar ficheiro" with it already chosen, and what to do when nothing is missing, one press away. In the colour of text and without a ground: something to do, not an alarm. The same in "Evolução" and "Relatório", each with its sentence. When a bill proves that a statement is missing, one more sentence gives its date, and the detail names the only thing that ends the warning |
| `NoValue` | — | "—" in place of a figure that cannot be calculated; a screen reader hears "sem valor" |
| `Announced` (`screens`) | — | Says what a report shows now, after each change and never at the opening |
| `Pages` | first, middle, last | "Anterior", "Página 2 de 13", "Seguinte"; not shown when one page has it all. The pages are counted from the place shown, which can be any (SP-018). The old rows stay until the new ones arrive; then the focus goes to the heading of the list |
| `Failure` | — | Something could not be read: the message *danger* and "Tentar de novo". Beside what failed; what was already read stays |
| `Figures` | plain, in, out, featured | Inside a `Panel` the plain ones are sunken blocks without a shadow. At most one featured, with the dates it covers as its note. The word "Saldo" is kept for the balance of the bank. The value can be a link, for the drill-down of the report |
| `Panel`, `EmptyState` | with heading and actions; `EmptyState` with a title | Group with space first, with a panel second. The title of an empty state is for good news, or when a second sentence says why to act |
| `LimitedTo` (`filter`), `order`, `tools` | a category; behind a figure of the report; group gone | `filter`: the block at the top of a list that is limited: to what, "Total destes movimentos", and the ways out. Behind a figure the limits are said piece by piece, "março de 2026 · Supermercado · Cartão", the total has the sense of the figure (what was spent is positive), "Voltar ao relatório" comes first when it is one month, and "Resumo" is not on the screen. A group is called by the first movement of its list, and keeps that name while she works on it. `order`: the select of the order, label beside it from 640 px. `tools`: the fields that limit a list |
| `Step` (`screens/import`) | — | A numbered `Panel` that takes the focus on its heading when it appears and starts at the top of the window. Its actions (`step__actions`) stay in reach at the bottom of the window while the step is taller, except in a window lower than 480 px |
| `HeaderRow` (`screens/import`) | closed, open; reading, chosen, refused; no other line | Behind "O cabeçalho não está certo?", in quiet letters: who has a file that was read well goes past it. The lines are radio buttons in one group, one under the other, each with its number in strong text and its cells separated by " · "; the one in use is marked. The list is cut in the middle of a line when there are more, never two lines sharing the room of one. A choice reads the file again: the focus stays on the line, the columns wait, and the new line is said. When it cannot be read, everything is as it was and the reason is beside the list |
| `ColumnsStep` (`screens/import`), amounts | one column; debit and credit; none can be read | How the amounts are comes before the columns, because it decides which are asked. With two columns there is no sign to choose, and the warning about money in speaks of columns that may be swapped. The column of debits alone is refused beside its field, without "Tentar de novo": what solves it is the choice above. What was chosen in one way is there when she comes back to it. When no line can be read, a *warning* takes the place of "Reconhecemos as colunas…", with the most common reason, and the bar of actions says why "Importar" cannot be pressed |
| `LeftOut`, `OtherSheets` (`screens/import`) | some rows, more than 100; one other sheet, several | Before importing, what stays out. How many rows of the whole file, under "Como vai ser lido" and beside "Importar"; which and why are behind "Ver quais e porquê". Which sheet was read and how to bring the others, above the columns. Nothing is there when all is read |
| `fields--2`, `fields--3`, `fields--4` | — | Fields side by side from 832 px: labels, hints, controls and errors in line with each other, whatever each one has |
| `AccountsPanel`, `AccountDialog`, `useAccountForm` (`screens/accounts`) | rows, loading; new, name refused, failed | The mark of an account tells its type by its drawing, a card on the soft ground and a wallet on the sunken one, always beside the word. One form for the first run and for "Contas". While there is no movement, importing is the main action and "Nova conta" is secondary. Each row has "Eliminar conta" |
| `AccountDeletion` (`screens/accounts`) | counting, counted, could not count; busy, failed | The question before an account goes, as every deletion: how many movements, read when it opens. Afterwards the focus is on the main region, with the message on top. The last account leads to the first run, which has the message |
| `LocationPanel`, `DeletionPanel` (`screens/settings`) | loading, failed, readable by others; word missing, ready, busy, failed | See "Deleting everything" |
| `GroupsFilter`, `GroupsPanel` (`screens/groups`) | a month, a range, everything; pages, one group, nothing here, loading, refreshing | See "Grupos" |
| `GroupCategoryPanel`, `GroupMovements`, `GroupRuleDialog` (`screens/groups`) | no category, one, several; gone, without movements in these months | See "Grupos" |
| `AccountFilter` (`screens/transactions`) | all, one, unknown | Above everything it limits: summary and list. The focus stays in it |
| `InternalTransfers` (`screens/transactions`) | card missing, card there, older bills | What is in no total: a dashed boundary, no ground, below the figures that count. The number, the two sides, and *why* in one or two sentences, beside the numbers when there is room. The row of such a movement says "Não contabilizado" under its amount |
| `MissingPurchases` | the card is known; it is not | Card payments whose purchases are not here: how many, how much, and what is incomplete. A paragraph without a block of its own, as a fact and not as a warning; nothing when there are none. The card is named only when the application gives it. The same in "Movimentos", "Relatório" and "Evolução" |
| `RememberedStep`, `ReadingTable`, `MoneyInWarning`, `OtherAccountNote`, `NotRemembered` (`screens/import`) | remembered; read, being read, left out; other account: to confirm, only told | The mapping in words on a sunken ground, then how it is read. Under the rows, how many go out and how many come in, announced when it changes. The sign proposed for a card is on the soft ground with its sentence; without a proposal the box is alone. When the file does not show the sign, a `ChoiceField` with neither side chosen takes the place of the box. A warning names only what is in sight in its step, and the bar of actions says what is still missing **One thing at a time:** when the rows are already in another account, the step has only that warning, its box and "Importar"; ticking the box brings the rest, announced, with the focus still on the box, and clearing it hides nothing. With the columns already in sight the warning comes first and hides nothing. When only a few rows are there it is an *info* message without a box, after what is asked. A sign cleared by another amount column says so beside it, in a region that is always there |
| `failed-imports` (`Shell`) | — | An import that failed after she left it: *danger*, above the content of any screen, in sight while she scrolls, until she closes it |
| `Page`, `Welcome`, `Screen` | — | `Welcome` for the first run, with the wall of tiles beside the text from 832 px, above it below that; from 640 to 831 px it is a frieze of two rows of small tiles, all whole, ended by a cobalt line; `Screen` for what is shown before a session |
| `Azulejo`, `Icon`, `Brand` | wall; strip, as tall as its tiles need; quiet wall for the featured figure | Decorative, hidden from a screen reader. Drawn for this product, so no third-party licence |

## Charts by month

`MonthColumns` ([[0019-charts-are-plain-svg-beside-their-table]]). It receives the months, their values in cents and as text, and the name of the image; it knows nothing of the API. Its table is always right under it, in the same `Panel`.

- **What it answers.** In which months did more go out than came in (the strip goes under its line), and which month was the most expensive (the tallest full column).
- **Marks.** Income is an outline and spending is full, always in this order; the difference goes up or down from its own line. So they are told apart in shades of grey and in the colours of the system. The words of the line above, with the same marks, are the legend.
- **One scale.** Columns and strip have the same length for the same amount, always from zero. Three or four lines at round values. Together they are never taller than 300 px, whatever the amounts. An amount that is not zero is at least 1.5 px.
- **The values of one month**, above: the most recent at first, then the one under the pointer or touched, which has a quiet ground. Each value has its own place, so nothing moves.
- **What is not whole** (`partial`): a month that is not over, or without the purchases of a card, must not look better than it was. The outline of income is cut, the full marks have stripes, and "Pode estar incompleto" is said once, with the same marks. Only what can be higher is drawn so: without the card, what came in is still whole. The reason is beside the month, in the table and above the drawing (`note`): "até 14/03", "desde 03/04", "sem compras do cartão", "cartão até 20/05", "sem movimentos de uma conta à ordem", and "sem movimentos da conta à ordem" for a month in the middle without any.
- **Where something starts** (`since`): a dashed line at its month, with what it is above. "Evolução" has one where a card begins after months that may lack its purchases; one that takes the place of another has none.
- **Months.** "abr", with the year under the first and under each January; when they do not fit, every second, third or sixth counted from January. No text is ever over another.
- **Room.** Each month has at least 16 px; twelve fit in 240 px. More than fit scroll inside the frame, which starts at the most recent and takes the focus. Below 480 px the values of the scale are over their lines, on a ground of their own. All sizes grow with the letter.

## The reports

Both have what they are of above everything (`period`): labels above the fields, or beside them in a narrow window so that the figures come sooner. While something else is on its way the old figures stay, faded if it takes over 200 ms; when it does not come they go, because they are of something else. A place in "Onde gastou mais" is what went out to it: refunds are not taken from it, and the line under the heading says so.

**"Relatório"**, one column, in the order the questions are asked: did I spend more than I earned (the featured figure, then the two it is made of); what is missing in this month, in one quiet block without a visible heading, only when there is something; where did it go (categories, then places); how much of it is fixed; where did it come from. The month is chosen in a list or with "Mês anterior" and "Mês seguinte", which at the ends keep the focus and do nothing. A figure that is a link keeps its size and colour, with a thin line.

**"Evolução"**: the category followed first, when there is one, then all the months; under the first heading an account that stopped before the others, when there is one, and no other sentence about dates: the drawing and the table say them; chart, then table, newest month first. With a category, first how much of the period has no category yet, with the way to it. A list opened here leads back here. A difference has its sign, `+12,00 €`, `-5,50 €`, and no colour: to spend more is not an error.

| | 320 px | Wide |
|---|---|---|
| Report | Figures one under the other; bars under the names; the number of movements under the bar | Featured figure beside the other two; name, bar, share and total in one line |
| Evolution | The values of the month in three lines; each month of the table is a block | The values of the month in one line; fields in one line |

## Grupos

What goes to each place, and whether it is in its category. The list answers both without opening anything.

- **Filters.** Two choices in sight, "Período" and "Movimentos", and the lists between them. A range starts at the months already shown, so that nothing changes until an end moves. All of it is in the address, with the page, so that a group opened and closed again gives back the same list with the focus on its row.
- **The table.** The total is the strong figure. A name takes two lines at most, three beside its total in a narrow place, and is whole in the group. The category has three looks: its mark and name; "várias", without a mark, because it is no category; or, while no movement has one, the field "Escolher categoria" with the boundary of what is still to be done. Below 44 rem each place is a block: name and total; how many and the average; category.
- **One category for the whole.** The choice in the row opens the rule proposal, already filled in: as many steps as correcting one movement. Nothing changes before "Criar regra". The dialog has the group above the text and, when the list is limited to some months or an account, says that the rule goes beyond them. Right under how many change it says how many of them are of other groups and how many of this one stay out, counted over every month and account, and again with each change of the text; nothing when there are none. The message afterwards says how many stayed out, as a *warning*, with the way to them. Afterwards the focus is on the name of the group, with the message and "Anular regra" above the list; about a movement corrected nothing is said, because there was none.
- **A group.** Total, how many, average; then its category, in words, and what can be done about it; then the movements. The words promise nothing that only the rule can tell. While some still have no category the choice stays there, with how many they are. When they are in several categories each one says its own, and "Corrigir em Movimentos" leads to the same movements, and back.
- **The name of a group comes from the file.** So it is in `<bdi>`, in no address, and not in the title of the tab, which the browser keeps: there it is only "Grupo" (`title` of `Page`). As a heading it is one size smaller, because it can be very long.

## Working through a list

Dozens of movements are corrected in a row, so the place is never lost. The window does not scroll. When the dialog closes the focus goes to the select of the row or, when the row has left the list, to the heading of the list without scrolling; from there one Tab goes on to the movement that took its place. "Regras" and "Histórico" do the same after a deletion. 

**Going on skips nothing.** `screens/transactions/walk.ts`. The page remembers every movement shown since the list started. After a change of hers, "Seguinte" goes to the first one not shown yet, forward unless something unseen is behind; only then a message *info* above the list says why. The rows of the page stay in their places while she works on them: by date the page follows its rows, wherever they are now. "Anterior" goes back 50 without a message. The list starts at its first page with another category, account or order, when another window changed it, and in a list of more than 1 000 when something could be missed; there it never goes on before the page was read again. The focus is on its heading each time. While there is more to see, "Seguinte" can be pressed on the last page too.

## Where she is on the page

- **What takes the focus is shown by the product** (`focusInSight`, `components/focus.ts`), not by the browser: Safari scrolls late, or never when the page changes meanwhile. The bars that cover the page say how much with `scroll-padding`.
- **Going back leads to the place she left** (`components/place.ts`, in `Shell`), in every screen: the page is held there while its data arrives, until she does something. A screen does nothing for it. Another screen starts at its beginning. After the page is read again from the program, what came before is left to the browser.
- **A `fieldset` is never a grid**, and the frame of the page is one at every width: Safari keeps the old width of a question, or goes back to the top, when a window changes.

## Trying it in WebKit

The engine of Safari on Linux, for what only Safari does. It is not Safari, and Playwright cannot drive it: its tests stay as they are and run in WebKit on GitHub. **Before a new browser test or screen goes there**, run this here; what a new test is about, and these do not cover, is added to `check.mjs` with the functions of `driver.mjs`.

```sh
apt-get install -y --no-install-recommends webkit2gtk-driver xvfb python3-gi gir1.2-webkit2-4.1   # once
BANK_CLASSIFIER_E2E_PROGRAM=<your program> node web/e2e/webkit/check.mjs    # place, screens, narrow: or only one of them
```

`place`: going back on every screen, wide and narrow, with every answer late. `screens` and `narrow`: every screen of the program and every view of the gallery, drawn wide and then made narrower. About three minutes. Its scrollbars take room, as on a Mac with a mouse. Not covered: what opens over a screen, and the files chosen by the system.

## Deleting everything

"Definições" is the only place where one press takes all. It is calm, and it cannot happen by accident.

- **Before**: two short lists, what goes and what stays, side by side when there is room; that it is final; and how to keep a copy first, with the folder in sight right above.
- **The word**: "ELIMINAR", exact. The button is really disabled until then, and a screen reader is told when it can be used. It is not a form: Enter in the field does nothing. There is no second question, because the word is the question.
- **After**: the first run, with the message above its text. Nothing read before is kept, also when she had gone to another screen meanwhile. Another window goes to the first run with its next answer (`LeadToFirstRun`).

## Copy

Text that came from the file or from the person is always inside `<bdi>`; long words break (`long-text`).

Portuguese of Portugal, formal and direct: "Indique", "Escolha", "Verifique"; *ficheiro*, *movimento*, *montante*, *conta à ordem*, *definições*. Sentence case. An error says what happened and then what to do. Numbers before nouns, with the plural from the catalogue. Names the person gave go between «». Reusable texts are in `web/src/messages/pt-PT.ts`.
