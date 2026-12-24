# Gramática visual do modo de assistir

Prévia de 24/12/2026, para aprovar o jeito antes de valer no editor.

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
| Escreveu na saída | A linha é digitada embaixo | a saída gravada |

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

É escolhido pela estrutura, nunca pelo nome do programa: tabela, colunas (vetor de números), árvore (objeto com dois campos da mesma classe) ou andares (chamadas sem estrutura).

## O que falta no rastro do editor

A prévia usa um exportador com três acréscimos. O editor precisa deles para mostrar o mesmo:

1. **A conta de cada chamada que volta.** `viagem_partes` só dá a da linha mais de fora. Em `fatorial(5)`, as contas `2 * 1`, `3 * 2` e `4 * 6` não chegam à página.
2. **Os objetos lidos e escritos no passo.** `retrato.usos.objetos` já existe no Rust, mas não vai no JSON do passo.
3. **A conta dentro de `enquanto var` e `se var`.** Vem vazia, porque `percorrer` (`lsp/acoes.rs`) não entra nesses dois blocos. É um defeito que já existe no editor de hoje, na conta por partes.
