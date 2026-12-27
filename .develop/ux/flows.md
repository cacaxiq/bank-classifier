---
id: ux-flows
title: Flows and copy
status: in-review
date: 2026-12-27
---

# Flows

Look and components: [[design-system]]. Journeys: [[prd]] section 3. This file details the first run (SP-002 Behavior 10) and fixes the pattern the later screens follow. Wording already fixed by a spec is not repeated here.

## J1, first part — first run

| Step | Marta sees | She does | Then |
|---|---|---|---|
| 0 | An empty main region marked as busy, for the instant of the session check | — | Without a valid token: "Abra a aplicação a partir do endereço mostrado no arranque." With no answer: "A aplicação deixou de responder — volte a iniciá-la." Both in the welcome frame |
| 1 | "Bem-vindo ao Classificador Bancário"; the sentence; the field "Nome da conta" with its hint; "Tipo de conta: Conta à ordem" as text; one button, "Criar conta" | Types a name, presses Enter or the button | 2, 3 or 4 |
| 2 | The button reads "A criar…" and keeps the focus; the field stays readable | Waits | 5, 3 or 4 |
| 3 | Under the field: the error. What she typed is still there | Corrects it | 1 |
| 4 | Above the button: a message of kind *danger* with the generic failure | Tries again | 2 |
| 5 | Heading "Contas" and the table with her account: Nome, Tipo, Movimentos | — | When SP-003 exists, "Importar ficheiro" is the main action |

**Rules.** No navigation while no screen has an entry: only the name of the product above the content. Validate on submit; an error disappears at the next submit that no longer has it, not while typing. On an error of the field the focus goes to the field. After creating, the focus goes to the main region, as in every change of screen. Nothing is kept by the browser: a reload during step 1 empties the field, which is acceptable for one field.

### Keyboard order

1. "Saltar para o conteúdo" (visible only with focus)
2. "Classificador Bancário" (link to the start)
3. "Nome da conta"
4. "Criar conta"

The type is text, so it has no stop. Enter in the field sends the form. After an error: back to 3, which is read as "Nome da conta, inválido, por exemplo…, Indique um nome para a conta." Proven on the gallery composition by `web/gallery/gallery.spec.ts`; T-008 repeats it on the real screen.

### Copy

In the catalogue, `web/src/messages/pt-PT.ts`, under `firstRun`, `accounts` and `errors`.

| Situation | Text |
|---|---|
| Sentence | Para importar um extrato, crie primeiro a conta a que ele pertence. |
| Empty name | Indique um nome para a conta. |
| Name over 80 characters | O nome da conta pode ter até 80 caracteres. |
| Name taken (`name_taken`) | Já existe uma conta com esse nome. |
| Anything unexpected (`unexpected_error`, unknown code) | Não foi possível concluir a operação. Tente de novo; se o problema continuar, reinicie a aplicação. |

"Name over 80 characters" is new: SP-002 Behavior 7 has the limit and gives no wording.

## The pattern of every later screen

| State | What is shown |
|---|---|
| Loading | The heading and the frame at once; tables with skeleton rows. Never an empty page |
| Empty | `EmptyState`: one sentence that says why, one action that changes it |
| Full | One main action, in the page heading or at the end of the step |
| Failure of a step | Message *danger* beside the step; what she had chosen stays |
| Success | Message *success* that stays until she closes it or leaves the screen |
| Destructive | `ConfirmDialog` with names and numbers; the focus starts on "Cancelar" |

How the journeys use it:

- **Import** (J1, J2): three numbered steps on one screen, each a `Panel`. The columns step uses three `SelectField` above a raw table (`narrow="scroll"`), then the interpreted rows in an ordinary `Table` with `Amount`.
- **Movimentos** (J1): `Figures` with *Saldo* featured, filters, then the table; the category of a row is a select with a hidden label that names the movement.
- **Rule proposal** (J1): `Dialog` with a text field, a choice, and the preview as a message that announces its changes; the focus starts in the text field.
- **Relatório, Evolução** (J4): `Figures`, then a chart and its table in one `Panel`. The charts are designed in T-031.
- **Categorias, Regras, Contas, Histórico** (J5, J6): a table with its actions, one main action above, `ConfirmDialog` to delete.
