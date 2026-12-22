# Compilação: executável, C e bibliotecas nativas

O Gandr roda programas numa máquina virtual própria (`gandr programa.gandr`). Este guia mostra três caminhos para levar um programa para fora dela:

- `gandr compilar programa.gandr` gera um **executável autocontido**, que roda em outra máquina sem o Gandr instalado;
- `gandr compilar programa.gandr --para c` traduz o programa para **C legível**, uma função de C para cada função do Gandr;
- blocos `externo` chamam funções de **bibliotecas nativas** (a libc, a libm ou uma biblioteca sua), sem nenhuma dependência extra.

## Executável autocontido

```
gandr compilar programa.gandr                 # grava ./programa (programa.exe no Windows)
gandr compilar programa.gandr -o calculadora  # outro nome
gandr compilar programa.gandr --permitir-ffi  # o executável pode usar blocos externo
./programa argumento1 argumento2              # os argumentos vão para sistema.argumentos()
```

O executável é uma cópia do próprio `gandr` com o programa anexado no fim do arquivo. A carga leva o bytecode de todos os arquivos do programa (módulos do projeto e pacotes incluídos) e o texto de cada um, para que os erros de execução mostrem o trecho, a linha e a coluna como no `gandr` de sempre. Depois da carga vem um trailer de 64 bytes:

```
[runtime][carga][GANDREXE][versão][tamanho da carga][SHA-256 da carga][zeros]
```

Ao iniciar, o runtime procura o trailer no fim do próprio arquivo. Se achar, confere a soma, a versão do formato e a impressão digital da biblioteca padrão (a ordem das funções nativas que o bytecode usa) e executa a carga direto. Um arquivo alterado ou cortado, ou uma carga de outra versão do Gandr, dá o erro E4110 em vez de executar algo errado. Sem trailer, o binário é o `gandr` normal.

O formato do bytecode é versionado (`gandr_bytecode::serial`, constante `VERSAO_FORMATO`) e o teste `ida_e_volta_em_toda_a_conformidade` grava e lê de volta todos os programas da conformidade, executando o que foi lido. O código rápido da máquina (superinstruções e caches inline) não vai no arquivo: ele é derivado do bytecode na primeira execução de cada função, então o executável roda tão rápido quanto `gandr programa.gandr` (o laço de `benchmarks/laco_enquanto.gandr` leva cerca de 0,4 s nos dois).

### Outros sistemas

O executável é feito para o sistema do `gandr` que o gerou (`--alvo atual`, o único alvo). Para gerar um executável de outro sistema, baixe o `gandr` daquele sistema e use-o como runtime:

```
gandr compilar programa.gandr --runtime gandr-windows.exe -o programa.exe
gandr compilar programa.gandr --runtime gandr-macos -o programa-mac
```

O formato do runtime (ELF, Mach-O ou PE) é reconhecido pelos primeiros bytes; com um runtime do Windows, o nome ganha `.exe`.

### macOS: assinatura ad hoc

Nos processadores Apple, o macOS só roda binários assinados, e anexar a carga invalida a assinatura do runtime. Por isso, num runtime Mach-O, a carga entra no fim do segmento `__LINKEDIT` (o cabeçalho é ajustado e a assinatura antiga sai), e o executável precisa ser assinado de novo. No macOS, `gandr compilar` roda sozinho:

```
codesign -s - -f programa
```

Gerando para macOS em outro sistema (com `--runtime`), o comando aparece como aviso e deve ser rodado no Mac antes de executar o programa. A assinatura ad hoc (`-s -`) não precisa de certificado; para distribuir fora da sua máquina sem o aviso do Gatekeeper, assine com o seu certificado de desenvolvedor no lugar de `-`.

## Back-end C

```
gandr compilar programa.gandr --para c                  # grava programa.c
gandr compilar programa.gandr --para c -o saida.c
gandr compilar programa.gandr --para c --construir      # grava programa.c e compila ./programa
CC=clang gandr compilar programa.gandr --para c --construir
```

Com `--construir`, o C é compilado com `cc -std=c99 -O2 ... -lm` (ou o compilador da variável `CC`); sem compilador na máquina, o arquivo `.c` fica pronto e o erro explica o que instalar. O C gerado é C99 puro, compila sem avisos com `-Wall -Wextra -pedantic` e não depende de nada além da biblioteca padrão do C.

O arquivo tem três partes: o apoio (tipos, aritmética conferida, escrita de valores, `leia` e os erros de execução, comentado), as funções do programa, cada uma com o nome do Gandr (sem acentos) e um comentário com a linha do fonte antes de cada instrução, e o `main` com o código do topo do arquivo:

```c
/* 1: função fatorial(n: inteiro): inteiro */
static int64_t fatorial(int64_t n) {
    /* 2: se n <= 1 { retorna 1 } */
    if (n <= 1) {
        return 1;
    }
    /* 3: retorna n * fatorial(n - 1) */
    return gd_mul_i(n, fatorial(gd_sub_i(n, 1, "conta.gandr:3:26")), "conta.gandr:3:13");
    gd_falhar("E3099", "conta.gandr:1:1", "a função terminou sem retornar");
}
```

Uma classe vira uma `struct`, e o método, uma função que recebe o objeto. O polimorfismo fica à vista: quando uma filha redefine o método, a chamada passa por uma função que olha a classe do objeto.

```c
struct Circulo {
    Forma mae;
    double raio;
};

/* chama o `area` da classe do objeto */
static double Forma_area_do_objeto(Forma *isto) {
    switch (((gd_objeto *)isto)->classe) {
    case GD_Retangulo:
        return Retangulo_area((Retangulo *)isto);
    case GD_Circulo:
        return Circulo_area((Circulo *)isto);
    }
    /* ... */
}
```

### O subconjunto

| Recurso | Em C |
|---|---|
| `inteiro`, `real`, `logico` | `int64_t`, `double`, `bool` |
| `caractere`, `texto` | `gd_car` (código Unicode), `gd_texto` (UTF-8, `const char *`) |
| vetores desses tipos, vetores de vetores | `gd_vetor *` (elementos numa união de 8 bytes) |
| `+ - * /` de inteiros, `%`, `**` | funções `gd_soma_i` etc., que dão E3001 no estouro, como a máquina virtual |
| `/` com um lado real (E3002 na divisão por zero), comparações encadeadas, `e`, `ou`, `nao`, ternário | expressões de C |
| interpolação `"${x}"` e `"${x:.2}"` | `gd_juntar` com a mesma escrita de valores |
| `se`/`senao`, `enquanto`, `faça ... enquanto`, `repita ... ate` | `if`, `while`, `do ... while` |
| `para i de a ate b passo p`, `para i em a..b`, `para cada` em vetor e texto, `para` estilo C | `for` (passo zero dá E3006) |
| `escolha` com valores e faixas, `sustar`, `continua`, rótulos | cadeia de `if`, `break`, `goto` para o fim do laço |
| funções, recursão, valores padrão literais, argumentos nomeados | funções `static`, com os argumentos na ordem dos parâmetros |
| `a, b = b, a % b` | os valores em temporários, depois as atribuições |
| `afirme` | E3040 com a mesma mensagem |
| `escreva` (com `separador:` e `fim:`), `leia`, `leia.inteiro`, `leia.real` | apoio em C, com as mesmas mensagens de repetição |
| `tamanho`, `texto`, `inteiro`, `real`, `absoluto`, `raiz`, `potencia`, `maximo`, `minimo`, `caractere`, `vetor(n, valor)` | apoio em C |
| `matematica`: `pi`, `e`, `infinito`, `seno`, `cosseno`, `tangente`, `log`, `log10`, `exp`, `piso`, `teto` | `math.h` |
| métodos de vetor: `tamanho`, `vazio`, `adicionar`, `removerUltimo`, `primeiro`, `ultimo`, `trocar`, `contem` | apoio em C |
| métodos de texto: `tamanho`, `vazio`, `repetir`, `maiusculo`, `minusculo`, `contem`, `comecaCom`, `terminaCom` | apoio em C |
| classes, `construtor`, `isto`, `novo`, visibilidade | uma `struct` por classe, e cada método uma função com `isto` no primeiro parâmetro |
| `herda`, `super`, `abstrata`, `interface` | a `struct` da filha começa com a da mãe; a chamada de um método redefinido passa por uma função com um `switch` na classe do objeto |
| membros `estatico`, `obter`, `definir`, sobrecarga | variáveis globais e funções com o nome da classe na frente |
| objetos opcionais (`No?`), `nulo`, `!`, `??`, `é`, `==` entre objetos | ponteiros, com E3010 ao usar um objeto nulo |
| `escreva` de um objeto | o `paraTexto` da classe, ou `<Conta #1>` |
| `falhar ErroDeValor("...")` | E3050, que termina o programa |
| `==` entre vetores, `tipo de` em tipos básicos | comparação item a item gerada; o nome do tipo |

Os erros de execução saem como na máquina virtual: `erro[E3007]: ...` com o arquivo, a linha e a coluna, e o programa termina com o código 2.

O que fica de fora dá um diagnóstico com código e o trecho, e nenhum arquivo é gravado:

- **E4101**, construção fora do subconjunto: classes genéricas, de erro ou com `mescla`, operadores redefinidos, registros, enumerações, dicionários, conjuntos, tuplas, opcionais que não são objetos, funções anônimas e funções guardadas em variáveis, funções dentro de funções, genéricos, decoradores, exceções (`tente`), módulos do programa e pacotes (os módulos padrão podem ser importados), `externo`, fatias, compreensões e laços como valor;
- **E4102**, tipo sem representação em C (`qualquer`, `inteiro?`, `dicionario<...>`, tuplas, funções);
- **E4103**, função ou método da biblioteca que ainda não tem versão no apoio em C.

Nesses casos, `gandr compilar programa.gandr` (sem `--para c`) gera o executável com a linguagem inteira.

Diferenças conhecidas, todas documentadas no próprio apoio: textos, vetores e objetos nunca são liberados (o C gerado serve para programas que rodam e terminam); `tamanho` de um texto conta códigos Unicode, não grafemas, então uma letra com acento combinante conta como duas; `maiusculo` e `minusculo` tratam as letras ASCII e as acentuadas do Latin-1 (o português inteiro), não todo o Unicode; a mensagem de `afirme` só é calculada quando a asserção falha.

O teste `conformidade_no_subconjunto_compila_e_roda_igual` traduz todos os programas da conformidade que não terminam em erro, compila os que cabem no subconjunto com o `cc` do sistema, roda cada um com o `.entrada` e compara a saída com o `.saida`. Sem compilador de C, a compilação é pulada com um aviso e só a tradução é conferida. Hoje 118 programas cabem no subconjunto e dão a mesma saída.

## Bibliotecas nativas (`externo`)

Um bloco `externo` declara funções de uma biblioteca nativa com os tipos do Gandr; depois, elas são chamadas como funções comuns:

```gandr
externo "m" {
    funcao cos(x: real): real;
    funcao pow(base: real, expoente: real): real;
}
externo "c" {
    funcao strlen(s: texto): inteiro;
    funcao abs(x: inteiro32): inteiro32;
}

escreva(cos(0.0), pow(2.0, 10.0));   // 1.0 1024.0
escreva(strlen("olá, mundo"));       // 11 (bytes em UTF-8)
escreva(abs(-42));                   // 42
```

```
gandr executar programa.gandr --permitir-ffi
gandr compilar programa.gandr --permitir-ffi
```

### Tipos

| Gandr | C | Observação |
|---|---|---|
| `inteiro` | `long long` (64 bits) | |
| `inteiro32` | `int` | um valor fora de -2147483648 a 2147483647 dá E3122 |
| `real` | `double` | |
| `logico` | `int` (0 ou 1) | |
| `texto` | `const char *` (UTF-8, terminado em zero) | um texto com o caractere nulo no meio dá E3122; um retorno nulo vira `""` |
| `vazio` (retorno) | `void` | |

Cada função vai até 6 parâmetros. Valores padrão, parâmetros variádicos, genéricos e outros tipos (vetores, ponteiros, estruturas, funções de retorno) dão E2190 ou E2191 na verificação, com a explicação no `gandr explicar`. A chamada não usa libffi: uma tabela fixa, gerada por macro, cobre as combinações de inteiros e reais nos registradores, como as convenções de chamada da x86-64 e da ARM64 permitem.

### Nome da biblioteca

| Nome | Linux | macOS | Windows |
|---|---|---|---|
| `"c"` | `libc.so.6` | `/usr/lib/libSystem.B.dylib` | `ucrtbase.dll`, `msvcrt.dll` |
| `"m"` | `libm.so.6` | `/usr/lib/libSystem.B.dylib` | `ucrtbase.dll`, `msvcrt.dll` |
| `"contas"` | `libcontas.so`, `contas.so` | `libcontas.dylib`, `/usr/local/lib/...`, `/opt/homebrew/lib/...` | `contas.dll`, `libcontas.dll` |
| `"./libcontas.so"` (com barra ou extensão) | o caminho como está | o caminho como está | o caminho como está |

A biblioteca é aberta (`dlopen`, ou `LoadLibraryW` no Windows) quando o bloco `externo` é executado; biblioteca não encontrada dá E3121 com o motivo do sistema, e função ausente também.

### Segurança

Uma função nativa pode fazer qualquer coisa que o processo pode, então chamar bibliotecas nativas é recusado por padrão: sem permissão, o bloco `externo` dá E3120 ao executar. A permissão vem de `--permitir-ffi` (em `gandr executar` e em `gandr compilar`, que grava a permissão dentro do executável) ou do `pacote.toml` do projeto:

```toml
[permissões]
ffi = true
```

No ambiente isolado (corretor, testes, editor web) a permissão nunca vale, nem com a opção.
