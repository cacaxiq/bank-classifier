---
id: ux-flows
title: Flows and copy
status: in-review
date: 2026-12-27
---

# Flows

Look and components: [[design-system]]. Journeys: [[prd]] section 3. This file details the first run (SP-002 Behavior 10) and fixes the pattern the later screens follow. Wording already fixed by a spec is not repeated here.

## Opening the program

SP-017. The way in for every journey; the guide for the owner follows it.

| Step | Marta sees | She does | Then |
|---|---|---|---|
| 1 | The file she downloaded | Double click | The first time, the warning of the system (SP-017 Behavior 14); then 2 |
| 2 | A window with five lines: the version, that the page opened in the browser, to leave the window open, how to end, the address. The browser opens in front of it | Uses the product | 3 or 4 |
| 3 | — | Closes the tab, and wants to come back: double click on the file | The page opens again; the second window goes away |
| 4 | — | Closes the window | The program ends. A tab left open says so |
| 5 | In the window: what happened, whether anything was changed, what to do, and a code | Follows it; on Windows, Enter closes the window | 1 |

## J1, first part — first run

| Step | Marta sees | She does | Then |
|---|---|---|---|
| 0 | An empty main region marked as busy, for the instant of the session check | — | Without a valid token: "Abra a aplicação a partir do programa." *(From SP-017; before it, "a partir do endereço mostrado no arranque".)* With no answer: the screen of "When the program has stopped", below. Both in the welcome frame |
| 1 | "Bem-vindo ao Classificador Bancário"; the sentence; the field "Nome da conta" with its hint; the choice "Tipo de conta" with its hint, "Conta à ordem" chosen; one button, "Criar conta" | Types a name, presses Enter or the button | 2, 3 or 4 |
| 2 | The button reads "A criar…" and keeps the focus; the field stays readable | Waits | 5, 3 or 4 |
| 3 | Under the field: the error. What she typed is still there | Corrects it | 1 |
| 4 | Above the button: a message of kind *danger* with the generic failure | Tries again | 2 |
| 5 | Heading "Contas" and the table with her account: Nome, Tipo, Movimentos | — | From SP-003, "Importar ficheiro" is the main action, in the heading. From SP-015, while there are no movements, it is in the block under the table instead: "Ainda não há movimentos." "Importe o extrato que descarregou do seu banco para ver para onde vai o dinheiro." |

**Rules.** The navigation shows the screens that exist, also in the first run ("Movimentos" and "Importar" since SP-004). Validate on submit; an error disappears at the next submit that no longer has it, not while typing. On an error of the field the focus goes to the field. After creating, the focus goes to the main region, as in every change of screen. Nothing is kept by the browser: a reload during step 1 empties the field, which is acceptable for one field.

### Keyboard order

1. "Saltar para o conteúdo" (visible only with focus)
2. "Classificador Bancário" (link to the start)
3. The entries of the navigation: "Movimentos", "Importar"; below 1024 px, the button "Menu" in their place
4. "Nome da conta"
5. "Tipo de conta" (one stop; the arrows choose)
6. "Criar conta"

Enter in the field sends the form. After an error: back to 4, which is read as "Nome da conta, inválido, por exemplo…, Indique um nome para a conta." Proven on the gallery composition by `web/gallery/gallery.spec.ts`; T-008 repeats it on the real screen.

### Copy

In the catalogue, `web/src/messages/pt-PT.ts`, under `firstRun`, `accounts` and `errors`.

| Situation | Text |
|---|---|
| Sentence | Para importar um extrato, crie primeiro a conta a que ele pertence. |
| Empty name | Indique um nome para a conta. |
| Name over 80 characters | O nome da conta pode ter até 80 caracteres. |
| Name taken (`name_taken`) | Já existe uma conta com esse nome. |
| Anything unexpected (`unexpected_error`, unknown code) | Não foi possível concluir a operação. Tente de novo; se o problema continuar, feche a janela do programa e abra-o outra vez com duplo clique: abre-se uma página nova. |

"Name over 80 characters" is new: SP-002 Behavior 7 has the limit and gives no wording.

## When the program has stopped

SP-003 Behavior 10, for every screen. The page of a program that stopped never works again: the address and the token change at each start. So the whole page, shell included, gives its place to one screen in the welcome frame, the focus goes to its heading, and it has no button.

| Part | Text |
|---|---|
| Heading | A aplicação deixou de responder. |
| Text | Abra o Classificador-Bancario outra vez: abre-se uma página nova. Esta já não volta a funcionar: pode fechá-la. *(From SP-017; before it, the text sent her to the terminal.)* |
| Second paragraph | Se estava a importar um ficheiro, confirme se os movimentos já entraram antes de o importar outra vez. |

## Import

SP-003 Behavior 9. One screen, heading "Importar", three numbered steps one under the other, each a `Panel`: "1. Ficheiro", "2. Colunas", "3. Resultado". A step appears when the one before it is done, and the focus goes to its heading. Going back is changing something above: what is below goes away.

- **File field** (new component, `FileField`): the browser's own file input, with the label above, the hint "Exporte os movimentos no site do seu banco, em formato CSV." and the error below, like every field; after choosing, the name of the file and its size. No drag and drop. It suggests `.csv` files and does not refuse the others: the server decides by the content.
- **Step 1** with one account: the select has it chosen. The button is the main action until step 2 appears; then "Importar" is.
- **Step 2**: the sentences, the three selects, then "Como vai ser lido" (`Table` with `Amount`; a row that will be left out shows its reason in place of the three values, with the icon of a warning), then the raw table (`narrow="scroll"`, caption "Primeiras linhas do ficheiro"). *(From SP-004; before it, the raw table came first and the reading was below the fold.)* While a new reading is on its way the old one is marked as loading.
- **Mostly money in** (SP-004 Behavior 9): right after "Como vai ser lido", a message *warning* with the checkbox under it, before the raw table. "Importar" is disabled until it is checked; a change of column clears it. The focus does not move: the message is announced.
- **Step 3** takes the place of steps 1 and 2: message *success* with the number (*info* when nothing was added), the account and the file, how many already existed, then the rows left out, then the two actions.

| Situation | One | More, or zero |
|---|---|---|
| Imported | 1 movimento importado. | N movimentos importados. |
| Already there | 1 movimento já existia nesta conta e não foi importado outra vez. | M movimentos já existiam nesta conta e não foram importados outra vez. |
| Left out | 1 linha não foi importada: | N linhas não foram importadas: |
| Lines outside the table | A tabela começa na linha N. 1 linha fora da tabela (dados da conta e rodapé) foi ignorada e não é guardada. | A tabela começa na linha N. M linhas fora da tabela (dados da conta e rodapé) foram ignoradas e não são guardadas. |

| Situation | Text |
|---|---|
| Buttons while busy | A ler… (Continuar) · A importar… (Importar) |
| No file chosen | Escolha um ficheiro. |
| After the result | Ver movimentos (main action; "Ver contas" before SP-004) · Importar outro ficheiro |
| Nothing new | Nenhum movimento novo. |
| Under the number | Conta: «nome» · Ficheiro: «nome» |
| Mostly money in, title | A maioria destes movimentos vai entrar como dinheiro recebido. |
| Mostly money in, checkbox | Confirmo que são entradas de dinheiro nesta conta |

The other sentences and the messages by code are in the spec.

**From SP-007.** With a remembered mapping, step 2 is "A usar o mapeamento guardado para esta conta", with the mapping in words and "Mapear de novo". Another date column than the last time: a message *warning* under the select, which does not stop her. An import that fails after she left: a message *danger* above whatever screen is shown, until she closes it.

**From SP-011.** The account can come chosen, after creating it in "Contas". For a card, the sign is proposed with its sentence or, when the file does not show it, asked with neither side chosen.

**From SP-019.** When the rows are already in another account, step 2 shows only that: which account, which file and when, and the two ways out (delete that import in "Histórico" first, or change the account above). The box brings the rest of the step. When only a part is there, a message *info* tells it and nothing stops her.

**From SP-005.** The file field takes CSV and Excel. In step 2, "O cabeçalho não está certo?" opens the list of candidate lines, with digits as "•"; choosing one reads the file again and the focus stays on the list. The amount is "Uma coluna de montante" or "Colunas separadas de débito e crédito". When no line can be read, one sentence says why in place of "Reconhecemos as colunas…", and "Importar" is disabled.

## Movimentos

SP-004 Behavior 5, at `/movimentos`; `/` shows it once an account has a movement. In this order: heading "Movimentos" with "Importar ficheiro" as its action; `Panel` "Resumo" with `Figures` (*Receitas menos despesas* featured, "Total de receitas", "Total de despesas") and the two tables "Despesas por categoria" and "Receitas por categoria", side by side when there is room; `Panel` "Movimentos" with "N movimentos", the table, "Anterior" and "Seguinte". After a change of page the focus goes to the heading of the list. With no movement: only the empty state.

**From SP-006.**
- The category of a row is a select. A small mark under it says "Definida manualmente" when she chose it. A change that is not saved: the earlier category comes back and a message *danger* appears above the list, "Não foi possível guardar a categoria. Tente de novo."
- The note about what has no category ends in a link, "Categorizar estes movimentos". The list then shows only those, under the line "Só a categoria «Por categorizar»" with "Mostrar todos os movimentos"; the summary does not change. The last one done: "Todos os movimentos têm categoria."

**From SP-011.** The select "Conta" above the summary, the column "Conta", the label "Não contabilizado", and the block "Transferências internas (não contabilizadas)" in place of the note about them.

**From SP-010.**
- A row set by hand has "Criar regra" beside its mark: the dialog of the rule proposal opens again, with current numbers.
- Choosing "Por categorizar" takes the category away: no mark, no dialog. A rule made later can give it one.
- In the list of what has no category, the select "Ordenar por": "Mais repetidos primeiro" (chosen at first) or "Mais recentes primeiro".

**From SP-016.** When another window changed the list, "Seguinte" and "Anterior" go to the first page.

**From SP-018.** After a change of her own, "Seguinte" goes to the first movement she has not seen yet, forward unless something unseen is behind; only then a message says why.

**From SP-012.** Reached from a figure of a report, the list is limited to what is behind it. In place of "Resumo": what it is limited to ("março de 2026 · Supermercado"), "Total destes movimentos", "Voltar ao relatório" and "Mostrar todos os movimentos".

## Rule proposal

SP-006 Behavior 6. After a change of category that was saved, the dialog "Criar uma regra?".

| Step | Marta sees | She does | Then |
|---|---|---|---|
| 1 | The text of the place, ready to edit; "Aplica-se a" already chosen; how many movements match, how many change, and which older rules keep the others | Shortens the text, or not; the numbers follow | 2 or 3 |
| 2 | — | "Criar regra" | The dialog closes; "Regra criada. N movimentos foram alterados.", and what an older rule kept, until she closes it |
| 3 | — | "Não criar regra", or Escape | Only that movement has changed |
| 4 | In the dialog, *danger*: "Não foi possível criar a regra. Tente de novo." What she typed is there | Tries again | 2 or 3 |

The focus starts in the text and goes back to the row, or to the heading of the list when the row is no longer there.

**From SP-010.** The message of step 2 has "Anular regra", without another question: undoing is the way back from Enter, Enter. The message then says "Regra anulada. N movimentos foram alterados. O movimento que corrigiu mantém a categoria que escolheu.", and the focus goes to the heading of the list. The list of older rules ends with a link to "Regras".

## Regras

SP-010 Behavior 6, at `/regras`. In this order: heading "Regras" with "Nova regra" as its action; the sentence about the order; "Procurar" and "Categoria"; the table. "Nova regra" and "Alterar" open the same `Dialog`, with the preview block of the rule proposal; the focus starts in the text and goes back to the button of the row. After "Eliminar" it goes to the heading. The message of what was done is above the table until she closes it.

**From SP-008.** After a change or a deletion, the message also says how many movements that she chose by hand stay where the rule had put them, with a link to them.

## Contas

SP-011 Behavior 1, at `/contas`. One sentence, the table, and "Nova conta", which opens a `Dialog` with the form of the first run. Then "Conta «…» criada.", what to do next, and "Importar ficheiro" with that account chosen.

## Categorias

SP-008 Behavior 4, at `/categorias`. One table for each kind. "Nova categoria" is the main action. The mark "Compromisso fixo" is saved when pressed; the name is edited in its place; a change of kind and a deletion ask first, with their numbers.

## Relatório

SP-012, at `/relatorio`. J4. Opens on the most recent month with data.

| Step | Marta sees | She does | Then |
|---|---|---|---|
| 1 | The month and the account; the three figures; what is missing or uncategorized, when there is any; where the money went, by category; where she spent most; fixed commitments; income | Reads | 2, 3 or 4 |
| 2 | — | "Mês anterior", "Mês seguinte" or the list of months | 1, with the focus where it was and the month announced |
| 3 | — | Presses any figure, category or place | "Movimentos" with what is behind it and the same total; "Voltar ao relatório" |
| 4 | "N movimentos por categorizar" | "Ver estes movimentos" | The same, the most repeated first |

## Evolução

SP-013, at `/evolucao`. J4. The last twelve months: first the months, the account and the category; then what is missing, when there is any; the chart with its table under it. With a category, its own panel comes first. A month leads to its report; the total of a category in a month, to its movements.

**From SP-020.** A month without everything is drawn as incomplete, "Pode estar incompleto", with the reason beside it. When an account stopped before the others, one sentence names it above the chart, with "Importar ficheiro"; in "Relatório" the same is said in the months concerned. If she no longer uses it, the sentence goes away by itself after about three months. No other sentence about dates comes before the chart.

**From SP-021.** When a bill proves that the card statement is old, one more sentence gives its date, and "E se não faltar nada?" says which file is missing. A month in the middle without the checking account is drawn as incomplete, with its note and no sentence.

## Grupos

SP-009 Behavior 5, at `/grupos`. The period, the account and "Saídas" or "Entradas"; then the table, the largest total first. A place leads to its movements. When none of them has a category, "Escolher categoria" opens the rule proposal, already filled in: one rule for the whole place. The message of what was done is above the table, with "Anular regra"; the focus goes to the place, or to the heading when it left the page.

## Definições

SP-014 Behavior 5, at `/definicoes`. J6. First where the data is and how to copy it; then "Eliminar todos os dados", with what goes and what stays, and the word to type. Afterwards, the first run, with the message that asks to close other open pages (SP-021). Deleting an account is in "Contas", with the number of movements in the question.

## Histórico

SP-016 Behavior 4, at `/historico`. The table, newest first, one "Eliminar" in each row. The dialog names the file, the account and the number of movements, says that the rules stay and the categories chosen by hand are lost, and how to get back movements that another file also had. After deleting, the message is above the table and the focus on the heading.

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

- **Import** (J1, J2): as above, "Import".
- **Movimentos** (J1): `Figures` with *Receitas menos despesas* featured, filters, then the table; the category of a row is a select with a hidden label that names the movement. With its list closed, a letter or an arrow does not save: it waits for Enter or for leaving the field, and says "Prima Enter para guardar". When the corrected row leaves the list, the first Tab from the heading goes to the next movement.
- **Rule proposal** (J1): `Dialog` with a text field, a choice, and the preview as a message that announces its changes; the focus starts in the text field.
- **Relatório, Evolução** (J4): as above. A chart and its table are always in one `Panel`.
- **Categorias, Regras, Contas, Histórico** (J5, J6): a table with its actions, one main action above, `ConfirmDialog` to delete.
