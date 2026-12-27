# Classificador Bancário: guia de utilização

O programa corre só no seu computador. Os seus movimentos não são enviados para lado nenhum.

**Os ficheiros do banco são só seus.** Não os envie a ninguém, nem a quem o ajudar, e nunca os ponha no GitHub.

Já usa o programa e vai mudar de versão? Vá ao ponto 6. Alguma coisa correu mal? Vá ao ponto 7.

Os nomes dos botões do Windows e do Mac podem mudar um pouco. Entre parênteses está o nome em inglês.

## 1. Descarregar

1. Entre na sua conta do GitHub. Sem isso, os ficheiros não se deixam descarregar.
2. Abra [a lista das versões prontas](https://github.com/cacaxiq/bank-classifier/actions/workflows/program.yml?query=event%3Apush+branch%3Amain+is%3Asuccess).
3. Escolha a primeira da lista, a mais recente.
4. Anote a **versão** que aparece nessa página, por exemplo «2026-12-28-7be7f93».
5. No fundo da página, em **Artifacts**, prima o ficheiro do seu computador:
   - Windows: `Classificador-Bancario.exe`
   - Mac: `Classificador-Bancario-Mac.zip`

**Use só esta lista.** Nunca aceite o programa vindo de uma mensagem, de outra página ou de um «pull request», mesmo que tenha o mesmo nome. Se vir também ficheiros com nomes que começam por `por-testar`, deixe-os: não são para usar.

## 2. Abrir pela primeira vez

O sistema vai avisar que não conhece o programa. É esperado: não tem um certificado pago. Continue só se o descarregou da lista acima. **Nunca desligue a proteção do computador.**

### No Windows

1. O navegador pode dizer que o ficheiro não é descarregado com frequência. Na lista de transferências, abra o menu «…» desse ficheiro e escolha **Manter** (*Keep*).
2. Abra a pasta das transferências e faça duplo clique em `Classificador-Bancario.exe`.
3. Se aparecer «O Windows protegeu o seu PC», prima **Mais informações** (*More info*), por baixo do texto. Depois prima **Executar mesmo assim** (*Run anyway*), em baixo.

Se o Windows bloquear o programa sem dar essa hipótese, é o «Smart App Control». Pare aqui e fale connosco.

### No Mac

1. Abra a pasta das transferências. Se lá estiver `Classificador-Bancario-Mac.zip`, faça duplo clique nele: aparece `Classificador-Bancario`.
2. Faça duplo clique em `Classificador-Bancario`. O Mac diz que não o abriu. Feche o aviso. **Não** escolha mover para o lixo.
3. Abra o menu da maçã, no canto do ecrã, e entre em **Definições do Sistema** (*System Settings*).
4. Escolha **Privacidade e segurança** (*Privacy & Security*) e desça até **Segurança** (*Security*).
5. Ao lado do nome do programa, prima **Abrir mesmo assim** (*Open Anyway*). O botão só aparece durante cerca de uma hora depois do passo 2.
6. Escreva a palavra-passe do Mac e confirme que quer abrir.

Num Mac mais antigo (macOS 11 a 14) é mais simples: prima a tecla Control enquanto clica no ficheiro, escolha **Abrir** (*Open*) e outra vez **Abrir**.

## 3. Usar e fechar

- Abre-se uma janela com texto e, logo a seguir, a página do programa no seu navegador. **Deixe a janela aberta** enquanto usa a página.
- Procure na janela a linha que começa por «Classificador Bancário, versão». No Mac há outras linhas por cima dela: é normal. A versão tem de ser a que anotou. Se for outra, feche a janela e não use esse ficheiro.
- Se a página não abrir, copie da janela o endereço que começa por `http://127.0.0.1` e cole-o no navegador. Não envie esse endereço a ninguém.
- Fechou a página sem querer? Faça outra vez duplo clique no programa: ela volta. Se ficar uma segunda janela, a dizer «já está aberto», pode fechar essa. Deixe a primeira aberta.
- **Para terminar, feche a janela.** Se o Mac perguntar, confirme. O que já fez fica guardado.

## 4. Carregar os primeiros ficheiros

Cada extrato vai para a **sua** conta: uma para a conta à ordem e uma para cada cartão de crédito.

1. No site do banco, exporte os movimentos em **CSV** ou em **Excel**. Se puder escolher, prefira CSV: só esse foi experimentado com ficheiros de um banco verdadeiro.
2. Na primeira vez, o programa pede-lhe uma conta. Escreva um nome, escolha o tipo e prima **Criar conta**. As outras criam-se em «Contas», em **Nova conta**.
3. Vá a «Importar» e escolha a **Conta** e o ficheiro. Prima **Continuar**.
4. Veja em «Como vai ser lido» se as datas, as descrições e os valores estão certos e se as compras aparecem como «Saída». Se não, veja a tabela em baixo.
5. **Confirme outra vez a conta** e prima **Importar**. Se houver um aviso, leia-o e confirme-o primeiro.
6. Repita para cada ficheiro. O programa lembra-se das colunas de cada conta; para as mudar, prima **Mapear de novo**.

| O que vê | O que fazer |
|---|---|
| Uma coluna está trocada | Escolha a certa nas listas «Coluna da data», «Coluna da descrição» e «Coluna do montante» |
| Os débitos e os créditos estão em colunas separadas | Escolha «Colunas separadas de débito e crédito». Débito é o que saiu, crédito o que entrou |
| Os nomes das colunas não são os do ficheiro | Prima «O cabeçalho não está certo?» e escolha a linha que tem os nomes |
| As compras aparecem como «Entrada» | Confirme a conta e mude a resposta sobre os valores positivos |
| O programa não consegue ler o ficheiro Excel | Abra-o no Excel, use «Guardar como», escolha «Livro do Excel (.xlsx)» e importe esse. Se pede uma palavra-passe para abrir, retire-a antes. Os movimentos têm de estar na primeira folha visível |

**Pôs um ficheiro na conta errada?** Vá a «Histórico», prima **Eliminar** na linha desse ficheiro e confirme. Só depois o importe na conta certa.

**Criou uma conta a mais?** Em «Contas», prima **Eliminar conta**.

### Ver para onde vai o dinheiro

1. Em «Movimentos», prima **Categorizar estes movimentos**. Da primeira vez são muitos: é normal.
2. Escolha a categoria na linha do movimento. O programa pergunta se quer uma regra para os parecidos e mostra quais mudam. Enganou-se? Prima **Anular regra**, ou vá mais tarde a «Regras».
3. Abra «**Relatório**» para ver um mês: o que entrou, o que saiu e onde gastou mais. Prima qualquer valor para ver os movimentos que o formam.
4. Abra «**Grupos**» para ver quanto gastou em cada sítio. Se um grupo não tiver categoria, abra a lista «Escolher categoria» na linha dele, escolha uma e prima **Criar regra**.
5. Abra «**Evolução**» para comparar os meses. Um mês com «Pode estar incompleto» tem dados a menos: não o leia como poupança.

Exporte a conta à ordem e o cartão **até ao mesmo dia**. Se uma conta ficar para trás, aparece um aviso: «só tem movimentos até…». Importe o ficheiro mais recente dessa conta. Se o aviso disser que «foi paga uma conta do cartão que não está nos ficheiros», falta um extrato do cartão: importe-o. Se não faltar nada, abra «E se não faltar nada?», em «Evolução».

Um reembolso entra em «Reembolsos», que é uma receita. Pode mudá-lo à mão para a categoria da compra.

### Arrumar as categorias

Em «Categorias» pode criar uma (**Nova categoria**) e **Mudar o nome** de outra, que fica com os seus movimentos e regras.

Para juntar duas, prima **Eliminar** na que quer tirar. Em «Mover os movimentos para», escolha a outra e deixe escolhido «Passam para…», para as regras irem também. Prima **Eliminar categoria**.

## 5. Guardar uma cópia dos seus dados

**Não há outra cópia.** Se o computador se perder ou avariar, perde tudo o que está no programa: movimentos, categorias e regras. O banco só volta a dar alguns meses. Copie os dados de vez em quando, para uma pen ou um disco só seu.

1. Feche a janela do programa.
2. Abra a pasta onde estão os dados:
   - **Windows:** abra uma pasta qualquer, clique na barra do endereço, em cima, escreva `%LOCALAPPDATA%` e prima Enter.
   - **Mac:** no Finder, abra o menu **Ir** (*Go*), escolha **Ir para a pasta…** (*Go to Folder…*), escreva `~/Library/Application Support` e prima Enter.
3. Copie a pasta inteira `bank-classifier` para a pen ou o disco. Guarde ao lado o ficheiro do programa: na página só fica 90 dias.

Em «Definições» vê o caminho completo dessa pasta. Não a guarde num serviço de sincronização na nuvem.

**Para repor a cópia:**

1. Feche o programa e abra o mesmo sítio.
2. Mude o nome da pasta `bank-classifier` que lá está para `bank-classifier-antiga`.
3. Ponha a sua cópia no lugar dela: a pasta inteira, com o nome `bank-classifier`.
4. Abra o programa e veja se está tudo certo: contas, movimentos e regras. Só então apague `bank-classifier-antiga`.

**Para apagar tudo:** em «Definições», desça até «Eliminar todos os dados» e siga o que lá diz. Não se pode desfazer. As cópias que guardou e a pasta `bank-classifier-antiga` ficam: apague-as à mão.

## 6. Mudar para uma versão nova

**Guarde o programa antigo até a versão nova ter aberto uma vez com os seus dados.**

1. Feche a janela do programa.
2. Faça uma cópia dos dados (ponto 5).
3. Mude o nome do ficheiro antigo do programa: junte `-antigo` ao nome, por exemplo `Classificador-Bancario-antigo`.
4. Descarregue e abra a versão nova, como nos pontos 1 e 2. O aviso do sistema volta a aparecer.
5. Veja se os seus dados lá estão. Só então apague o programa antigo: os dados estão noutra pasta.

Não volte a uma versão antiga, a não ser que a janela do programa o peça: nesse caso, abra a antiga uma vez, feche-a e continue com a nova.

## 7. Se alguma coisa correr mal

- **O sistema não deixa abrir.** Veja o ponto 2. Se o botão não aparecer, tente abrir outra vez e volte a procurá-lo.
- **A janela do programa mostra um aviso.** Leia-o: diz o que aconteceu e o que fazer. Se lhe pedir para repor a cópia, veja o ponto 5; se lhe pedir para abrir a versão anterior, veja o fim do ponto 6. Sem cópia, não apague nada.
- **Precisa de ajuda?** Diga-nos só o que está a seguir a «Código:», na janela, e a versão.

Ao pedir ajuda, não envie extratos, nem a pasta dos dados, nem imagens com os seus movimentos.
