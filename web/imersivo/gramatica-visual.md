# Gramática visual do modo de assistir

A cena só mostra o que a execução gravou. Quando o rastro não diz o que aconteceu, o passo aparece como ele é.

## As ações

| O que o programa fez | O que se vê | De onde sai |
|---|---|---|
| Criou um vetor ou uma tabela | Os números saem do código e cada um vai para a casa dele | a variável nova e o conteúdo dela |
| Mudou o índice do laço | `i` ou `j` anda pela borda, e o ponto verde vai junto | a variável que o código usa como índice |
| Comparou | As duas peças vêm para a frente, os valores saem delas e se encontram: `5 > 2`. Em cima de cada valor fica o nome dele no código. Depois aparece Sim ou Não | as casas lidas e a conta da linha |
| Somou numa variável | A casa sobe, o valor voa para a conta `3 + 5 = 8`, e o resultado cai na caixa da variável | a casa lida, o valor velho e o novo |
| Trocou dois valores | A primeira coluna sai do lugar e fica erguida com o nome da variável (`aux`). A outra passa por baixo dela, em verde. A primeira desce no lugar vago | três atribuições seguidas em que a leitura, a escrita e os valores fecham uma troca. Se não fecham, cada uma aparece sozinha |
| Chamou uma função | A chamada se solta da conta e desce um andar. Na conta fica um vão. Os andares de cima vão para o fundo, menores | a pilha de chamadas |
| Voltou de uma função | O valor sobe e entra no vão. A conta se resolve e o andar de baixo cai. No fim aparece o que cada chamada devolveu | a conta da linha que chamou |
| Criou um objeto ligado a outros | O nó aparece no lugar dele, já com as linhas | os campos do objeto |
| Andou pela árvore | O nome da variável desce pela linha. O que não dá mais para alcançar escurece e a câmera fecha no que sobrou | os nós alcançáveis a partir da variável |
| Decidiu com `e`, `ou` ou uma função | A condição aparece inteira, com os valores no lugar dos nomes, e depois Sim ou Não | a conta da linha |
| Pôs ou tirou de uma estrutura | A peça entra ou sai por onde a estrutura deixa: a pilha por cima, a fila pelas pontas | o desenho da estrutura antes e depois |
| Mudou uma ligação | A ponta da seta anda de um objeto para o outro | os campos do objeto |
| Andou por um grafo | O vértice em que o programa está acende, o vizinho que ele olha fica cheio, e a ligação entre os dois fica verde. Os que já passaram ficam marcados, com as ligações por onde foram alcançados | o valor das variáveis: anda no grafo quem só guarda nome de vértice |
| Chamou uma função anônima | Os parâmetros ficam num quadro à parte, e cada chamada traz valores novos | cada passo no corpo dela é uma chamada |
| Leu letras de um texto | O texto abre em casas, uma letra em cada, com os índices embaixo | `palavra[i]` no código e o valor de `i` |
| Escreveu na saída | A linha é digitada na tela. No fim ficam as últimas | a saída gravada |
| Parou com erro | A cena para na linha e diz o motivo. O índice que saiu dos limites aparece com o valor dele | o erro da execução |

## As cores

- **Cheio (claro no escuro, escuro no claro):** está em uso agora.
- **Verde cheio:** acabou de mudar.
- **Verde leve:** já entrou na conta ou já foi visitado.
- **Apagado:** não dá mais para chegar ali.
- **Tracejado:** lugar vago ou valor que ainda não chegou.
- **Ponto verde:** onde o programa está.

## O ritmo

A primeira vez de cada coisa é devagar. O que se repete igual anda mais depressa, sem sumir. Os passos que não mudam nada na tela não viram cena.

## O cenário

É escolhido pelos dados, nunca pelo nome do programa. Uma tabela sozinha, um vetor de números sozinho, uma árvore de objetos sozinha e as chamadas sem estrutura têm cenário próprio. Todo o resto usa o cenário geral:

- cada estrutura é um bloco, com o nome que tem no código;
- listas, árvores, tabelas hash, heaps, grafos e as outras formas conhecidas aparecem com o mesmo desenho do passo a passo, com o reconhecimento de lá (`painel_da_cena`, no núcleo);
- os outros objetos viram nós ou cartões ligados por setas;
- variáveis simples ficam em caixas;
- as funções abertas ficam numa linha no alto;
- sem variável nenhuma, aparece a saída.

## O que não cabe

- **Programa comprido:** vai em trechos de uns 1.200 passos. A tela diz em qual está, e o seguinte entra sozinho.
- **Estrutura enorme:** aparece a parte em uso, com o aviso de quais posições são.
- **Muitas estruturas:** as que as linhas de agora usam ficam grandes. As outras viram uma linha com o nome e os valores, e voltam quando o programa mexe nelas.
- **Verdadeiro e falso numa casa:** aparecem como V e F. Nas variáveis e na legenda, por extenso.
- **Lista ligada num telefone:** desce a tela, um nó embaixo do outro, com os nomes do lado.
- **Nomes de índices em casas vizinhas:** ficam em fileiras diferentes, sem encostar.
- **Muitas chamadas abertas:** ficam as seis de baixo, e quantas esperam em cima.
- **Cena maior que a tela:** a câmera vai até o que está em uso. No fim ela mostra tudo.
- **Nome que ficaria cortado ou encoberto:** o nome de uma variável num vértice ou num objeto procura lugar livre em volta dele. A câmera abre até caber tudo. Na cena maior que a tela, o que passaria pela beira some.
- **Variável escrita num vértice:** não repete o valor numa caixa.
- **Frase comprida:** diminui até caber em duas linhas.

## No editor e na landing

A cena é a mesma. O tamanho das letras, a margem e o aumento saem de `letras.ts`, e nenhum dos dois passa ajuste próprio para a tela cheia. `web/testes/editor-e-landing.mjs` abre os sete programas da landing dos dois jeitos, no computador e no telefone, no claro e no escuro, e falha se uma imagem for diferente da outra.
