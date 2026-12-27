# Classificador Bancário: guia de utilização

O programa corre só no seu computador. Os seus movimentos não são enviados para lado nenhum.

**Os ficheiros do banco são só seus.** Não os envie a ninguém, nem a quem o ajudar, e nunca os ponha no GitHub.

Já usa o programa e vai mudar de versão? Vá ao ponto 6. Alguma coisa correu mal? Vá ao ponto 7.

Os nomes dos botões do Windows e do Mac podem variar. Entre parênteses está o nome em inglês.

## 1. Descarregar

1. Entre em [github.com](https://github.com) com a sua conta. Se não tem, crie uma: é grátis, e sem ela os ficheiros não se deixam descarregar.
2. Abra [a lista das versões prontas](https://github.com/cacaxiq/bank-classifier/actions/workflows/program.yml?query=event%3Apush+branch%3Amain+is%3Asuccess).
3. Escolha a primeira da lista, a mais recente.
4. Procure nessa página o título «Versão» e anote o que vem a seguir, por exemplo «2026-12-28-7be7f93».
5. Procure na mesma página a parte chamada **Artifacts**, que é a lista dos ficheiros. Prima o ficheiro do seu computador:
   - Windows: `Classificador-Bancario.exe`
   - Mac: `Classificador-Bancario-Mac.zip`

**Use só esta lista.** Nunca aceite o programa vindo de uma mensagem ou de outra página, mesmo que tenha o mesmo nome. Os ficheiros `por-testar` não são para usar.

## 2. Abrir pela primeira vez

O sistema vai avisar que não conhece o programa: é esperado. Continue só se o descarregou da lista acima. **Nunca desligue a proteção do computador.**

### No Windows

1. O navegador pode dizer que o ficheiro não é descarregado com frequência. Na lista de transferências, abra o menu «…» desse ficheiro e escolha **Manter** (*Keep*).
2. Abra a pasta das transferências e faça duplo clique em `Classificador-Bancario.exe`.
3. Se aparecer «O Windows protegeu o seu PC», prima **Mais informações** (*More info*), por baixo do texto. Depois prima **Executar mesmo assim** (*Run anyway*), em baixo.

Se o Windows bloquear o programa sem dar essa hipótese, é o «Smart App Control». Pare aqui: neste computador o programa não pode ser usado. Não desligue essa proteção.

### No Mac

Veja primeiro que sistema tem: abra o menu da maçã, no canto do ecrã, e escolha **Acerca deste Mac** (*About This Mac*). O número do macOS está nessa janela.

Depois abra a pasta das transferências. Se lá estiver `Classificador-Bancario-Mac.zip`, faça duplo clique nele: aparece `Classificador-Bancario`.

**macOS 11 a 14:** prima a tecla Control enquanto clica em `Classificador-Bancario`, escolha **Abrir** (*Open*) e outra vez **Abrir**.

**macOS 15 ou mais recente:**

1. Faça duplo clique em `Classificador-Bancario`. O Mac diz que não o abriu. Feche o aviso. **Não** escolha mover para o lixo.
2. No menu da maçã, entre em **Definições do Sistema** (*System Settings*).
3. Escolha **Privacidade e segurança** (*Privacy & Security*) e desça até **Segurança** (*Security*).
4. Ao lado do nome do programa, prima **Abrir mesmo assim** (*Open Anyway*). O botão só aparece durante cerca de uma hora depois do passo 1.
5. Escreva a palavra-passe do Mac e confirme que quer abrir.

## 3. Usar e fechar

- Abre-se uma janela com texto e, logo a seguir, a página do programa no seu navegador. **Deixe a janela aberta** enquanto usa a página.
- Procure na janela a linha que começa por «Classificador Bancário, versão». No Mac há outras linhas por cima dela: é normal. A versão tem de ser a que anotou. Se for outra, não use esse ficheiro.
- Se a página não abrir, copie da janela o endereço que começa por `http://127.0.0.1` e cole-o no navegador. Não envie esse endereço a ninguém.
- Fechou a página sem querer? Faça outra vez duplo clique no programa: ela volta. Se ficar uma segunda janela, a dizer que o programa «já está aberto» ou «já está a correr», pode fechar essa. Deixe a primeira aberta.
- **Para terminar, feche a janela.** Se o Mac perguntar, confirme. O que já fez fica guardado. Se depois usar a página que ficou aberta, ela diz «A aplicação deixou de responder»: é normal, feche-a também.

## 4. Carregar os primeiros ficheiros

Cada extrato vai para a **sua** conta: uma para a conta à ordem e uma para cada cartão de crédito.

1. No site do banco, exporte os movimentos em **CSV** ou em **Excel**. Se puder escolher, prefira CSV: só esse foi experimentado com ficheiros de um banco verdadeiro.
2. Na primeira vez, o programa pede-lhe uma conta: escreva um nome, escolha o tipo e prima **Criar conta**. As outras criam-se em «Contas», em **Nova conta**.
3. Vá a «Importar» e escolha a **Conta** e o ficheiro. Prima **Continuar**.
4. Veja em «Como vai ser lido» se as datas, as descrições e os valores estão certos e se as compras aparecem como «Saída». Se não, veja a tabela em baixo.
5. Antes de importar, veja em «1. Ficheiro» se escolheu mesmo a conta deste extrato. Se aparecer um aviso com uma caixa que começa por «Confirmo», leia-o e marque a caixa só se for verdade. Depois prima **Importar**.
6. Repita para cada ficheiro. O programa lembra-se das colunas de cada conta. Para as escolher outra vez, prima **Mapear de novo**.

Os ficheiros podem ter dias repetidos: um movimento que já está nessa conta não entra duas vezes.

| O que vê | O que fazer |
|---|---|
| Uma coluna está trocada | Escolha a certa nas listas «Coluna da data», «Coluna da descrição» e «Coluna do montante» |
| Os débitos e os créditos estão em colunas separadas | Escolha «Colunas separadas de débito e crédito». Débito é o que saiu, crédito o que entrou |
| Os nomes das colunas não são os do ficheiro | Prima «O cabeçalho não está certo?» e escolha a linha certa |
| As compras aparecem como «Entrada» | Veja se a conta é a certa. Se for, marque a caixa «Neste ficheiro, os valores positivos são despesas». Se em vez da caixa houver uma pergunta, escolha «Despesas» |
| Há linhas que não vão ser importadas | Veja quais são. Se for um total ou um texto, está certo. Se for um movimento, corrija essa linha no ficheiro e importe-o outra vez: só entra o que faltava. Numa linha com débito e crédito, deixe só o valor certo |
| O programa não consegue ler o ficheiro Excel | Abra-o no Excel, use «Guardar como», escolha «Livro do Excel (.xlsx)» e importe esse. Se pede uma palavra-passe para abrir, retire-a antes. Os movimentos têm de estar na primeira folha visível |

**Pôs um ficheiro na conta errada?** Vá a «Histórico», prima **Eliminar** na linha desse ficheiro e confirme. Só depois o importe na conta certa.

**Criou uma conta a mais?** Em «Contas», prima **Eliminar conta**.

### Ver para onde vai o dinheiro

O programa já traz regras suas, por isso muitos movimentos entram com categoria.

1. Em «Movimentos», prima **Categorizar estes movimentos** para ver os que ficaram sem ela.
2. Escolha a categoria na linha do movimento. O programa pergunta se quer uma regra para os parecidos e mostra quais mudam. Enganou-se? Prima **Anular regra**. O movimento que corrigiu à mão fica como o deixou. Se também estava errado, prima **Devolver o movimento**: volta a «Por categorizar».
3. Abra «**Relatório**» para ver um mês: o que entrou, o que saiu e onde gastou mais. Os valores grandes e os nomes sublinhados abrem os movimentos desse mês.
4. Abra «**Grupos**» para ver quanto gastou em cada sítio. Prima um nome para ver todos os movimentos dele. Se um grupo não tiver categoria, abra a lista «Escolher categoria» na linha dele, escolha uma e prima **Criar regra**. Se disser «várias», prima o nome e depois **Corrigir em Movimentos**.
5. Abra «**Evolução**» para comparar os meses. Um mês com «Pode estar incompleto» tem ao lado a razão: os ficheiros começam ou acabam a meio dele («até 05/03»), ou falta uma conta («sem compras do cartão»). Não o leia como poupança.

**O programa deu uma categoria errada?** Num só movimento, mude-a na linha dele. Para mudar todos, uma regra nova não chega: a mais antiga ganha sempre, e as do programa são as mais antigas. Altere a antiga:

1. Em «Regras», escreva em «Procurar» o nome da loja. Se não aparecer nada, tente uma palavra só, e depois outra.
2. Prima **Alterar** nessa regra e escolha outra categoria.
3. Antes de **Guardar regra**, veja a lista «Movimentos que esta regra decide»: mudam todos. Só os que corrigiu à mão ficam como estão; mude esses um a um.

**A regra apanha outras lojas que estavam certas?** Por exemplo, «CAFE» apanha todos os cafés. No passo 2, mude também o «Texto» para o nome da loja errada, sem «COMPRA» nem números («CAFE DA ESQUINA»). A lista tem de mostrar os movimentos dela: se mostrar 0, corrija o texto. Guarde. As outras lojas ficam sem categoria por um momento: é normal. Prima **Nova regra**, escreva o texto antigo («CAFE»), deixe «Aplica-se a» em «Ambas», escolha a categoria antiga e guarde. Por esta ordem, cada loja fica na sua. No fim, o programa diz que há movimentos que a regra não mudou e fala em alterar a mais antiga: não o faça, já está tudo certo.

Exporte todas as contas **até ao mesmo dia**. Se uma acabar antes, o programa pode não dizer qual. Para ver até onde vai cada uma, escolha-a em «Conta», em «Movimentos»: o resumo diz «De… a…».

Quando a diferença é grande, «Evolução» e «Relatório» avisam: «só tem movimentos até…». Importe o ficheiro mais recente dessa conta. Se o aviso falar de uma conta do cartão que foi paga, falta um extrato do cartão. Se não faltar nada, abra «E se não faltar nada?», que só aparece com esse aviso.

Um reembolso entra em «Reembolsos», uma receita. Pode mudá-lo à mão para a categoria da compra.

### Arrumar as categorias

Em «Categorias» pode criar uma e mudar o nome de outra. Para juntar duas, prima **Eliminar** na que quer tirar. Em «Mover os movimentos para», escolha a outra e deixe escolhido «Passam para…», para as regras irem também. Prima **Eliminar categoria**. Não se pode desfazer.

## 5. Guardar uma cópia dos seus dados

**Não há outra cópia.** Se o computador se perder ou avariar, perde tudo o que está no programa: movimentos, categorias e regras. Copie os dados de vez em quando, para uma pen ou um disco só seu.

1. Feche a janela do programa.
2. Abra a pasta onde estão os dados:
   - **Windows:** abra uma pasta qualquer, clique na barra do endereço, em cima, escreva `%LOCALAPPDATA%` e prima Enter.
   - **Mac:** no Finder, abra o menu **Ir** (*Go*), escolha **Ir para a pasta…** (*Go to Folder…*), escreva `~/Library/Application Support` e prima Enter.
3. Copie a pasta inteira `bank-classifier` para a pen ou o disco.
4. Na pen ou no disco, junte a data ao nome da cópia, por exemplo `bank-classifier 2026-12-28`. Assim a próxima não se mistura com esta.
5. Guarde ao lado o ficheiro do programa: na página só fica 90 dias.

Em «Definições» vê onde está essa pasta. Não a ponha na nuvem. Se lá disser «Esta pasta pode ser lida por outras contas deste computador», quem usa este computador com outro nome de utilizador pode ver os seus movimentos. Feche o programa e abra-o outra vez: ele fecha a pasta aos outros. O aviso só continua se alguém tiver escolhido outra pasta para os dados: nessa, o programa não mexe.

**Para repor a cópia:**

1. Feche o programa e abra o mesmo sítio.
2. Mude o nome da pasta `bank-classifier` que lá está para `bank-classifier-antiga`.
3. Copie da pen ou do disco a pasta inteira para esse sítio. Tire a data do nome: tem de ficar só `bank-classifier`.
4. Abra o programa e veja se está tudo certo: contas, movimentos e regras. Só então apague `bank-classifier-antiga`.

**Para apagar tudo:** em «Definições», desça até «Eliminar todos os dados» e siga o que lá diz. Não se pode desfazer. As cópias que guardou e a pasta `bank-classifier-antiga` ficam: apague-as à mão.

## 6. Mudar para uma versão nova

1. Feche a janela do programa.
2. Faça uma cópia dos dados (ponto 5).
3. Mude o nome do programa antigo: por exemplo, `Classificador-Bancario-antigo`. No Windows, se o nome acabar em `.exe`, deixe esse fim como está.
4. No Mac, apague das transferências o `Classificador-Bancario-Mac.zip` antigo. Senão, pode abrir outra vez a versão antiga.
5. Descarregue e abra a versão nova, como nos pontos 1 e 2. O aviso do sistema volta a aparecer.
6. Veja se a janela diz a versão nova e se os seus dados lá estão. **Só então** apague o programa antigo: os dados estão noutra pasta.

Não volte a uma versão antiga, a não ser que a janela do programa o peça: nesse caso, abra a antiga uma vez, feche-a e continue com a nova.

## 7. Se alguma coisa correr mal

- **O sistema não deixa abrir.** Veja o ponto 2. Se no Mac o botão não aparecer, tente abrir outra vez e volte a procurá-lo.
- **A janela do programa mostra um aviso.** Leia-o: diz o que aconteceu e o que fazer. Se lhe pedir para repor a cópia, veja o ponto 5; se lhe pedir para abrir a versão anterior, veja o fim do ponto 6. Sem cópia, não apague nada.
- **Precisa de ajuda?** Escreva na [página de perguntas do projeto](https://github.com/cacaxiq/bank-classifier/issues), no botão **New issue** (nova pergunta). **É pública: toda a gente a lê.** Ponha só a versão, o que está na janela a seguir a «Código:» e o que estava a fazer. Nunca ponha lá extratos, valores, nomes, descrições, o endereço da janela nem imagens do programa.
