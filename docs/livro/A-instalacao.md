# Apêndice A. Instalação e primeiros comandos

> **Objetivos.** Instalar o Gandr, rodar o primeiro programa e conhecer os
> comandos que você vai usar durante o curso.

## A.1 Sem instalar nada

O jeito mais rápido de começar é o [editor web](https://gabrielandre-math.github.io/gandr/editor/):
abra a página, escreva e aperte **Executar**. Ele roda inteiro no navegador,
com a versão mais nova da linguagem, e traz este livro e os exercícios. O
apêndice B mostra a tela.

## A.2 Instalar

Os instaladores ficam na [página de lançamentos](https://github.com/gabrielandre-math/gandr/releases/latest).

- **Windows 10 e 11:** baixe o arquivo que termina em `Windows.exe`, abra e
  avance até o fim. Ele instala o editor e o comando `gandr` do terminal, e não
  pede senha de administrador.
- **Mac:** abra o Terminal, cole a linha abaixo e aperte Enter. Ela instala o
  editor e o comando `gandr`.
- **Linux:** o editor vem em `.deb` (Ubuntu, Debian e Mint), em `.rpm` (Fedora)
  e em `.AppImage`, que roda sem instalar. Para ter o comando `gandr`, cole a
  linha abaixo no terminal.

```sh
curl -fsSL https://raw.githubusercontent.com/gabrielandre-math/gandr/main/instalar.sh | sh
```

Para atualizar, instale a versão nova por cima. Os seus programas continuam no
computador. A 0.2.0, mais antiga, não roda parte dos programas deste livro.

Para compilar a partir do código-fonte, você precisa do Rust estável
(instalado com o `rustup`, a partir do site oficial da linguagem Rust). O
próprio `cargo` baixa o resto, e a primeira compilação leva alguns minutos:

```sh
git clone https://github.com/gabrielandre-math/gandr.git
cd gandr
cargo build --release
./target/release/gandr exemplos/ola.gandr
```

Para ter o comando `gandr` disponível em qualquer pasta:

```sh
cargo install --path crates/gandr_cli
gandr --versão
```

## A.3 O primeiro programa

Crie um arquivo `ola.gandr` com qualquer editor de texto:

```gandr
escreva("Olá, mundo!");
```

```saida
Olá, mundo!
```

e rode com `gandr ola.gandr`. O nome do arquivo pode ter acentos; o código
precisa estar em UTF-8, que é o padrão de todos os editores modernos.

Um programa que lê dados do teclado funciona do mesmo jeito. Para não digitar
a entrada toda vez, guarde-a num arquivo e use `--entrada`:

```gandr
var nome = leia("Seu nome: ");
var idade = leia.inteiro("Sua idade: ");
escreva("${nome} fará ${idade + 1} anos no próximo aniversário.");
```

```entrada
Marina
19
```

```saida
Seu nome: Sua idade: Marina fará 20 anos no próximo aniversário.
```

```sh
gandr executar aniversario.gandr --entrada dados.txt
```

## A.4 Os comandos do dia a dia

| Comando | Para quê |
|---|---|
| `gandr programa.gandr` | executar |
| `gandr executar programa.gandr --entrada dados.txt` | executar lendo a entrada de um arquivo |
| `gandr verificar programa.gandr` | só procurar erros, sem executar |
| `gandr executar programa.gandr --passo-a-passo` | andar pela execução, vendo variáveis e memória |
| `gandr rastrear programa.gandr` | ver cada passo explicado em texto |
| `gandr formatar programa.gandr` | arrumar o recuo e os espaços no estilo padrão |
| `gandr explicar E2001` | explicação longa de um código de erro (apêndice D) |
| `gandr ajuda texto.dividir` | documentação de uma função, método ou palavra-chave |
| `gandr testar` | rodar os arquivos `*.teste.gandr` da pasta |
| `gandr livro` | este livro, no terminal |
| `gandr` ou `gandr repl` | modo interativo |

## A.5 O modo interativo

Sem argumentos, `gandr` abre o modo interativo: cada linha é executada na hora
e o valor das expressões aparece em seguida. É o lugar para testar uma ideia
rápida.

```texto
>> var x = 3
>> x * 14
42
>> "banana".maiúsculo()
"BANANA"
>> :tipo [1, 2, 3]
inteiro[]
>> :sair
```

Os comandos começados por dois-pontos são do próprio modo interativo:
`:tipo`, `:memoria`, `:erro` (explica o último erro), `:ajuda nome`,
`:limpar` e `:sair`.

## A.6 O livro no terminal

`gandr livro` lista os capítulos; `gandr livro 7` (ou `gandr livro vetores`)
mostra um capítulo; `gandr livro buscar recursão` diz em que capítulos um termo
aparece. Todo o código deste livro é executado pelos testes automáticos do
projeto, então as saídas mostradas são exatamente as que o Gandr produz.

## Resumo

- Compile com `cargo build --release` ou instale com `cargo install --path
  crates/gandr_cli`.
- `gandr arquivo.gandr` executa; `--entrada` lê de um arquivo.
- `verificar`, `explicar`, `ajuda` e o modo interativo ajudam a entender o que
  está acontecendo.
