# Compatibilidade

**Um programa que roda na 1.0 roda em toda versão 1.x, e escreve a mesma coisa.** O professor pode preparar a lista do semestre em fevereiro e atualizar o Gandr em maio.

## O que está garantido

- **A linguagem.** Um programa que a 1.0 aceita sem erro continua aceito, com o mesmo resultado. Vale para a sintaxe, os tipos, as regras da conta (`7 / 2` é `3`) e os níveis (`#nivel algoritmos1`).
- **A biblioteca.** Funções, métodos e módulos continuam com o mesmo nome, os mesmos parâmetros e o mesmo resultado.
- **Os códigos de erro.** O E2001 de hoje é o E2001 da 1.9, e `gandr explicar E2001` continua respondendo.
- **Os exercícios.** O formato do banco e do corretor é lido por toda 1.x, com a mesma nota.
- **Os comandos.** Os comandos e as opções do `gandr` continuam com o mesmo nome e o mesmo sentido.

## O que pode mudar numa 1.x

- **Entram coisas novas**: funções, módulos, comandos e recursos da linguagem. Uma palavra nova só passa a ter significado especial onde o programa antigo não podia usá-la.
- **As mensagens melhoram.** O texto de um erro ou de um aviso pode mudar; o código, não. O corretor compara a saída do programa, então isso não mexe em nota.
- **Aparecem avisos novos.** Aviso não impede o programa de rodar.
- **A velocidade, o uso de memória e a aparência do editor.**
- **Os desenhos** de `desenhar` e dos diagramas, que são para olhar, e não para comparar.

Há duas exceções, e as duas aparecem com destaque nas [notas das versões](../CHANGELOG.md): uma falha de segurança, e um defeito em que o Gandr fazia diferente do que a [especificação](especificacao.md) diz.

## Como algo sai da linguagem

1. Uma versão 1.x passa a avisar, com o que usar no lugar. O programa continua rodando igual.
2. O aviso fica por pelo menos uma versão inteira. Se ele chega na 1.4, passa por toda a 1.4 e pelas seguintes.
3. A remoção só acontece na 2.0, e o `gandr migrar` faz a troca nos arquivos. `gandr migrar pasta/ --mostrar` mostra antes o que vai mudar.

## O que confere isso

A pasta [`compatibilidade/1.0`](../compatibilidade/1.0) guarda uma cópia parada de 456 programas da 1.0, com a saída de cada um. O CI roda todos a cada envio, no Linux, no macOS e no Windows, e uma versão nova só sai com todos passando:

```sh
cargo test -p gandr_cli --test compatibilidade
```

Esses arquivos não são editados: a soma deles fica no arquivo `LACRE`, e o teste acusa qualquer mudança. Quando um programa deixa de passar, quem muda é a linguagem. Programas de turmas de verdade entram no conjunto da versão seguinte, com autorização e sem o nome do aluno.

## Antes da 1.0

A 0.2.0 não tinha essa promessa. `gandr migrar` põe o `;` que faltava e recupera quase todos os programas dela. As [notas da 1.0.0](lancamentos/v1.0.0.md) dizem o que muda.
