# Classificador Bancário: guia de utilização

O programa corre só no seu computador. Os seus movimentos não são enviados para lado nenhum.

**Os ficheiros do banco são só seus.** Não os envie a ninguém, nem a quem o ajudar, e nunca os ponha no GitHub.

Os nomes dos botões mudam um pouco de versão para versão do sistema. Este guia diz onde está cada um e dá também o nome em inglês.

## 1. Descarregar

1. Entre na sua conta do GitHub. Sem isso, os ficheiros não se deixam descarregar.
2. Abra [a lista das versões prontas](https://github.com/cacaxiq/bank-classifier/actions/workflows/program.yml?query=event%3Apush+branch%3Amain+is%3Asuccess).
3. Escolha a primeira da lista, a mais recente.
4. Anote a **versão** que aparece nessa página, por exemplo «2026-12-28-7be7f93».
5. No fundo da página, em **Artifacts**, prima o ficheiro do seu computador:
   - Windows: `Classificador-Bancario.exe`
   - Mac: `Classificador-Bancario-Mac.zip`

**Use só esta lista.** Nunca aceite o programa vindo de uma mensagem, de outra página ou de um «pull request», mesmo que tenha o mesmo nome. Cada ficheiro fica disponível 90 dias. Se vir também ficheiros com nomes que começam por `por-testar`, deixe-os: não são para usar.

## 2. Abrir pela primeira vez

O sistema vai avisar que não conhece o programa. É esperado: o programa não tem um certificado pago. Continue só se o descarregou da lista acima. **Nunca desligue a proteção do computador.**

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

1. No site do banco, exporte os movimentos em formato **CSV**. O programa ainda não lê Excel.
2. Na primeira vez, o programa pede-lhe uma conta. Escreva um nome, escolha o tipo e prima **Criar conta**. As outras criam-se em «Contas», em **Nova conta**.
3. Vá a «Importar» e escolha a **Conta** e o ficheiro. Prima **Continuar**.
4. Veja em «Como vai ser lido» se as compras aparecem como «Saída». Se aparecerem como «Entrada», confirme a conta e mude a resposta sobre os valores positivos. Num ficheiro com poucas linhas, o programa pode fazer-lhe essa pergunta: se as compras não têm sinal menos, escolha «Despesas».
5. **Confirme outra vez a conta** e prima **Importar**.
6. Repita para cada ficheiro.

**Pôs um ficheiro na conta errada?** Vá a «Histórico», prima **Eliminar** na linha desse ficheiro e confirme. Só depois o importe na conta certa.

### Ver para onde vai o dinheiro

1. Em «Movimentos», prima **Categorizar estes movimentos**. Cerca de metade fica por categorizar da primeira vez: é normal. Comece por «Mais repetidos primeiro».
2. Escolha a categoria na linha do movimento. O programa pergunta se quer uma regra para os parecidos e mostra quais mudam. Enganou-se? Prima **Anular regra**, ou vá mais tarde a «Regras».
3. Abra «**Relatório**» para ver um mês: o que entrou, o que saiu e onde gastou mais. Prima qualquer valor para ver os movimentos que o formam.
4. Abra «**Evolução**» para comparar os meses. As barras às riscas são meses incompletos: não as leia como poupança.

Exporte a conta à ordem e o cartão **até ao mesmo dia**. Se o cartão acabar antes, os últimos meses parecem mais baratos do que foram.

Para ler bem os números:

- Nos meses anteriores ao primeiro extrato do cartão, as despesas aparecem mais baixas do que foram: faltam as compras do cartão.
- Um reembolso entra em «Reembolsos», que é uma receita. Se quiser, mude-lhe a categoria à mão para a da compra.

## 5. Guardar uma cópia dos seus dados

**Não há outra cópia.** Se o computador se perder ou avariar, perde tudo o que está no programa: movimentos, categorias e regras. O banco só volta a dar alguns meses. Copie os dados de vez em quando, para uma pen ou um disco só seu.

1. Feche a janela do programa.
2. Abra a pasta onde estão os dados:
   - **Windows:** abra uma pasta qualquer, clique na barra do endereço, em cima, escreva `%LOCALAPPDATA%` e prima Enter.
   - **Mac:** no Finder, abra o menu **Ir** (*Go*), escolha **Ir para a pasta…** (*Go to Folder…*), escreva `~/Library/Application Support` e prima Enter.
3. Copie a pasta inteira `bank-classifier` para a pen ou o disco.

**Para repor a cópia:** feche o programa, abra o mesmo sítio, mude o nome da pasta `bank-classifier` que lá está para `bank-classifier-antiga` e ponha a sua cópia no lugar dela. A pasta tem de se chamar `bank-classifier`. Depois abra o programa e veja se está tudo certo: contas, movimentos e regras. Só então apague `bank-classifier-antiga`: ela guarda tudo o que tinha, mesmo o que eliminar mais tarde no programa.

No Mac, depois de repor uma cópia, a página pode deixar de se abrir sozinha. Os dados estão bem: copie o endereço que está na janela para o navegador. Se fechar a página, feche também a janela, abra o programa outra vez e copie o endereço novo.

## 6. Mudar para uma versão nova

1. Feche a janela do programa.
2. Faça uma cópia dos dados (ponto 5).
3. Apague o ficheiro antigo do programa. Os seus dados estão noutra pasta e não se perdem.
4. Descarregue e abra a versão nova, como nos pontos 1 e 2. O aviso do sistema volta a aparecer.

Não volte depois a uma versão mais antiga: ela não abre dados mais recentes.

## 7. Se alguma coisa correr mal

| O que acontece | O que fazer |
|---|---|
| O sistema não deixa abrir | Veja o ponto 2. Se o botão não aparecer, tente abrir outra vez e volte a procurá-lo |
| A janela diz «Está aberta outra versão» | Feche a janela da outra versão e abra o programa outra vez |
| A janela diz «ainda não acabou de abrir ou de fechar» | Espere um minuto e abra outra vez. Se continuar, reinicie o computador |
| A página diz que o programa parou | Abra o programa outra vez e use a página nova. A antiga pode fechar |
| A janela mostra um texto que acaba em «Código: …» | Leia o texto: diz o que fazer. Se precisar de ajuda, diga-nos só esse código e a versão |

Ao pedir ajuda, não envie extratos, nem a pasta dos dados, nem imagens com os seus movimentos.
