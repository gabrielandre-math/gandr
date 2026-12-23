# Uma semana com uma turma pequena

Um roteiro de cinco dias para ver o Gandr na mão de quem está aprendendo, antes
de lançar para todos. Serve para qualquer professor que queira experimentar a
linguagem com um grupo.

## Antes de começar

- **Alunos:** de 5 a 10, com pelo menos 3 que nunca programaram e 2 que já
  usaram VisuAlg ou Portugol.
- **Permissão:** peça para guardar os programas, sem nome, e diga para que
  servem.
- **Onde rodar:** o jeito mais curto é o editor web, que não instala nada. Se
  quiser ver as entregas e as notas, use o [pacote de turmas](turmas.md): cada
  resposta entregue fica guardada na pasta `entregas`.
- **Exercício por link:** abra o exercício no editor e use "Copiar link". Quem
  toca no link cai direto nele, no computador ou no celular.
- **Teste na véspera, na sala:** abra o editor num computador do laboratório e
  no celular de alguém, e rode o programa do dia 1. Se a rede separa os
  aparelhos, o pacote de turmas não funciona nela.
- **Tempo:** 50 minutos por dia, com 10 de explicação e 40 de prática.

## Os cinco dias

| Dia | Tarefa | No banco de exercícios | O que anotar |
|---|---|---|---|
| 1 | Perguntar o nome e a idade | Saudação | minutos até rodar e onde pediram ajuda |
| 2 | Média de duas notas, aprovado ou reprovado | Situação do aluno | cada mensagem de erro e se resolveram sozinhos |
| 3 | Tabuada, e soma até digitar zero | Tabuada; Soma até o zero | laços sem fim e se acharam o botão Parar |
| 4 | Maior e menor de um vetor, com o passo a passo | Maior e menor de uma lista | se explicam o painel de memória |
| 5 | Jogo de adivinhação, e reabrir o programa do dia 1 | (seção 5.6 do livro) | código perdido e vontade de continuar |

Escreva a tarefa no quadro, sem mostrar a resposta. Quando alguém travar, fique
em silêncio nos primeiros 3 minutos e copie a mensagem que está na tela: é ela
que está sendo testada, não o aluno.

### Dia 1

Mostre só `escreva` e `leia`. O aluno faz o resto.

```gandr
var nome = leia("Seu nome: ");
var idade = leia.inteiro("Sua idade: ");
escreva("Olá, ${nome}! Ano que vem você faz ${idade + 1}.");
```

### Dia 2

```gandr
var nota1 = leia.real("Primeira nota: ");
var nota2 = leia.real("Segunda nota: ");
var media = (nota1 + nota2) / 2;
escreva("Média: ${media}");
se media >= 6 {
    escreva("Aprovado");
} senao {
    escreva("Reprovado");
}
```

Peça que rodem com 7 e 4,5. A nota com vírgula é um bom teste: na entrada vale
`4,5` e `4.5`; no código, só com ponto.

### Dia 3

```gandr
var n = leia.inteiro("Tabuada de: ");
para i de 1 ate 10 {
    escreva("${n} x ${i} = ${n * i}");
}
```

```gandr
var soma = 0;
var n = leia.inteiro("Número (0 para parar): ");
enquanto n != 0 {
    soma += n;
    n = leia.inteiro("Número (0 para parar): ");
}
escreva("Soma: ${soma}");
```

Peça para trocarem `n != 0` por `n == n` e rodarem de novo. Quem acha o botão
Parar sem ajuda conta como acerto.

### Dia 4

```gandr
var numeros = [7, 3, 9, 1, 5];
var maior = numeros[0];
var menor = numeros[0];
para cada n em numeros {
    se n > maior {
        maior = n;
    }
    se n < menor {
        menor = n;
    }
}
escreva("Maior: ${maior}, menor: ${menor}");
```

Todos abrem o Passo a passo. Escolha um aluno por vez e pergunte: "o que `maior`
vale agora, e por que mudou?"

### Dia 5

```gandr
importar aleatorio;

var segredo = aleatorio.inteiro(1, 100);
var tentativas = 0;
var palpite = 0;
enquanto palpite != segredo {
    palpite = leia.inteiro("Seu palpite, de 1 a 100: ");
    tentativas += 1;
    se palpite < segredo {
        escreva("É maior.");
    } senao se palpite > segredo {
        escreva("É menor.");
    }
}
escreva("Acertou em ${tentativas} tentativas!");
```

Nos 10 minutos finais, cada um reabre o programa do dia 1 e recebe, no papel, o
programa abaixo, para dizer o que ele escreve antes de rodar. A resposta é 6.

```gandr
var x = 3;
var total = 0;
enquanto x > 0 {
    total += x;
    x -= 1;
}
escreva(total);
```

## Ficha de cada aluno

Uma por aluno, com um número no lugar do nome.

| | Dia 1 | Dia 2 | Dia 3 | Dia 4 | Dia 5 |
|---|---|---|---|---|---|
| Minutos até rodar | | | | | |
| Erros que apareceram | | | | | |
| Resolvidos sozinho, em até 3 tentativas | | | | | |
| Pediu ajuda em | | | | | |
| Mensagem que confundiu (copie) | | | | | |
| Perdeu código ou a tela travou? | | | | | |

## No fim da semana

| Meta | Como contar |
|---|---|
| 8 em cada 10 rodam o primeiro programa em até 10 minutos, sem ajuda | linha 1 da ficha, dia 1 |
| 7 em cada 10 erros resolvidos sozinhos em até 3 tentativas | linha 3 dividida pela linha 2, a turma toda |
| Nenhum código perdido e nenhuma tela travada | última linha |
| Cada um explica o que um programa curto escreve antes de rodar | dia 5 |

Junte as mensagens que confundiram e os programas que as causaram: cada par vira
um teste em `crates/gandr_cli/tests/erros_de_iniciante.txt`. Só vale lançar
depois que as metas baterem e cada defeito encontrado tiver sido corrigido.
