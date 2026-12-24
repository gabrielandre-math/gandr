# 08. Especificação da nova linguagem (versão 0.1, proposta)

> Esta é a especificação de referência do Gandr. O comando é `gandr` e os arquivos usam a extensão `.gandr`. O que já roda está marcado no README; o resto descreve as fases seguintes do plano.

Objetivo: uma linguagem em português para ensinar Algoritmos, Programação Orientada a Objetos e Estruturas de Dados a universitários, que cubra tudo o que a outra linguagem oferece (relatórios 01 a 06) e corrija o que nela atrapalha o ensino. Cada decisão abaixo diz, quando relevante, o que a outra linguagem faz e por que o Gandr faz diferente.

## 1. Princípios de projeto

1. **O aluno sempre entende o que aconteceu.** Todo erro tem código fixo, linha e coluna, trecho sublinhado, explicação em português e, quando dá, sugestão de correção. Nada do sistema hospedeiro vaza (na outra linguagem vazam `TypeError`, `true`, `[object Object]` e a pilha do JavaScript).
2. **Uma regra para cada coisa.** Uma regra de veracidade, uma igualdade, uma inferência de tipos, a mesma cadeia de análise na CLI, no editor web e no VS Code (na outra linguagem as três ferramentas dão respostas diferentes para o mesmo programa).
3. **O que se ensina é o que roda.** `inteiro` é inteiro de verdade, estouro é detectado, recursão infinita gera "estouro de pilha" com explicação, o depurador tem a mesma semântica da execução normal (na outra linguagem os fechamentos ficam desligados ao depurar).
4. **A memória é visível.** Pilha, montão, objetos e referências podem ser vistos a cada passo, para frente e para trás.
5. **A linguagem cresce com a disciplina.** Níveis liberam recursos aos poucos (Algoritmos 1, Algoritmos 2, POO, Estruturas de Dados, Completo).
6. **Português de verdade.** Palavras com e sem acento são equivalentes, e a forma oficial (mensagens, ajuda, documentação) é sem acento e sem cedilha (`funcao`, `senao`); formas imperativa e infinitiva são aceitas (configurável), mensagens com concordância correta.
7. **Rápida o bastante para Algoritmos.** Entradas de 10^6 elementos rodam em tempo razoável (a outra linguagem usa um `await` por nó da árvore e ordenação O(n²) na biblioteca).

## 2. Léxico

### 2.1 Arquivo e codificação
- Código-fonte em UTF-8. Fim de linha `\n` ou `\r\n`.
- Identificadores: letras Unicode (inclui acentuadas e `ç`), dígitos e `_`, sem começar por dígito. Normalização NFC antes de comparar, para que `acao` digitado de formas diferentes seja o mesmo nome.
- `;` fecha cada instrução simples, como em C# e Java: declaração (`var`, `const`), expressão, atribuição, `retorna`, `produzir`, `pare`, `continua`, `falhar`, `importar`, `exportar` de valor, `++`/`--`, asserções e campos de classe. Blocos (`se`, `enquanto`, `para`, funções, classes) não levam `;` depois da `}`. Sem `;` o analisador dá E1011 apontando o fim da instrução; a correção rápida e `gandr migrar` põem o `;` (o REPL e os exemplos dos comentários de documentação aceitam uma linha sem `;`). Os dialetos mantêm as próprias regras. Uma expressão continua na linha seguinte quando a linha termina em operador binário, vírgula ou parêntese, colchete ou chave aberta. Regra única e documentada (na outra linguagem `(` na linha seguinte vira chamada mas `++` não vira pós-fixo).

### 2.2 Comentários
```gandr
// comentário de linha
/* comentário de bloco /* aninhável */ */
/** comentário de documentação: @parametro, @retorna, @exemplo, @lança, @obsoleto, @veja, @complexidade */
/// comentário de documentação de uma linha (várias linhas `///` seguidas formam um só texto)
```
Comentários de documentação alimentam `ajuda()`, o passar o mouse do editor e o gerador de documentação (`gandr documentar`: uma página HTML ou Markdown por arquivo, com assinatura, parâmetros, retorno, erros, complexidade, exemplos e links de `@veja`; membros `privado` só com `--privados`); blocos `@exemplo` viram testes executáveis (como os doctests do Rust). Um comentário de documentação vale para a declaração da linha seguinte (classe, campo, método ou função; linhas de decorador `@...` no meio são puladas). Se a linha seguinte estiver em branco, o comentário não documenta nada.

### 2.3 Palavras reservadas
A forma oficial não tem acento nem cedilha (`funcao`, `senao`, `nao`, `ate`), e a forma com acento (`função`, `senão`) continua aceita. O lexador normaliza para um único token por conceito (a outra linguagem tem tokens duplicados como `FUNCAO` e `FUNÇÃO`, o que espalha `ou` pelo parser).

Os nomes embutidos também têm a forma oficial sem acento e cedilha, como no VisuAlg: tipos (`logico`), módulos (`matematica`), funções nativas e métodos (`comecaCom`), classes de erro (`ErroDeIndice`), interfaces e registros embutidos (`Comparavel`, `Reflexao`, os campos `metodos` e `comparacoes`) e o que os módulos `estruturas` e `algoritmos` declaram (`ArvoreBinariaDeBusca`, `buscaBinaria`, `minimo`). Os nomes desses dois módulos só valem assim no arquivo que importa o módulo. As formas com acento continuam valendo, e as duas podem se misturar no mesmo arquivo.

- O formatador não troca a grafia: o arquivo fica como o aluno escreveu. `gandr migrar --sem-acento` passa arquivos `.gandr` e blocos ```gandr de Markdown para a forma oficial; textos entre aspas ficam iguais.
- As mensagens de erro, a ajuda, o autocompletar e a documentação mostram a forma oficial, sem acento (`ErroDeIndice`). O nome que `tipo de` devolve continua com acento (`"lógico"`, `"dicionário"`) para não quebrar comparações já escritas, e as chaves de dicionário que a biblioteca devolve ficam como estavam.
- O acesso a um membro de classe também dispensa o acento: `req.parametro` acha o método `parâmetro` declarado num pacote, e o contrário também vale.
- Os nomes do próprio aluno valem como foram declarados: uma grafia que o arquivo declara (`var minimo`, um parâmetro `inicio: inteiro`) não vira o nome embutido. A exceção são `temProximo` e `proximo`, que a classe que implementa `Iterador` precisa ter com a grafia da interface.

| Grupo | Palavras |
|---|---|
| Declarações | `var`, `variavel`, `const`, `constante`, `fixo`, `funcao`, `classe`, `interface`, `enumeracao`, `registro`, `extensao`, `tipo` (apelido), `módulo` |
| Controle | `se`, `senao`, `entao`, `fimse`, `enquanto`, `fimenquanto`, `fazer`/`faca`, `repita`, `ate`, `para`, `fimpara`, `cada`, `de`, `em`, `passo`, `escolha`, `fimescolha`, `caso`, `padrao`/`outrocaso`, `sustar`, `continua`, `retorna`, `produzir`, `tente`, `pegue`, `finalmente`, `falhar`, `tendo`, `como` |
| POO | `novo`, `isto`, `super`, `herda`, `implementa`, `mescla`, `construtor`, `publico`, `privado`, `protegido`, `estatico`, `abstrata`/`abstrato`, `final`, `operador`, `obter`, `definir`, `estrangeira` |
| Operadores em palavra | `e`, `ou`, `nao`, `contem`, `é`, `tipo de` (locução) |
| Literais | `verdadeiro`, `falso`, `nulo` |
| Módulos | `importar`, `exportar`, `tudo` |
| E/S e utilidades | `escreva`, `leia`, `ajuda`, `assercao` |
| Paralelismo | `tarefa`, `aguardar`, `paralelo` (em `paralelo para cada`) |
| Reservadas para o futuro | `assíncrona` |

Formas infinitivas aceitas: `escrever`, `ler`, `retornar`, `escolher`, `tentar`, `pegar`, `continuar`, `importar`, `repetir`. A configuração do projeto escolhe `ambas` (padrão), `imperativa` ou `infinitiva` (a outra linguagem tem esse filtro só pela metade).

*Estado:* a diretiva `#formas imperativa`, `#formas infinitiva` ou `#formas ambas` (padrão), no topo do arquivo, faz o filtro nos pares de palavras reservadas `retorna`/`retornar`, `escolha`/`escolher`, `repita`/`repetir`, `continua`/`continuar`, `tente`/`tentar`, `pegue`/`pegar` e `faca`/`fazer`; a forma recusada dá E1023 com a outra como sugestão. `importar` só tem uma forma. `escrever` e `ler` ainda não são sinônimos de `escreva` e `leia`, e por isso ficam fora do filtro.

`quebrar` não existe (na outra linguagem é reservada e morta). O laço é interrompido com `sustar`.

*Estado:* palavras de outras linguagens e formas que o Gandr não usa têm sugestão da palavra certa: uma instrução que começa com `while`, `for`, `if`, `else`, `return`, `break`, `quebrar`, `continue`, `function`, `def`, `switch`, `try`, `catch`, `throw`, `class`, `import`, `let` e outras dá E1024 ("`while` não é palavra do Gandr", com `enquanto` como sugestão); como nome solto (`quebrar`, `continue`, `print`, `true`, `len`), o E2101 de nome não definido traz a mesma sugestão.

### 2.4 Literais
| Literal | Exemplos | Observações |
|---|---|---|
| Inteiro | `42`, `1_000_000`, `0xFF`, `0b1010`, `0o17` | separador `_` (a outra linguagem não tem) |
| Real | `3.14`, `1e3`, `2.5e-3` | |
| Inteiro grande | `123456789012345678901234567890g` | sufixo `g`; equivale ao `longo` da outra linguagem, mas sem limite |
| Texto | `"olá"`, `'olá'` | aspas simples ou duplas, como na outra linguagem |
| Texto multilinha | `"""..."""` | remove a indentação comum |
| Interpolação | `"Olá, ${nome}! Você tem ${idade + 1} anos."` | analisada na compilação, com erro de sintaxe apontando dentro do texto; escape `\$`; chaves internas permitidas (na outra linguagem a interpolação é reanalisada a cada execução e apaga chaves) |
| Texto cru | `c"C:\pasta\arquivo"` | sem escapes |
| Caractere | `` `a` `` | crase evita a ambiguidade da outra linguagem, onde `'D'` vira caractere e `'Do'` vira texto |
| Lógico | `verdadeiro`, `falso` | |
| Nulo | `nulo` | só cabe em tipo opcional `T?` |
| Vetor | `[1, 2, 3]`, `[]` | |
| Dicionário | `{"a": 1, "b": 2}`, `{:}` (vazio) | chaves de qualquer tipo comparável, não só texto |
| Conjunto | `#{1, 2, 3}` | novo |
| Tupla | `(1, "a")`, `(1,)` | sem limite de tamanho; acesso `t.0` ou por nome (`t.primeiro`) até o décimo, cobrindo Dupla a Deceto da outra linguagem |
| Intervalo | `1..10` (exclusivo), `1..=10` (inclusivo), `10..1 passo -1` | |
| Expressão regular | `r/[0-9]+/i` | a outra linguagem usa `\|\|...\|\|`, que conflita com OU e perde espaços |
| Função anônima | `funcao(x: inteiro) { retorna x * 2 }`, `(x) => x * 2` | |

### 2.5 Operadores e precedência
Da menor para a maior. Tabela única, publicada na gramática formal e testada contra o parser (a gramática ANTLR da outra linguagem está desatualizada em relação ao parser real).

| Nível | Operadores | Associatividade |
|---|---|---|
| 1 | `=`, `<-`, `+=`, `-=`, `*=`, `/=`, `\=`, `%=`, `**=`, `&=`, `\|=`, `^=`, `<<=`, `>>=`, `??=` | direita |
| 2 | `c ? a : b` | direita |
| 3 | `??` e `?:` (sinônimos, coalescência de nulo, **com curto-circuito**) | direita |
| 4 | `ou` | esquerda |
| 5 | `e` | esquerda |
| 6 | `nao` (prefixo lógico) | direita |
| 7 | `==`, `!=`, `<`, `<=`, `>`, `>=`, `em`, `nao em`, `contem`, `nao contem`, `é`, `nao é` (encadeáveis: `0 <= i < n`) | ver nota |
| 8 | `\|` | esquerda |
| 9 | `^` (ou exclusivo de bits) | esquerda |
| 10 | `&` | esquerda |
| 11 | `<<`, `>>` | esquerda |
| 12 | `..`, `..=` | nenhuma |
| 13 | `+`, `-` | esquerda |
| 14 | `*`, `/`, `%` (e `\`, forma antiga da divisão inteira) | esquerda |
| 15 | `-`, `+`, `~`, `!` (prefixos) | direita |
| 16 | `**` | direita (`-2 ** 2 = -4`) |
| 17 | `f()`, `a.b`, `a?.b`, `a[i]`, `a[i:j:k]`, `a!` (desembrulhar opcional) | esquerda |

Notas:
- **Comparações encadeadas** como Python: `0 <= i < n` significa `0 <= i e i < n`. Pertinência (`em`, `contem`) fica no mesmo nível das comparações, igual a Python (na outra linguagem `em` fica entre `e` e `==`, e `x em v == verdadeiro` dá resultado inesperado).
- `e`/`ou` são **sempre lógicos** e exigem `logico` (na outra linguagem `1 e 2` vira operação de bits e dá 0). Bits usam `& | ^ ~ << >>`, com `^` entre `&` e `|` como em C e Python.
- `!` é sinônimo de `nao` só como prefixo de expressão lógica.
- `++` e `--` existem como **instruções** (`i++`), não como expressões, para evitar `a[i++] = i` em sala. Nível Completo libera o uso em expressão com aviso.
- `<-` é atribuição alternativa (estilo pseudocódigo, como na outra linguagem e no VisuAlg).
- `/` segue C# e Java: entre dois inteiros é a divisão inteira, que corta a parte fracionária em direção a zero (`7 / 2` é 3, `-7 / 2` é -3); basta um lado real para o resultado ser real (`7.0 / 2` é 3.5). Entre `inteiroGrande` e inteiro também é divisão inteira; com `decimal`, dá decimal. Divisão inteira por zero dá E3002. A `\` herdada da outra linguagem e do VisuAlg é a forma antiga da divisão inteira: ainda é aceita, com o aviso W0113 sugerindo `/`.

## 3. Tipos

### 3.1 Tipos embutidos
| Tipo | Representação | Notas |
|---|---|---|
| `inteiro` | 64 bits com sinal | estouro gera erro E3001 "estouro de inteiro" com explicação; `inteiro.maximo`, `inteiro.minimo` |
| `int`, `long`, `short`, `byte`, `sbyte`, `ushort`, `uint` | apelidos de `inteiro` com a faixa de C# | constante fora da faixa é E2105; valor calculado fora da faixa, ao ser guardado, é E3026; `byte.maximo`, `int.minimo` |
| `float`, `double` | apelidos de `real` | `float` confere até 3.4028235e38 (E2105, E3026) e avisa W0114 para literal com mais de 7 dígitos |
| `inteiroGrande` | precisão arbitrária | cobre `longo` da outra linguagem; `longo` aceito como apelido |
| `real` | IEEE 754, 64 bits | `numero` aceito como apelido de `real` para quem vem da outra linguagem |
| `decimal` | decimal exato (28 dígitos) | para dinheiro; novo |
| `logico` | verdadeiro/falso | |
| `caractere` | um escalar Unicode | |
| `texto` | UTF-8 imutável | `tamanho()` conta grafemas (emoji e acento combinado contam 1); `bytes()` e `escalares()` existem |
| `vetor<T>` ou `T[]` | dinâmico, contíguo | |
| `dicionario<K, V>` | tabela de dispersão com ordem de inserção | |
| `conjunto<T>` | tabela de dispersão | novo |
| `(A, B, ...)` | tupla imutável | |
| `intervalo` | `1..10` | iterável, preguiçoso |
| `T?` | opcional | único lugar onde `nulo` cabe |
| `funcao(A, B): R` | tipo de função | |
| `Arquivo`, `Data`, `Duracao`, `Cronometro`, `Fracao`, `Regex`, `Correspondencia`, `Resposta`, `Conexao`, `Servidor`, `ClienteHttp`, `Tabela`, `Serie`, `Agrupamento`, `Imagem`, `Cor`, `Tartaruga`, `Tela`, `Figura` | objetos da biblioteca padrão | devolvidos pelas funções dos módulos; o nome pode ser escrito com ou sem acento e uma classe do programa com o mesmo nome tem prioridade |
| `qualquer` | dinâmico verificado em execução | ponte para código no estilo da outra linguagem |
| `vazio` | ausência de valor de retorno | |
| `nunca` | função que não retorna (ex.: sempre falha) | |

### 3.2 Regras
- **Estática com inferência local.** `var x = 3` infere `inteiro`. Parâmetros de função e propriedades de classe exigem tipo nos níveis POO em diante; em Algoritmos 1 podem ser omitidos e são inferidos pelo uso (com dica no editor mostrando o tipo inferido).
- `qualquer` desliga a verificação estática para aquele valor e a transfere para a execução. Útil para portar código da outra linguagem e para ensinar a diferença entre tipagem estática e dinâmica.
- **Conversões só explícitas**: `real(3)`, `inteiro(3.7)` (trunca, com nome claro `truncar`), `texto(42)`, `inteiro("42")` devolve `inteiro?` ou falha conforme a variante (`inteiro.de("42")` devolve opcional, `inteiro.converter("42")` falha com mensagem). Exceção: `inteiro` é promovido para `real` em operação mista (`1 + 2.5` dá `3.5`), regra única e documentada. Na outra linguagem `var x: inteiro = 3.7` passa em silêncio.
- **Veracidade:** condições de `se`, `enquanto`, `?:` e operandos de `e`/`ou`/`nao` exigem `logico`. `se lista { }` é erro E2010 com sugestão `se nao lista.vazio() { }`. (Na outra linguagem texto vazio e vetor vazio contam como verdadeiro.)
- **Igualdade:** `==` é estrutural para texto, números, tuplas, vetores, dicionários, conjuntos, registros e enumerações; para objetos de classe é identidade, a menos que a classe defina `operador ==`. `mesmo(a, b)` testa identidade sempre. As asserções de teste usam essa mesma igualdade (na outra linguagem `afirmar.igual([1,2],[1,2])` falha).
- **Nulo:** só em `T?`. Acesso seguro `a?.b`, coalescência `a ?? b`, desembrulhar `a!` (falha com E3010 se nulo), `se var x = opcional { ... }` (vincula se não nulo), e casamento de padrões. Variável `T?` não pode ser usada como `T` sem verificação (análise de fluxo estreita o tipo após `se x != nulo`).
- *Estado:* variável declarada sem valor cujo tipo não tem padrão (objeto de classe, registro ou enumeração, função, conjunto) e usada num caminho em que ainda não recebeu valor é erro E2069, por análise de fluxo: `se` sem `senao`, laço que pode não rodar e `tente` que pode falhar antes da atribuição não contam como atribuição certa; `enquanto verdadeiro` vale pelo estado nos seus `sustar`, e `faca`/`repita` rodam o corpo ao menos uma vez. Leituras dentro de funções internas não contam. Tipos com padrão (`inteiro`, `texto`, vetores...) continuam só com a dica D0002.
- **Genéricos** em funções, classes, interfaces e registros: `classe Pilha<T>`, `funcao maior<T: Comparavel>(a: T, b: T): T`. Restrições por interface. Monomorfização na compilação para bytecode não é necessária; a VM trabalha com valores etiquetados e os genéricos são verificados estaticamente.
- **Apelidos de tipo:** `tipo Matriz = real[][]`.
- **Variância:** vetores são invariantes (evita o problema clássico de covariância de arrays do Java, explicado na mensagem de erro).

Estado da implementação: o servidor de linguagem (`gandr lsp`) mostra o tipo inferido como dica no texto depois do nome de cada `var` sem tipo escrito, e o nome do parâmetro antes de cada argumento posicional. Ele também oferece correções rápidas tiradas das sugestões dos diagnósticos, lentes para executar o programa e rodar os testes (o arquivo inteiro ou um teste só), busca de símbolos em toda a pasta de trabalho e atualiza os `importar` quando um arquivo ou pasta é renomeado ou movido no editor.

### 3.3 Conversão e texto de valores
`texto(v)` e `escreva(v)` usam sempre a representação em português: `verdadeiro`, `[1, 2, 3]`, `{"a": 1}`, `(1, "a")`, `Ponto(x: 1.0, y: 2.0)` para registros, `<Cachorro #12>` para objetos sem `paraTexto()`. Nunca `true` ou `[object Object]`.

### 3.4 Estado da implementação (léxico, expressões e tipos)
- Escapes em textos e caracteres: `\n`, `\t`, `\r`, `\0`, `\\`, `\"`, `\'`, `` \` ``, `\$`, `\e` (escape, U+001B, para cores do terminal), `\xNN` (exatamente dois dígitos hexadecimais, de `\x00` a `\xFF`, o caractere U+00NN) e `\u{codigo}`. Escape incompleto ou desconhecido dá E0006.
- Identificadores aceitam marcas combinantes depois de uma letra e são normalizados para NFC pelo lexador: `me\u{301}dia` (e + acento agudo combinante) e `média` são o mesmo nome, inclusive nas palavras reservadas. A composição é feita à mão com a tabela das letras latinas acentuadas (Latin-1, Latin Extended-A, B e Additional), que cobre todo o português; marcas sem forma composta ficam como estão. Um acento combinante solto dá E0001 com sugestão.
- Operadores compostos: além de `+= -= *= /= \= %= **=`, existem `&=`, `|=`, `^=`, `<<=`, `>>=` (bits, só entre inteiros) e `??=`. `x ??= v` guarda `v` só se `x` for nulo (o alvo é avaliado uma vez e `v` só é calculado quando precisa); o alvo precisa ser opcional (E2068).
- Fatias `v[i:j:k]` em vetores, textos (por caractere) e tuplas, com as regras do Python: cada limite pode faltar (`v[:j]`, `v[i:]`, `v[::-1]`), posições negativas contam do fim, posições fora da faixa são ajustadas e uma faixa vazia dá coleção vazia. A fatia é sempre uma cópia e não pode receber atribuição (E1004). Vetor dá vetor e texto dá texto; numa tupla com limites literais o tipo é exato (`(1, "a", verdadeiro)[1:]` é `(texto, logico)`). Outros valores dão E2060 e passo zero dá E3006.
- Intervalos com passo: `1..10 passo 2` (1, 3, 5, 7, 9), `10..1 passo -1` (de 10 até 2) e `10..=1 passo -3` (10, 7, 4, 1), em `para cada` e como valor. `passo` continua palavra contextual. Com passo positivo o intervalo sobe e para antes do fim (ou no fim, com `..=`); com passo negativo desce. Um intervalo vazio na direção do passo não dá nenhum número. `tamanho()`, `paraVetor()`, `em` e a exibição (`0..=20 passo 5`) levam o passo em conta; passo 1 é o mesmo que o intervalo comum. O passo precisa ser inteiro (E2001), e passo zero dá E3006.
- Parâmetros variádicos: `funcao media(...valores: real[]): real`. O último parâmetro pode começar com `...` e recebe num vetor os argumentos que sobram depois dos outros (um vetor vazio se não sobrar nenhum); cada argumento a mais é conferido contra o tipo do elemento. Valem em funções, métodos e funções aninhadas, e podem vir depois de parâmetros com valor padrão. O variádico fica por último e não tem valor padrão (E1021), seu tipo é sempre um vetor (E2067; sem tipo, cada argumento pode ser qualquer coisa) e não pode ser passado pelo nome (E2007). Na chamada, `...v` espalha um vetor no parâmetro variádico, como o `params` do C#: `media(...notas)`. A lista espalhada preenche o variádico inteiro, então vem como último argumento sem nome, depois dos parâmetros comuns, sem valores soltos antes dela, e só os argumentos com nome podem vir depois (os erros são E2007). Vale em funções, métodos, construtores e nas funções e métodos variádicos da biblioteca (`escreva(...v, separador: ", ")`, `v.adicionar(...outros)`; `maximo(...v)` é o mesmo que `maximo(v)`). Espalhar algo que não é vetor é E3011 ao executar; fora de uma chamada a um variádico é E2007. Quando a função é guardada numa variável e chamada por ela, o tipo da variável não sabe do variádico e aceita só um valor nessa posição.
- Limite de aninhamento: a árvore do programa pode ter até 256 níveis (`LIMITE_ANINHAMENTO`). Parênteses, blocos, tipos dentro de tipos, operadores unários, `? :`, `??`, `**` e cada operador de uma cadeia à esquerda (`a + b + c`, `a.b.c`, `f()()`) contam. Passar disso dá E1020 (uma vez por arquivo), nunca estouro de pilha. Como o verificador e o compilador descem pela mesma árvore, o limite do analisador vale para eles também; o `gandr` roda numa pilha de 256 MiB para que esses 256 níveis caibam com folga mesmo sem otimizações.
- Compreensões (nível algoritmos2): `[x * x para cada x em 0..10 se x % 2 == 0]`, `{n: n.tamanho() para cada n em nomes}` e `#{c para cada c em texto}`. Depois do elemento vêm uma ou mais cláusulas `para cada alvo em iterável` e `se condicao`, em qualquer ordem depois da primeira, lidas da esquerda para a direita como laços e testes aninhados. O alvo pode ser uma tupla (`para cada (k, v) em dicionario`); um nome sozinho percorre as chaves do dicionário, como no laço. As variáveis da compreensão só existem dentro dela, e cada volta tem a sua (uma função criada dentro lembra o valor da vez). O tipo esperado (`var r: real[] = [...]`) vale para os elementos.
- Laço como valor: `var achou = para cada x em v { se x > 10 { sustar x } } senao { -1 }`. Qualquer laço (`para`, `para cada`, `enquanto`, `fazer`, `repita`) pode aparecer onde se espera um valor. `sustar valor` sai do laço e dá esse valor a ele; se o laço termina sem `sustar`, o valor é o do bloco `senao` (que só roda nesse caso), ou nulo sem `senao`. `sustar` sem valor também sai e dá nulo, sem rodar o `senao`. Todos os valores precisam ter o mesmo tipo (E2061), que vira opcional quando pode dar nulo. Depois de `=` ou `retorna` o laço pode ter rótulo (`var par = externo: para cada a em v { ... sustar externo (a, b) ... }`), e `sustar rotulo valor` sai de um laço interno direto para ele. `sustar valor` fora de um laço usado como valor dá E2061. Em `fazer` e `repita`, o `senao` vem depois da condição.
- Desestruturação de vetor e de registro: `var [primeiro, ...resto] = lista` e `var {nome, idade} = pessoa`, também com `const`, em `para cada` e nas compreensões, e aninhadas umas nas outras e nas tuplas (`var [[a, b], (c, d)] = ...`). Nos colchetes, cada nome recebe um elemento (do tipo do elemento) e o resto opcional, sempre por último, recebe um vetor novo com os que sobram. Sem resto, o vetor precisa ter exatamente um elemento por nome; com resto, pelo menos um por nome antes dele; isso é conferido na execução (E3015). Nas chaves, cada nome lê o campo de mesmo nome de um registro ou objeto, com o tipo do campo e respeitando a visibilidade; `{nome: n}` guarda o campo noutra variável e `{endereco: {cidade}}` desce num campo. Forma errada para o valor (colchetes numa tupla, chaves num vetor) dá E2062, campo desconhecido dá E2009, e resto fora do lugar ou desestruturação sem valor dá E1022. É do nível algoritmos2, como a de tupla.
- Regex: o literal `r/padrao/opcoes` e a função `regex(fonte, opcoes = nulo)` dão o mesmo valor, o regex da biblioteca padrão (`tipo de` diz `regex`), que se escreve `r/padrao/opcoes` e tem os métodos `corresponde`, `buscar`, `buscarTodos`, `substituirTodos`, `dividir`, `padrao()`, `opcoes()` e `nomes()`; os métodos de texto aceitam o literal no lugar do padrão. As opções são `i` (ignora maiúsculas e minúsculas), `m` (`^` e `$` em cada linha) e `s` (o ponto pega a quebra de linha). Dentro do literal a `/` se escreve `\/` (num `[ ]` pode ficar sozinha) e as outras barras invertidas ficam como estão. O literal é conferido na leitura pelo mesmo motor que roda a busca (`gandr_diagnosticos::regex`): erro no literal dá E0008 e em `regex(...)` dá E3070 na execução. O literal só vale onde um valor pode começar e com a `/` final na mesma linha seguida só de opções conhecidas; depois de um valor `r/2/5` continua sendo divisão. Como os outros valores da biblioteca (datas, arquivos), o regex não tem nome de tipo para anotações: a variável fica com o tipo do valor (`var cep = r/\d{5}/`).
- Apelidos de tipo: `tipo Matriz = real[][]`, só no topo do arquivo (E2063 dentro de blocos), valendo para o arquivo inteiro, inclusive para funções e classes declaradas antes. Um apelido pode usar os anteriores e as classes do arquivo; é o mesmo tipo, não um tipo novo. Nome de tipo existente ou apelido repetido dá E2063. Apelidos genéricos (`tipo Par<T> = (T, T)`) não existem.
- `nunca`: tipo de retorno de uma função que não volta (sempre falha ou fica num laço sem fim). O corpo não pode chegar ao fim nem ter `retorna`, e `nunca` não cabe em variável ou parâmetro (E2064). Uma chamada `nunca` usada como instrução encerra o caminho, então `funcao sinal(n: inteiro): texto { se n > 0 { retorna "+" } falhe("zero") }` não pede `retorna` no fim. Um valor `nunca` cabe onde se espera qualquer tipo.
- `inteiroGrande` (com o apelido `longo`, que a especificação define como o `longo` da outra linguagem sem limite): inteiro de precisão ilimitada, escrito à mão (dígitos de base 10^9). O literal é o número decimal com sufixo `g` (`123456789012345678901234567890g`, aceita `_`); `1.5g` dá E0003. `inteiro` vira `inteiroGrande` sozinho na atribuição, no parâmetro e no retorno, e nas contas mistas; `+ - * \ % **` dão `inteiroGrande`, `/` dá real, como entre inteiros, e os operadores de bits não existem para ele. A divisão é truncada, como a dos inteiros. Potência que passaria de 100000 dígitos dá E3017. Conversões: `inteiroGrande(x)` e `longo(x)` (de inteiro, real e decimal truncando, e de texto), `inteiro(g)` (E3001 se não couber), `real(g)` e `texto(g)`; `absoluto`, `somar`, `maximo` e `minimo` aceitam o tipo. Um número que não cabe em `inteiro` agora sugere o sufixo `g`.
- Tipos com tamanho (`int`, `long`, `short`, `byte`, `sbyte`, `ushort`, `uint`, `float`, `double`): os nomes de C# como apelidos de `inteiro` e `real`, para o aluno escrever como em C# e Java. São o mesmo tipo (um `byte` passa onde se espera `inteiro` e vice-versa), e a única diferença é a faixa conferida: uma constante fora dela é E2105, como o CS0031 do C#, com a correção rápida que troca pelo tipo maior seguinte; um valor calculado é conferido ao ser guardado em variável, parâmetro, campo, retorno, elemento de vetor (inclusive `adicionar`, `empilhar` e `inserir`) e vetores inteiros de `byte[]`, e fora da faixa é E3026, com o número que o C# guardaria sem `checked`. As contas intermediárias usam os 64 bits do `inteiro`. Um valor que vem de um tipo igual ou menor (um `byte` num `int`) não é conferido. `long` e `double` têm a faixa de `inteiro` e `real` e nunca são conferidos. O `float` guarda a precisão do `real`; um literal que perderia casas em 32 bits dá o aviso W0114, porque a tradução para C# e Java perderia. As conversões `byte(x)` a `double(x)` cortam a fração como `inteiro(x)` e conferem a faixa; `T.maximo` e `T.minimo` dão os limites. `long` (inglês, 64 bits) não é `longo` (apelido de `inteiroGrande`, da outra linguagem). A máquina, o código nativo, a compilação para C e a tradução para Python, JavaScript e Java fazem a mesma conferência e param com a mesma mensagem.
- `decimal`: número exato com até 28 dígitos significativos (mantissa inteira grande e quantidade de casas), para dinheiro. Não tem literal próprio: `decimal("19.90")` (aceita vírgula), `decimal(5)` e `decimal(0.1)` (do real, pelo texto mais curto do número, então dá exatamente 0.1). `inteiro` vira `decimal` sozinho; `real` não (E2003, com sugestão), e contas ou comparações entre `decimal` e `real`, ou entre `inteiroGrande` e `real`, dão E2001 ou E2005, porque misturar exato com aproximado perderia a exatidão sem aviso. As casas aparecem como foram escritas e a soma usa as do maior (`1.10 + 2.20` dá `3.30`, `19.90 * 3` dá `59.70`); a divisão dá até 28 dígitos sem zeros à direita, e todo arredondamento vai para o par mais próximo no empate. `/` entre decimais dá decimal (a forma antiga `\` não existe para decimal); `**` aceita expoente inteiro, inclusive negativo. Quando a parte inteira passaria de 28 dígitos, E3016. Igualdade ignora zeros à direita (`decimal("1.0") == 1`). Nenhum dos dois serve de chave de dicionário.

## 4. Declarações e escopo

```gandr
var idade: inteiro = 20;
var nome = "Ana";            // tipo inferido: texto
const PI = 3.14159;
fixo LIMITE = 100;           // sinônimo de const, como na outra linguagem
var a, b = 1, 2;             // atribuição múltipla
var (q, r) = divmod(17, 5);  // desestruturação de tupla
var [primeiro, ...resto] = lista;   // desestruturação de vetor (a outra linguagem não tem)
var {nome, idade} = pessoa;  // desestruturação de registro ou objeto, cada nome com o seu tipo
```

- Escopo de bloco. A variável de controle do `para` e do `para cada` pertence ao laço e **não vaza** (na outra linguagem vaza).
- Usar variável antes de atribuir é erro de compilação (análise de atribuição definida).
- Sombreamento em bloco interno gera aviso didático W0102.
- Funções globais da biblioteca não podem ser redefinidas sem `substituir` explícito (na outra linguagem `var tamanho = 3` apaga a função sem aviso).
- *Estado:* usar variável antes de atribuir é E2069 para tipos sem valor padrão (ver 3.2); os tipos com padrão ficam com a dica D0002. W0102 vale também para a variável de um bloco (do topo do arquivo ou de uma função) que esconde uma variável global; parâmetros e variáveis de laço ficam de fora. Declarar no topo uma variável ou função não exportada com o nome de uma função global da biblioteca dá E2070; `substituir var tamanho = 3` ou `substituir funcao somar(...)` faz a troca de propósito, e `substituir` sem função da biblioteca com aquele nome dá o aviso W0111. Os apelidos da outra linguagem (`numero`, `longo`, `incluido`...) são nomes comuns de variável: `var numero = 3` só esconde o apelido, sem erro (uma `funcao` com esse nome ainda pede `substituir`).
- Constantes são imutáveis em profundidade para tipos de valor; para objetos, `const` fixa a referência e a mensagem explica a diferença (tópico de POO).

## 5. Estruturas de controle

```gandr
se nota >= 7 {
    escreva("aprovado");
} senao se nota >= 5 {
    escreva("prova final");
} senao {
    escreva("reprovado");
}

enquanto i < n { i += 1; }

fazer { x = leia.inteiro("valor: "); } enquanto x < 0;

repita { tentativas += 1; } ate acertou;      // estilo VisuAlg, novo na outra linguagem padrão

para i de 1 ate 10 { escreva(i); }            // inclusivo, estilo pseudocódigo
para i de 10 ate 1 passo -2 { escreva(i); }
para i em 0..n { escreva(i); }                // intervalo
para (var i = 0; i < n; i++) { escreva(i); }  // forma C, coberta como na outra linguagem
para cada x em lista { escreva(x); }
para cada (i, x) em lista.enumerar() { escreva(i, x); }
para cada (chave, valor) em dicionario { escreva(chave, valor); }

escolha comando {
    caso "sair", "fim": sustar;
    caso texto t se t.comecaCom("ir "): mover(t.fatiar(3));
    padrao: escreva("comando desconhecido");
}

tente {
    var n = inteiro.converter(leia());
} pegue (erro: ErroDeConversao) {      // `e` é o operador lógico, por isso o nome é `erro`
    escreva("Digite um número: ", erro.mensagem);
} pegue (erro) {
    escreva("Outro erro: ", erro);
} senao {
    escreva("sem erro");           // como na outra linguagem
} finalmente {
    escreva("fim");
}

falhar ErroDeValor("saldo insuficiente");

tendo arquivo = abrir("dados.txt") como f {    // gerenciador de contexto; finalizar() SEMPRE roda, inclusive com erro
    escreva(f.lerTudo());
}

assercao x > 0, "x deve ser positivo";
```

### 5.1 Blocos no estilo do VisuAlg

Os blocos também podem ser escritos com palavras, como no VisuAlg, e as chaves continuam valendo. Os dois estilos convivem no mesmo arquivo e um bloco de um estilo pode ficar dentro de outro.

```gandr
para i de 1 ate 10 passo 2 faca
    escreva(i);
fimpara

enquanto n > 0 faca
    n -= 1;
fimenquanto

repita
    tentativas += 1;
ate acertou;

se nota >= 7 entao
    escreva("aprovado");
senao
    escreva("reprovado");
fimse

escolha dia
    caso 1
        escreva("domingo");
    caso 2, 3
        escreva("dia de aula");
    outrocaso
        escreva("outro dia");
fimescolha

para x em v faca escreva(x); fimpara      // numa linha só também vale
```

- `faca` abre o corpo de todos os `para` (contado, `em`, `cada` e a forma C) e do `enquanto`; o corpo fecha com `fimpara` ou `fimenquanto`. Todas as palavras aceitam também a forma com acento (`faça`, `até`, `então`, `senão`).
- `repita` sem `{` precisa de uma quebra de linha logo depois; o bloco vai até o `ate`.
- No `se ... entao`, o `senao` não encadeia: `senao se ... entao ... fimse` é um `se` dentro do `senao`, com o próprio `fimse`, como no VisuAlg. Um `se` com chaves dentro de um `se ... entao` só fica com um `senao` seguido de `{` ou de `se` (sem `entao` na mesma linha); os outros `senao` são do `se ... entao`.
- No `escolha` sem chaves, os `:` depois do caso são opcionais quando a linha termina ali, e `outrocaso` é o mesmo que `padrao`. Guardas (`caso x se x > 0:`) e os demais padrões funcionam como no `escolha` com chaves.
- Um bloco aberto sem a palavra que fecha dá `E1002` com a palavra que faltou ("faltou `fimpara` antes de `fimenquanto`", com o `para` marcado onde abriu); a palavra trocada dá "esperava `fimpara`, mas encontrei `fimenquanto`", e uma palavra de fechamento sem bloco aberto dá `E1001`.
- `gandr formatar` preserva o estilo escolhido: recua os blocos de palavras como os de chaves e não troca um estilo pelo outro.

### 5.2 Rótulos e `escolha`

- `sustar` e `continua` aceitam rótulo: `sustar externo` com `externo: para i ...` (a outra linguagem não tem rótulos).
- `escolha` com casamento de padrões. Sem queda para o próximo caso; vários valores separados por vírgula.

Estado da implementação do casamento de padrões (`conformidade/26_padroes_modulos`), a partir do nível Algoritmos 2 (`E2050` em Algoritmos 1):

- Formas de padrão: literal (`caso 0:`, `caso "sair":`, `caso nulo:`), alternativas (`caso 1 | 2 | 3:`), intervalo (`caso 4..=9:`), curinga (`caso _:`), nome que recebe o valor (`caso n:`), tipo com ou sem nome (`caso texto t:`, `caso Gato g:`, `caso inteiro:`), tupla (`caso (0, y):`), vetor com no máximo um resto (`caso []:`, `caso [x, ...resto]:`, `caso [a, ..._, b]:`), variante com padrões nos campos (`caso Circulo(0):`, `caso No(Folha(0), d):`) e registro ou variante pelos nomes dos campos (`caso Ponto(x: 0):`, `caso Retangulo(largura: l, altura: a):`). Os padrões se aninham.
- Guarda depois do padrão: `caso x se x < 0:`. Nomes não podem aparecer em alternativas nem num caso com vários padrões separados por vírgula (`E2037`).
- Exaustividade: `W0105` lista o que falta em enumerações, lógicos, opcionais (`nulo`) e vetores (por tamanho); casos com guarda não contam. Um caso depois de outros que já cobrem tudo dá `W0104`. Um `escolha` exaustivo conta como retorno em todos os caminhos.
- Padrão que não combina com o valor (tupla contra inteiro, campo inexistente, quantidade de campos errada, variante desconhecida com sugestão) é `E2037`.
- `se var padrao = valor { } senao { }` e `enquanto var padrao = valor { }` aceitam os mesmos padrões (sem guarda). Um nome sozinho casa com qualquer valor não nulo e desembrulha o opcional: `se var nome = procurar(x) { ... }`. Quando o padrão sempre casa, o aviso é `W0110`.
- `pegue (erro: A | B)` trata vários tipos de erro no mesmo bloco; `erro` tem o tipo da classe de erro ancestral comum mais próxima (`Erro`, se não houver outra). Um tipo repetido ou já tratado num `pegue` anterior dá `W0106`.
- `pegue (erro: T) quando condicao { }` filtra o erro, como o `when` do C#: a condição é avaliada com `erro` já ligado e com o tipo de `T`; se for falsa, o erro segue para o próximo `pegue` (ou sobe, se não houver outro), sem passar pelo bloco. A condição precisa ser `logico` (`E2010`), e um `pegue` com filtro não conta como tratado para o `W0106` dos de baixo. `quando` só é palavra ali e continua valendo como nome no resto do código. Na tradução, o Python e o JavaScript escolhem o `pegue` numa cadeia de `if`, o C# usa `catch ... when` e o Java usa um `catch (Throwable)` que testa o tipo e o filtro em ordem e devolve o erro que nenhum pegou.
- `tendo` aceita as duas formas: `tendo valor como f { }` e `tendo nome = valor como f { }`. Na segunda, `nome` e `f` são o mesmo objeto e valem só dentro do bloco.
- `x é Variante` (ou `x é Forma.Circulo`) testa a variante de uma enumeração; dentro do `se`, os campos da variante podem ser lidos direto (`x.raio`). Fora dele, ler um campo de variante continua sendo `E2009`.
- **Laços e `se` como expressão** (cobre o "laço como construto" da outra linguagem de forma mais clara): `var m = se a > b { a } senao { b }`. Para laços, o valor é dado por `sustar valor`: `var achou = para cada x em v { se x > 10 { sustar x } } senao { -1 }`.
- **Compreensão de lista** (como na outra linguagem): `[x * x para cada x em 0..10 se x % 2 == 0]`, e também de dicionário e conjunto.

## 6. Funções

```gandr
funcao soma(a: inteiro, b: inteiro = 0): inteiro {
    retorna a + b;
}

funcao media(...valores: real[]): real {         // variádica
    retorna valores.somar() / valores.tamanho();
}

funcao dividir(a: inteiro, b: inteiro): (inteiro, inteiro) {   // vários retornos via tupla
    retorna (a / b, a % b);
}

var dobro = (x: inteiro) => x * 2;
var contador = criarContador();      // fechamentos com captura por referência, iguais ao depurar ou não

escreva(soma(b: 3, a: 2));          // argumentos nomeados
```

- Recursão com limite de profundidade configurável (padrão 10.000 quadros); estouro gera E3020 "estouro de pilha" mostrando os últimos quadros e a sugestão de conferir o caso base.
- Funções são valores de primeira classe; `funcao` pode ser aninhada.
- Retorno estruturado da outra linguagem (retornar `{campo: valor}` que vira construtor) é coberto por registros: `retorna Ponto(x: 1, y: 2)`.
- Anotação `@pura` (opcional) pede ao verificador que proíba efeitos colaterais; útil em aulas de programação funcional.
  - Estado: o verificador recusa (E2065), numa função ou método `@pura`, mudar variável de fora dela, alterar o conteúdo de um parâmetro (`v[0] = 1`, `v.adicionar(x)`, `isto.campo = x`), chamar `escreva`, `leia`, `aleatorio`, `tempo`, `arquivos`, `sistema`, `memoria` ou `pausar`, e chamar uma função do arquivo que faça uma dessas coisas (as funções sem `@pura` são analisadas também, então um auxiliar sem efeitos pode ser chamado). Variáveis criadas dentro da função e o próprio parâmetro (`n -= 1`) podem mudar. Métodos de objetos de classes do usuário recebidos como parâmetro não são analisados.
- Funções de bibliotecas nativas: `externo "m" { funcao cos(x: real): real }` declara funções de C com os tipos `inteiro` (`long long`), `inteiro32`, `real`, `logico`, `texto` e `vazio`, até 6 parâmetros, chamadas depois como funções comuns.
  - Estado: a chamada não usa libffi (uma tabela fixa de formas de função, com `dlopen`/`dlsym` ou `LoadLibraryW`/`GetProcAddress` declarados à mão); os nomes `"c"` e `"m"` acham a libc e a libm de cada sistema e um nome com barra ou extensão é usado como caminho. É recusada por padrão (E3120) e liberada com `--permitir-ffi` ou `[permissões] ffi = true` no `pacote.toml`, nunca no ambiente isolado. Tipos inválidos dão E2190, bloco mal formado E2191, biblioteca ou função ausente E3121 e valor que não cabe no tipo de C E3122. Guia em `docs/compilacao.md`.

### 6.1 Paralelismo

O Gandr usa todos os núcleos do processador com duas formas, sem fios, travas nem memória compartilhada à vista do aluno:

```gandr
funcao contarPrimos(inicio: inteiro, fim: inteiro): inteiro { ... }

var a = tarefa contarPrimos(0, 2000000);        // roda em outro núcleo; o programa segue
var b = tarefa contarPrimos(2000000, 4000000);
escreva(aguardar a + aguardar b);               // espera cada uma e usa o resultado

paralelo para cada bloco em 0..16 {            // as voltas se dividem entre os núcleos
    escreva("bloco", bloco, ":", contarPrimos(bloco * 250000, (bloco + 1) * 250000));
}

var achou = paralelo para cada n em 0..10000000 {
    se eQuadrupla(n) { sustar n; }              // o primeiro na ordem do laço, não o mais rápido
} senao { -1 };
```

- **Tarefa:** `tarefa f(args)` só vale antes de uma chamada de função ou método e tem o tipo `Tarefa<T>`, em que `T` é o retorno da função. `aguardar t` espera e devolve o resultado; pode ser repetido e devolve o mesmo valor.
- **Laço:** `paralelo para cada x em colecao` aceita intervalos, vetores, textos, dicionários, conjuntos e iteradores. As voltas são divididas em pedaços que começam pequenos e crescem, para equilibrar a carga entre os núcleos.
- **Cópias:** a função da tarefa e o corpo do laço trabalham sobre cópias dos argumentos e das variáveis globais. O que eles mudam fica na cópia; o que volta é o resultado. Números, textos, vetores, dicionários, conjuntos, tuplas, objetos, classes e funções têm cópia. Um arquivo aberto, uma conexão, um iterador ou outra tarefa não têm, e passá-los dá E3130.
- **Saída na ordem:** o que as voltas escrevem aparece na mesma ordem do laço comum, e o que uma tarefa escreve aparece quando ela é aguardada. Tarefas que ninguém aguardou terminam antes de o programa acabar, e a saída delas vem no fim. Assim o programa escreve o mesmo com 1 núcleo ou com 16.
- **Erros:** um erro numa volta ou numa tarefa sobe como no laço comum, com a pilha de chamadas inteira (`em tarefa`, `em paralelo para cada`). Se mais de uma volta falha, vale a primeira na ordem do laço. `sustar` também vale pela ordem: as voltas posteriores à que parou são canceladas.
- **O que o compilador recusa:** gravar fora do corpo do laço (uma variável de fora, um campo, um índice ou um método que muda um vetor de fora, e o conteúdo do próprio item da volta) dá E2210; `retorna`, ou `sustar` e `continua` para um laço de fora, dão E2211; `tarefa` sem chamada e `aguardar` sem tarefa dão E2212. Ler variáveis de fora é livre.
- **Entrada:** `leia` dentro de uma tarefa ou de uma volta não lê o teclado (dá E3030), porque várias leituras ao mesmo tempo embaralhariam a entrada.
- **Quantos núcleos:** todos os do processador. A variável de ambiente `GANDR_NUCLEOS` limita (com `1`, tudo roda no núcleo principal, na mesma ordem).
- Estado: os núcleos de verdade valem no `gandr` do terminal (interpretador e código nativo, que cada núcleo também usa). O editor web, o depurador, o modo prova, o corretor, os testes embutidos e as execuções com limite de passos rodam tudo num núcleo só, com o mesmo resultado. As traduções para JavaScript e Python executam a tarefa na hora (`aguardar` devolve o valor guardado).

## 7. Orientação a objetos

### 7.1 Classes
```gandr
classe Conta {
    privado saldo: decimal = 0;          // valor inicial na declaração (a outra linguagem não aceita)
    publico titular: texto;
    estatico total: inteiro = 0;

    construtor(titular: texto) {
        isto.titular = titular;
        Conta.total += 1;
    }

    publico depositar(valor: decimal) {
        se valor <= 0 { falhar ErroDeValor("depósito precisa ser positivo"); }
        isto.saldo += valor;
    }

    publico obter saldoAtual: decimal { retorna isto.saldo; }      // acessor
    publico definir limite(v: decimal) { ... }

    paraTexto(): texto { retorna "Conta de ${isto.titular}"; }
}

var c = novo Conta("Ana");
c.depositar(100);
escreva(c.saldoAtual);
```

- **`novo` obrigatório** para criar objeto. A outra linguagem cria objeto chamando a classe como função, o que esconde do aluno a diferença entre chamar função e instanciar. O dialeto de compatibilidade outra linguagem aceita sem `novo`.
- Visibilidade por membro (`publico` é o padrão) e também em bloco, para compatibilidade: `privado { ... }` (a outra linguagem só aceita bloco). Do mesmo jeito, `estatico { ... }` e `abstrato { ... }` dão o modificador a todos os membros de dentro, e se combinam com a visibilidade (`privado estatico { ... }`).
- `protegido`: visível na classe e nas subclasses, verificado na compilação e na execução.
- Propriedades declaradas são as únicas que existem: atribuir propriedade não declarada é erro (evita o erro de digitação `isto.sado = 10` criar campo novo).
- `isto` dentro de método; método que não usa `isto` recebe dica "poderia ser estático".
- `paraTexto()`, `operador ==`, `dispersao()` e `comparar()` são os métodos especiais (protocolo de objetos).
- **Propriedades automáticas**, como no C#: `saldo: real { obter; privado definir; } = 0;` pode ser lida por todos e mudada só dentro da classe; `nome: texto { obter; }` só é escrita no construtor (ou no valor inicial); `limite: real { obter; definir; }` é um campo público com a forma de propriedade. A visibilidade do `definir` é `privado` ou `protegido` e não pode ser mais aberta que a da propriedade (E2031); mudar uma propriedade sem `definir` fora do construtor é E2008. O editor mostra `{obter, definir privado}` ao lado do tipo. Na tradução para Java viram campo privado com `getSaldo()` e `setSaldo()` (o `set` com a visibilidade do `definir`); para C#, `{ get; private set; }`; para Python e JavaScript, um campo comum.
- **Classe estática** (`estatico classe Util { ... }`), como `static class` do C#: não tem construtor nem aceita `novo` (E2035), não herda, não é herdada e não implementa interfaces (E2032), e todo membro dela é estático, com ou sem a palavra. `estatico` vale só para classes, e uma classe estática não pode ser abstrata nem final (E1010).
- **Tipos aninhados**: classes, interfaces, registros e enumerações podem ser declarados dentro de uma classe, com visibilidade (`privado classe No { ... }`), e são usados de fora pelo caminho `Fila.No`, `Tabuleiro.Peca.X` ou `novo Banco.SaldoInsuficiente(...)`. Um tipo aninhado privado só é usado dentro da classe de fora (E2031). A aninhada não guarda um objeto da classe de fora (é o `static class` do Java), mas lê os membros privados dela, como no C#. Um membro com o nome de um tipo aninhado é E2102. Os diagramas de classes ligam as duas classes com a contenção da UML (círculo com cruz).

### 7.2 Herança, interfaces e mesclas
```gandr
classe abstrata Forma {
    abstrato area(): real;
    descrever(): texto { retorna "forma de área ${isto.area()}"; }
}

classe Circulo herda Forma implementa Desenhavel, Comparavel<Circulo> {
    raio: real;
    construtor(raio: real) { super.construtor(); isto.raio = raio; }
    area(): real { retorna PI * isto.raio ** 2; }
    desenhar(t: Tela) { ... }
    comparar(outro: Circulo): inteiro { retorna isto.raio.comparar(outro.raio); }
}

interface Desenhavel {
    desenhar(t: Tela);
    padrao contorno(): texto { retorna "linha"; }    // método padrão
}

mescla Registravel {                 // mixin com estado e métodos
    log: texto[] = [];
    registrar(m: texto) { isto.log.adicionar(m); }
}
classe Servico herda Base mescla Registravel { ... }
```

- **Herança simples de classes** (`herda`), **interfaces múltiplas** (`implementa`) com métodos padrão, e **mesclas** (`mescla`) para reuso horizontal. Isso cobre a herança múltipla da outra linguagem com uma regra que o aluno consegue prever; a ordem de resolução é linear e mostrada por `ajuda(Classe)`.
- `classe final` impede herança; `final` em método impede sobrescrita.
- Sobrescrita exige anotação `@sobrescreve`, com erro se nada for sobrescrito (pega erro de digitação no nome).
- Interfaces podem ser declaradas depois do uso e importadas de outros módulos (limitações documentadas da outra linguagem).
- `x é Circulo` testa tipo e estreita o tipo dentro do `se`. `tipo de x` devolve o nome do tipo (como na outra linguagem).
- **Sobrecarga de métodos e construtores**: uma classe pode declarar várias versões de um método, de um método estático ou do construtor, desde que os tipos dos parâmetros sejam diferentes (o retorno não conta). A versão é escolhida na verificação, como em C#: cada argumento custa 0 se o tipo é o mesmo, pouco se a conversão é de filha para mãe ou de `inteiro` para `real`, e mais para opcional, genérico e `qualquer`; vence a versão que não perde em nenhum argumento e ganha em algum, e no empate a que usa menos valores padrão. Sem versão que sirva é `E2104`; duas igualmente boas, `E2103`; duas declarações com os mesmos tipos, `E2102`. `@sobrescreve` numa filha sobrescreve a versão de mesmos tipos, e uma interface pode exigir várias versões. Na tradução para Python e JavaScript cada versão extra vira um método com os tipos no nome (`escalar_real_real`); construtores sobrecarregados não são traduzidos (`E4001`). Na tradução para Java, métodos e construtores sobrecarregados continuam sobrecarregados, com os mesmos nomes.
- **Sobrecarga de operadores**: `operador +(outro: Vetor2): Vetor2`, também `-`, `*`, `/`, `\`, `%`, `**`, `==`, `<` (ou `comparar` de `Comparavel<T>`), `[]` (leitura por índice), `[]=` (escrita por índice) e `chamar` (o objeto usado como função). `!=`, `>`, `<=` e `>=` vêm de `==` e `<`; `contem`, `indice` e `contar` dos vetores usam o `operador ==` da classe.
- **Dois métodos padrão com o mesmo nome** vindos de interfaces diferentes são um erro (`E2043`): a classe escreve a sua versão. Um método herdado da classe mãe tem prioridade sobre o padrão de uma interface.
- **Polimorfismo**: chamar pela variável da mãe um método que só a filha tem é erro, com a dica de testar o tipo antes (`se a é Gato { a.ronronar() }`).
- **Iteradores próprios**: a classe que implementa `Iteravel<T>` (método `iterador()`) ou `Iterador<T>` (`temProximo()` e `proximo()`) funciona em `para x em objeto`.
- **Geradores**: uma função ou um método com `produzir expr;` devolve `Iteravel<T>` (ou `Iterador<T>`): cada `produzir` entrega um item e pausa a função até o próximo pedido, guardando as variáveis e os `tente` abertos. Sem tipo de retorno escrito, o verificador infere `Iteravel<T>` pelo que é produzido. `retorna;` encerra sem valor; `retorna x`, outro tipo de retorno e `produzir` dentro de `paralelo` são `E2213`; um item de outro tipo é `E2004`; `produzir` fora de função é `E1006`. Pedir `proximo()` depois do fim, ou pedir um item ao próprio gerador enquanto ele roda, é `E3091`. Nível POO. Tradução: `yield` no Python, `function*` no JavaScript, `Gerador<T>` no Java (o corpo roda numa linha de execução virtual que entrega um item por vez).
- **Cadeias fluentes**: uma linha que começa com `.` ou `?.` continua a expressão da linha anterior, para escrever `biblioteca.adicionar(a)` e, abaixo, `.adicionar(b)`.
- **Extensões** (como na outra linguagem): `extensao texto { gritar(): texto { retorna isto.maiusculo() + "!" } }`, visíveis só onde o módulo da extensão é importado.
- **Classe estrangeira** (FFI, como na outra linguagem): `classe estrangeira Janela @biblioteca("gtk") { ... }`, liberada só no nível Completo e fora do modo sandbox.

### 7.3 Registros e enumerações
```gandr
registro Ponto { x: real, y: real; }                   // valor imutável com igualdade estrutural
var p = Ponto(x: 1, y: 2);
var q = p.com(y: 5);                                    // cópia alterada

enumeracao Cor { Vermelho, Verde, Azul }

enumeracao Forma {
    Circulo(raio: real),
    Retangulo(largura: real, altura: real),
    Ponto
}

funcao area(f: Forma): real {
    escolha f {
        caso Circulo(r): retorna PI * r * r;
        caso Retangulo(l, a): retorna l * a;
        caso Ponto: retorna 0;
    }   // o compilador avisa se faltar um caso (exaustividade)
}
```
A outra linguagem não tem enumerações nem casamento de padrões; os registros substituem o retorno estruturado dela.

### 7.4 Decoradores
Sintaxe igual à da outra linguagem, `@nome.pontuado(chave = valor)`, aplicável a classe, método, propriedade, função e chamada. Diferença: os decoradores da biblioteca padrão têm significado definido (`@teste`, `@sobrescreve`, `@obsoleto("use x")`, `@pura`, `@complexidade("O(n log n)")`, `@limiteTempo(2s)`), e os de usuário são metadados lidos por reflexão (`refletir(Classe).decoradores`), útil para frameworks como o Líquido.

`refletir(valor)` devolve um registro `Reflexao` com `nome`, `tipo` (`classe`, `registro`, `enumeracao`...), `pai`, `campos`, `metodos`, `decoradores` e `decoradoresDe` (decoradores de cada método). `@memorizar` vale para funções (o resultado de um método pode depender do estado do objeto) e `@obsoleto` para funções e métodos; decoradores com outros nomes são aceitos como anotações, e um nome parecido com um decorador do Gandr (`@memoriza`) dá erro com sugestão.

Estado dos decoradores de ensino: `@pura` é conferido pelo verificador (E2065, ver seção 6). `@complexidade("O(n log n)")` aceita a notação O, Θ ou Ω entre aspas e aparece na `ajuda` da função ou da classe; não há medição automática (para medir, use `complexidade(f)` e `contar operacoes`). `@limiteTempo` recebe um texto com unidade (`"2s"`, `"1,5s"`, `"500ms"`) ou um número de segundos, já que `2s` sem aspas não é um literal do Gandr; no `gandr testar` (e no corretor), o teste cujo corpo passar do limite falha com E3070, sem contar os ganchos `antesDeCada` e `depoisDeCada`. Fora de uma função `@teste` ele dá o aviso W0112. Argumentos inválidos nos três dão E2066, e nenhum deles se aplica a classes (E2040).

### 7.5 Estado da implementação (fase 2)
Tudo o que está nesta seção roda na versão atual e está coberto pela suíte de conformidade (`conformidade/11_classes` a `conformidade/22_pilares`), com a saída ou as mensagens de erro exatas. Diferenças em relação ao texto acima:

- A chamada ao construtor da mãe é sempre `super.construtor(...)`; `super(...)` sozinho é erro com essa sugestão.
- Restrições de genéricos usam dois pontos: `classe Recinto<T: Animal>`, `funcao maior<T: Comparavel<T>>(a: T, b: T): T`.
- Os métodos padrão de interface podem ser escritos com ou sem a palavra `padrao`: o que tem corpo é padrão.
- Erros podem ser criados com ou sem `novo` (`falhar novo ErroDeValor("x")` ou `falhar ErroDeValor("x")`); um texto em `falhar` vira `Erro`.
- `privado` e `protegido` são conferidos também na execução quando o objeto tem tipo `qualquer` e o verificador não sabe a classe: ler, alterar ou chamar o membro de fora da classe (ou, no `protegido`, de fora das classes que herdam dela) é o erro E3031 (`conformidade/25_maquina/visibilidade.gandr`). Funções escritas dentro de um método contam como parte da classe. Acessos com o tipo conhecido continuam conferidos só na compilação, sem custo na execução.
- `dispersao()` faz parte do protocolo: um objeto cuja classe define `operador ==` e `dispersao(): inteiro` entra em conjuntos e vira chave de dicionário pela igualdade de valor (`conformidade/25_maquina/dispersao.gandr`). A máquina usa o inteiro para achar o lugar e o `==` para separar objetos diferentes que deram a mesma dispersão, então uma dispersão ruim fica lenta, mas nunca errada. Objetos iguais pelo `==` precisam ter a mesma dispersão; `dispersao()` que não devolve inteiro é o erro E3014. Mudar um campo de um objeto que já está num conjunto não o move de lugar (como em Python e Java): use objetos que não mudam como chave. Classes sem `dispersao()` (mesmo com `==`) continuam pela identidade, e registros usam os campos. Com `==` definido, `em` num vetor ou tupla também compara pelo `==`.

## 8. Módulos e pacotes

```gandr
// arquivo geometria.gandr
exportar funcao area(r: real): real { retorna PI * r * r; }
exportar classe Circulo { ... }
funcao auxiliar() { }        // não exportada

// arquivo principal.gandr
importar geometria;                        // usa geometria.área(...)
importar { area, Circulo } de geometria;
importar tudo como g de "pasta/geometria.gandr";
importar { area como a } de geometria;
exportar { area } de geometria;             // reexportação (cobre "para reexportação" da outra linguagem)
```

- **Exportação explícita** com `exportar` (na outra linguagem tudo é exportado, o que dificulta ensinar encapsulamento). O dialeto de compatibilidade exporta tudo.
- Cada módulo é carregado **uma vez** e compartilhado (na outra linguagem cada `importar` cria uma instância nova no Node).
- Tipos de outros módulos podem ser usados em anotações: `var c: geometria.Circulo`.
- Importar nome inexistente é erro com sugestão (na outra linguagem é ignorado em silêncio).
- Importação dinâmica `importar("nome")` como expressão, no nível Completo.
- *Estado:* `exportar { x } de m` e `exportar { x como y } de m` reexportam nomes de outro módulo do projeto (os da biblioteca padrão não podem ser reexportados, E2039); `exportar { a, b como c }` sem `de` exporta nomes já declarados no arquivo. `módulo nome` no topo declara o nome do módulo, que precisa ser o do arquivo sem `.gandr` (E2039 se diferir). `importar("nome")` exige o nome entre aspas, para que o módulo seja achado e verificado antes da execução; o código do topo dele só roda na primeira vez que a expressão é avaliada (se nenhum import estático pedir o mesmo arquivo), e o valor é um objeto `qualquer` com os nomes exportados (`m.funcao()`, `m.CONSTANTE`). Nome calculado e módulo da biblioteca padrão dão E2039.
- Pacotes: manifesto `pacote.toml`, trava `pacote.trava`, registro próprio e dependências do GitHub (cobre a Pacoteca).
- *Estado:* o crate `gandr_pacotes` (sem dependências) lê o `pacote.toml` (`[pacote]` com `nome`, `versao`, `descricao`, `autores`, `licenca`, `entrada` e `nivel`; `[dependencias]` e `[dependencias-dev]` com requisitos semânticos `^`, `~`, comparações, intervalos e `||`, `{ caminho = "..." }` e `{ git = "...", etiqueta = "..." }`, `commit` ou `ramo`), no mesmo arquivo e com o mesmo leitor das seções da turma. A resolução escolhe uma versão por pacote, com retrocesso, e explica conflitos dizendo quem pede o quê; a `pacote.trava` guarda versão, origem (com o commit, no Git) e SHA-256 do conteúdo, em ordem fixa. O registro é uma pasta ou um repositório Git com `indice/<nome>.toml` (uma tabela `[[versao]]` por versão) e os `.tar.gz` (tar e gzip feitos à mão); o padrão é um repositório GitHub de índice que ainda vai ser criado, e `GANDR_REGISTRO` aponta para outro. O cache fica em `~/.gandr` (`GANDR_CASA`). `gandr pacote novo|adicionar|remover|instalar [--congelado]|atualizar|arvore|buscar|empacotar|publicar` cobre o ciclo; publicar num registro Git só prepara os arquivos do PR, nunca envia nada. `importar { x } de "pacote"` e `"pacote/submódulo"` funcionam na CLI, no servidor de linguagem e no corretor (só os pacotes de `pacotes_permitidos`), com os erros E2170 (não declarado), E2171 (não instalado) e E2172 (versão incompatível). Os arquivos de um pacote são verificados no nível dele. Guia em `docs/pacotes.md`.
- *Estado (fase 5):* o primeiro pacote do projeto é o framework web [`pacotes/web`](../pacotes/web/LEIA-ME.md), escrito em Gandr sobre `rede.servirHttp`: aplicação com rotas por método e caminho (parâmetros `:id`), requisição com consulta, formulário, JSON e cookies, respostas em texto, HTML, JSON, redirecionamento e arquivos estáticos, modelos de página no estilo Mustache (`{{ }}` com escape de HTML e seções que repetem ou condicionam um trecho), intermediários e sessões por cookie. Os testes do pacote rodam com `gandr testar` sem rede (as rotas são chamadas direto), e `crates/gandr_cli/tests/web.rs` sobe o exemplo `exemplos/web` numa porta local e faz requisições de verdade. O pacote ainda não está num registro: os projetos o usam por caminho até o registro padrão existir.

## 9. Entrada e saída

```gandr
escreva("Olá", nome);                  // separa por espaço e quebra linha
escreva("sem quebra", fim: "");        // cobre escrevaMesmaLinha
escreva("a", "b", separador: ", ");
escreva(formatar(3.14159, casas: 2));  // "3,14"; também formatar(x, largura: 8)
escreva("${preco:.2} reais");          // formato dentro da interpolação
escreva("{:>6}|{:05}".formatar(nome, 42));  // modelo: alinhamento, largura, zeros ("00042")
var nome = leia("Seu nome: ");         // texto
var idade = leia.inteiro("Idade: ");   // repete a pergunta com mensagem amigável se não for inteiro
var notas = leia.reais("Notas: ");     // vetor a partir de uma linha
```
`escreva` e `leia` são funções comuns (a outra linguagem trata `escreva` como declaração, então não dá para usá-lo como valor). `leia` funciona igual no terminal, no editor web (campo de entrada no painel, não um diálogo; quando ele acaba, o programa pergunta na própria saída) e no corretor automático (entrada pré-definida).

## 10. Erros e exceções

### 10.1 Hierarquia
`Erro` (base) com `ErroDeValor`, `ErroDeTipo`, `ErroDeIndice`, `ErroDeChave`, `ErroDeConversao`, `ErroAritmetico` (divisão por zero, estouro), `ErroDeNulo`, `ErroDeArquivo`, `ErroDeAssercao`, `ErroDeEstouroDePilha`, `ErroNaoImplementado`. Classes do usuário herdam de `Erro`. Cada erro carrega `mensagem`, `causa` (encadeamento) e `pilha` (pilha de chamadas **do Gandr**, com arquivo, linha e coluna de cada quadro).

### 10.2 Diagnósticos
Formato único em todas as ferramentas:

```
erro[E2003]: tipo incompatível na atribuição
  --> exercicio1.gandr:7:14
   |
 7 |     var total: inteiro = media * 2
   |                ------    ^^^^^^^^^ isto é um `real`
   |                |
   |                a variável foi declarada como `inteiro`
   |
   = explicação: um valor `real` pode ter parte fracionária, e guardá-lo num `inteiro` perderia essa parte.
   = sugestão: use `inteiro(media * 2)` para truncar, ou declare `var total: real`.
   = saiba mais: gandr explicar E2003
```

- Códigos fixos por ponto de emissão (na outra linguagem o código é deduzido por expressão regular sobre o texto da mensagem): `E0xxx` léxicos, `E1xxx` sintáticos, `E2xxx` de nomes e tipos, `E3xxx` de execução, `W0xxx` avisos, `D0xxx` dicas pedagógicas.
- Sugestão "você quis dizer" por distância de edição para nomes, métodos, palavras-chave e campos.
- Todos os erros de compilação de uma vez (com recuperação), ordenados por posição.
- `gandr explicar E2003` mostra a explicação longa com exemplo errado e corrigido (catálogo versionado, também no editor).
- Mensagens em catálogo separado do código (arquivos Fluent `.ftl`), com concordância de gênero e número, prontas para tradução (a outra linguagem tem 1120 mensagens embutidas no código).
- Erros de execução nunca mostram detalhes do Rust; um defeito interno vira "erro interno do Gandr, por favor relate", com identificador para o relatório.

### 10.3 Dicas pedagógicas (lints)
Inclui as regras do Portugol Studio (variável não usada, leitura depois do uso, troca sem variável auxiliar) e acrescenta: condição constante em laço, laço que não altera a variável da condição, comparação de `real` com `==`, recursão sem caso base detectável, atributo público mutável que poderia ser privado, método que não usa `isto`, classe com muitos métodos estáticos, `escolha` sem `padrao` em tipo não exaustivo, variável com nome de uma letra fora de laço, código inalcançável, retorno ausente em algum caminho.

| Código | Dica | Observação |
|---|---|---|
| W0101 | variável nunca usada | aviso |
| D0001 | comparação de `real` com `==` | |
| D0002 | variável declarada sem valor (`var x: inteiro`) lida antes de qualquer atribuição | leituras no lado direito de `e`/`ou` e em funções internas não contam |
| D0003 | troca sem variável auxiliar: `a = b` logo seguido de `b = a` | |
| D0004 | condição constante em laço: `enquanto falso`, ou `enquanto verdadeiro` (e `repita ... ate falso`) sem `sustar`, `retorna` ou `falhar` | `fazer { } enquanto falso` não recebe a dica |
| D0005 | laço cuja condição só usa variáveis que o corpo não muda (nem por atribuição nem por método) | condições com chamadas não são analisadas |
| D0006 | função ou método que chama a si mesmo sem nenhum desvio (`se`, `escolha`, laço, `e`/`ou`, ternário) | |
| D0007 | método de uma classe com campos que não usa `isto` nem `super` | classes com herança, interfaces, mesclas ou filhas ficam de fora |
| D0008 | campo público, não constante, mudado por um método e nunca usado fora da classe | classes exportadas, com herança ou com filhas ficam de fora |
| D0009 | variável de uma letra fora de laço | **desligada por padrão** |
| D0010 | `escolha` sem `padrao` sobre `inteiro`, `real`, `texto` ou `caractere` | enumerações usam W0105 |
| D0011 | classe com três ou mais métodos estáticos e nada de cada objeto | |
| W0104 | código inalcançável | aviso |
| E2017 | retorno ausente em algum caminho | erro |

Dicas e avisos não impedem a execução, e as dicas só são procuradas em programas sem erros. Cada código tem explicação longa, com exemplo errado e corrigido, em `gandr explicar D0003`. O professor (ou o aluno) liga e desliga dicas pelo código com a diretiva `#dicas`, no topo do arquivo, junto do `#nivel`:

```gandr
#nivel algoritmos1
#dicas desligar D0003, W0101   // esconde esses códigos
#dicas ligar D0009             // liga uma dica desligada por padrão
#dicas desligar                // sem códigos: desliga todas as dicas D (os avisos W continuam)
```

Um código que não existe no catálogo é erro (E1007). Em caso de dúvida a dica fica quieta: o objetivo é que um programa correto não receba dica falsa.

*Estado:* a gravidade também é ajustável: `#dicas erro D0003, W0101` faz desses códigos erros (o programa não roda) e `#dicas aviso D0005` faz deles avisos; os dois ligam o código se ele estava desligado por padrão, e sem códigos valem para todas as dicas D. Os erros de verdade (códigos E) não mudam.

### 10.4 Robustez da máquina (estado da implementação)
Nenhum programa do aluno derruba o processo com um erro do Rust. O que a máquina garante hoje, coberto por `conformidade/25_maquina` e por `crates/gandr_cli/tests/maquina.rs`:

- **Estruturas cíclicas.** Um vetor, dicionário, conjunto ou registro que contém a si mesmo aparece em `escreva`, `texto()`, interpolação e `paraTexto` com `[...]`, `{...}`, `#{...}`, `(...)` ou `Nome(...)` no lugar da repetição. `==` (e `contem`, `indice`) compara estruturas cíclicas sem laço infinito. `clonar` copia a estrutura inteira uma vez só e preserva o desenho: um ciclo do original é um ciclo entre as cópias, e uma parte compartilhada continua compartilhada. `formatos.json` recusa ciclos e valores com mais de 500 níveis com E3013. O retrato da memória (`memoria()`, rastreio, depurador) já mostrava ciclos como setas.
- **Pilha do Rust.** Chamadas entre funções Gandr não usam a pilha do Rust (o limite é o de chamadas, E3020). Funções da biblioteca que chamam de volta funções do programa (`mapear`, `ordenar`, `@memorizar`, `paraTexto`) usam; a máquina mede o quanto já usou e para com o mesmo E3020 antes de estourar. A CLI executa numa linha com pilha de 512 MiB (só a parte usada é reservada), então na prática vale o limite de chamadas da linguagem.
- **Liberação de estruturas longas.** Uma lista ligada de milhões de nós, ou vetores aninhados muito fundo, são liberados por uma fila, sem descer pela estrutura.
- **Limites de memória e de tempo.** Ao lado do limite de passos (E3021), a máquina aceita limite de memória (bytes em uso acima do início da execução, E3023) e de tempo de parede (E3024), conferidos a cada 1024 instruções; `vetor(n, x)` confere antes de alocar, e `tempo.dormir` que passaria do limite para no limite sem esperar além dele. A memória é contada por um alocador próprio, por linha de execução. Nenhum limite é tratável por `tente`.
- **Ambiente.** Relógio (`tempo.agora`, `tempo.data`, `tempo.hora`, `tempo.dormir`), semente do sorteio, arquivos, variáveis do sistema e permissão de rede vêm do `Ambiente` da máquina (`gandr_vm::Ambiente`), nunca direto do sistema operacional. O terminal usa o disco e o relógio de verdade; `gandr_vm::Isolado` embrulha outro ambiente com arquivos em memória (ou recusados, E3064), sem variáveis do sistema nem rede, semente fixa e `tempo.dormir` que só adianta o relógio. `gandr testar`, os testes de conformidade e os exemplos usam arquivos em memória; o corretor recusa arquivos. No editor web e no app, `gandr_vm::ambiente::usar_pasta` troca o disco pelos arquivos do projeto aberto, e o que o programa grava volta para o projeto.
- **Memória dos objetos.** Os objetos do programa ficam num monte da máquina e não têm contagem de referências: quando a máquina já criou objetos novos demais desde a última coleta (10 mil, crescendo com o que sobrou vivo), ela marca, num ponto seguro entre instruções, tudo o que a pilha, as globais, as classes e as coleções alcançam e varre o resto do monte, ciclos inclusive (`a.outro = b`, `b.outro = a`). Enquanto uma função da biblioteca chama de volta uma função do programa (`mapear`, `ordenar`), o monte espera. As coleções (vetores, dicionários, conjuntos, funções com capturas) continuam com contagem de referências, e um ciclo só entre elas passa pela exclusão de teste de Bacon e Rajan: a máquina guarda como candidata cada coleção cuja contagem caiu para mais que zero e, quando a lista passa de um limite, o que só é segurado de dentro desse pedaço é esvaziado. `coletarCiclos()` roda os dois coletores na hora e devolve quantos valores liberou; o observador recebe o evento `coleta` (o rastreio conta "o coletor de ciclos liberou ..." no passo em que aconteceu e o JSON do rastro traz a lista `coletas`).
- **Desempenho.** A máquina continua de pilha, com o monte dos objetos e contagem de referências nas coleções. Cada função ganha, na primeira execução, um código rápido derivado do bytecode (não gravado no bytecode serializado): superinstruções para padrões comuns (local ou constante com conta, comparação com salto, índice de vetor, teste e incremento do `para`) e caches inline de duas entradas para campos e métodos chamados pelo nome, com o número de série da classe como chave. O caminho rápido só é tomado quando nenhuma conferência (limite de passos, coleta, memória, tempo, observador) cairia nas instruções do grupo; os passos, os contadores de `--medir` e `contar operacoes`, o rastreio, o depurador e os erros são os mesmos da execução instrução por instrução (`Vm::modo_referencia`, conferido por `crates/gandr_cli/tests/maquina_rapida.rs`). `gandr medir-desempenho` mede os programas de `benchmarks/`; os números e o que ficou de fora (dobra de constantes, que mudaria os passos mostrados; valor menor ou NaN-boxing) estão em `benchmarks/RESULTADOS.md`.
- **Defeitos internos e erros do sistema.** Um defeito do próprio Gandr (um `panic` do Rust) nunca aparece em inglês: a CLI mostra o erro E3099 em português, com o lugar no código e como relatar; os detalhes técnicos (mensagem original e rastro) só com `GANDR_DETALHES=1`. O perfil `release` usa `panic = "unwind"`, então o servidor de linguagem e o depurador continuam funcionando depois de um defeito (o perfil `web` continua com `abort`). Erros do sistema operacional (arquivo que não existe, falta de permissão, disco cheio) são descritos em português (`gandr_diagnosticos::erro_sistema`).

## 11. Biblioteca padrão

Mesma API em todos os modos (interpretador, navegador, binário), diferente da outra linguagem, onde Node, LLVM e deldel expõem conjuntos diferentes. Escrita em Rust (funções nativas) e no próprio Gandr (estruturas de dados), para o aluno poder ler o código.

*Estado:* o binário é o executável de `gandr compilar programa.gandr`: o próprio runtime com o bytecode serializado (formato versionado em `gandr_bytecode::serial`) e os fontes anexados, um trailer com SHA-256 e a impressão digital da biblioteca, de modo que a API é exatamente a do interpretador; no macOS a carga entra no `__LINKEDIT` e o executável é assinado de novo (`codesign -s -`), e `--runtime` usa o `gandr` de outro sistema. `gandr compilar --para c` traduz um subconjunto (tipos básicos, controle de fluxo, funções com recursão, vetores e textos simples) para C99 legível, com um apoio em C que reproduz a aritmética conferida, a escrita de valores, `leia` e os erros com posição; o que está fora dá E4101, E4102 ou E4103, e `--construir` compila com o `cc`. Classes, dicionários, exceções e o resto da biblioteca ficam de fora do back-end C. Guia em `docs/compilacao.md`.

### 11.1 Global
`escreva`, `leia`, `ajuda`, `tipo de`, `tamanho`, `intervalo`, `texto`, `inteiro`, `real`, `logico`, `caractere`, `vetor`, `tupla`, `conjunto`, `dicionario`, `clonar` (profundo), `mesmo`, `maximo`, `minimo`, `somar`, `ordenar`, `ordenado`, `mapear`, `filtrar`, `reduzir`, `algum`, `todos`, `encontrar`, `encontrarIndice`, `encontrarUltimo`, `encontrarUltimoIndice`, `paraCada`, `enumerar`, `zipar`, `inverter`, `arredondar`, `absoluto`, `aleatorio` (módulo). Todos os nomes da outra linguagem (inclusive `filtrarPor`, `incluido`, `primeiroEmCondicao`, `todosEmCondicao`, `aleatorioEntre`, `longo`, `numero`) existem como apelidos, com comportamento correto (na outra linguagem `algum` e `encontrarIndice` tratam qualquer retorno como verdadeiro e `reduzir` ignora valor inicial 0).

### 11.2 Primitivas por tipo
- **texto**: tudo da outra linguagem (`aparar`, `apararInicio`, `apararFim`, `comecaCom`, `terminaCom`, `concatenar`, `dividir`, `encontrar`, `encontrarUltimo`, `fatiar`, `subtexto`, `inclui`, `inverter` por grafemas, `maiusculo`, `minusculo`, `tudoMaiusculo`, `tudoMinusculo`, `particao`, `substituir`, `tamanho`) mais `substituirTodos`, `repetir`, `contar`, `centralizar`, `preencherEsquerda`, `preencherDireita`, `eNumero`, `eLetra`, `eDigito`, `eEspaco`, `linhas`, `caracteres`, `bytes`, `corresponde(regex)`, `buscarTodos(regex)`, `semAcentos`, `formatar`.
- **inteiro/real**: tudo da outra linguagem (`absoluto`, `arredondarParaBaixo`, `arredondarParaCima`, `formatar`) mais `arredondar(casas)`, `truncar`, `ePar`, `eImpar`, `ePrimo`, `raiz`, `potencia`, `mdc`, `mmc`, `paraBinario`, `paraHexadecimal`, `eFinito`, `eNaN`, `comparar`, `limitar(min, max)`.
- **vetor**: tudo da outra linguagem (`adicionar` variádico de verdade, `empilhar`, `concatenar`, `encaixar`, `fatiar`, `filtrarPor`, `inclui`, `inverter`, `juntar`, `mapear`, `ordenar` com comparador em O(n log n), `paraTupla`, `remover`, `removerPrimeiro`, `removerUltimo`, `somar`, `tamanho`) mais `inserir`, `indice`, `contar`, `limpar`, `copiar`, `vazio`, `primeiro`, `ultimo`, `ordenarPor(chave)`, `embaralhar(semente?)`, `buscaBinaria`, `unicos`, `agrupar`, `janelas`, `pedacos`, `zipar`, `enumerar`, `minimo`, `maximo`, `media`, e as consultas no estilo do LINQ, que devolvem um vetor novo: `agruparPor`, `distintos`, `distintosPor(chave)`, `ordenadoPor(chave)`, `ordenadoPorDecrescente(chave)` (as duas estáveis), `pegar(n)`, `pular(n)`, `pegarEnquanto(f)`, `pularEnquanto(f)`, `maximoPor(chave)`, `minimoPor(chave)` (o primeiro no empate), `contarQuando(f)`, `uniao`, `intersecao`, `exceto` (sem repetição, na ordem do primeiro vetor), `achatar`, `mapearEAchatar(f)` e `paraDicionario(chave, valor?)` (chave repetida dá E3012). Um nome de método do LINQ, das streams do Java, do Python ou do JavaScript que não existe no Gandr dá E2009 com o nome do Gandr como sugestão (`Where` sugere `filtrar`).
- **dicionário**: tudo da outra linguagem (`chaves`, `valores`, `itens`, `contem` sem enxergar o protótipo, `obter`, `mesclar`, `concatenar`, `remover` que diz se removeu, `tamanho`) mais `definirSeAusente`, `contar`, `vazio`, `limpar`, ordem de inserção garantida, chaves de qualquer tipo comparável.
- **tupla**: `paraVetor`, `paraTexto`, `tamanho`, acesso por posição e por nome ordinal.
- **conjunto**: `adicionar`, `remover`, `contem`, `uniao`, `intersecao`, `diferenca`, `diferencaSimetrica`, `eSubconjunto`, `tamanho`.

### 11.3 Módulos padrão
| Módulo | Conteúdo | Cobre na outra linguagem |
|---|---|---|
| `matematica` | constantes, trigonometria, logaritmos, raízes, combinatória, geometria analítica, vetores e matrizes, frações | `compat-matematica` (55 funções, com as fórmulas corrigidas) e `matematica-compat` |
| `estatistica` | média, mediana, moda, variância, desvio padrão, quartis, percentis, assimetria, curtose, correlação (Pearson e Spearman), regressão linear, distribuições normal, binomial e de Poisson, tabela de frequências e histograma | `compat-estatistica` (ampliada) |
| `aleatorio` | `semente`, `inteiro(a, b)`, `real`, `escolher`, `embaralhar`, `amostra` | `aleatorio`, `aleatorioEntre` (com semente, essencial para correção automática) |
| `tempo` | data, hora, duração, fuso, formatação em pt-BR, `cronometro` | `compat-tempo` |
| `texto.formato` | json, csv, yaml, toml | `compat-json`, `compat-csv`, `compat-yaml` |
| `arquivos` | ler, escrever, listar, caminhos | `compat-arquivos` |
| `rede` | cliente HTTP/1.1 (https pelo curl), conexões TCP e servidor HTTP didático | `compat-http` e módulo de rede do node |
| `sistema` | argumentos, ambiente, sair, executar processo | módulos `argumentos` e `processo` |
| `cripto` | hash (md5, sha1, sha256, sha512), HMAC, PBKDF2, AES-256-GCM, base64, cifras didáticas (César, Vigenère, Atbash, transposição, XOR, RSA de brinquedo) | `compat-criptografia` |
| `física` | cinemática, dinâmica, unidades | `compat-fisica` (ampliada) |
| `imagens` | Netpbm e PNG, pixels como matriz | `compat-imagens` |
| `grafico` | tartaruga, desenho 2D, gráficos de dados (no web e no terminal) | `compat-interface-grafica` |
| `brasil` | CPF, CNPJ (também o alfanumérico), CNH, PIS, título, RENAVAM, processo, CEP, telefone, placas, boleto, moeda, extenso, feriados, dias úteis, estados | `compat-brasil`, `brasil-compat` (com o Corpus Christi corrigido) |
| `dados` | tabela de dados no estilo pandas | `compat-dados` |
| `testes` | ver seção 13 | `testes` |
| `estruturas` | `Pilha`, `Fila`, `Deque`, `FilaCircular`, `ListaLigada`, `ListaDuplamenteLigada`, `ListaCircular`, `FilaDePrioridade`, `Heap`, `ArvoreBinaria`, `ArvoreBinariaDeBusca`, `ArvoreAVL`, `ArvoreRubroNegra`, `ArvoreB`, `Trie`, `TabelaHash` (encadeamento) e `TabelaHashAberta` (sondagem linear), `Grafo` (lista de adjacência) e `GrafoMatriz`, `UniaoBusca`, `ConjuntoOrdenado` | não existe na outra linguagem |
| `algoritmos` | ordenações (bolha, seleção, inserção, shell, intercalação, rápida com quatro escolhas de pivô, heap, contagem, radix, baldes), buscas (linear, binária iterativa e recursiva, interpolação), BFS, DFS, ordenação topológica, componentes conexos, ciclos, Dijkstra, Bellman-Ford, Floyd-Warshall, Prim, Kruskal, programação dinâmica clássica (mochila 0/1, LCS, troco, distância de edição, Fibonacci) e backtracking (n rainhas, permutações, subconjuntos), todos instrumentados | não existe na outra linguagem |

Os módulos `estruturas` e `algoritmos` são escritos em Gandr legível, documentados com complexidade, e cada operação emite eventos para o visualizador (seção 12.2).

Estado dos módulos `estruturas` e `algoritmos`: os dois são arquivos `.gandr` embutidos no binário (crate `gandr_padrao_gandr`) e carregados como módulos padrão, também no editor web; o aluno os importa a partir de `#nivel estruturas` (`importar { Pilha, Fila } de estruturas`, `importar tudo como alg de algoritmos`). Toda classe e função exportada tem comentário `///` e cada operação tem `@complexidade`; `gandr ajuda estruturas`, `gandr ajuda estruturas.Pilha`, `gandr ajuda estruturas.Pilha.desempilhar` e `gandr ajuda algoritmos.dijkstra` mostram a documentação, e `gandr fonte estruturas.Pilha` mostra o código. As estruturas são genéricas, percorríveis com `para`, têm `tamanho()`, `vazio()` e `paraTexto()`, e seus campos seguem os nomes do `@visualizar` (`itens`, `cabeca`/`proximo`, `raiz`/`esquerda`/`direita`, `baldes`, `adjacencia`, `pai`, `dados`). Os erros de uso são objetos `ErroDeEstrutura` (exportado pelo módulo) com código do catálogo, explicação e sugestão, mostrados na linha do aluno com a pilha de chamadas: E3009 para tirar de estrutura vazia, E3007 para posição fora, E3008 para chave ou aresta ausente, E3080 para fila circular cheia e E3081 para entrada inválida de algoritmo (pivô desconhecido, peso negativo no Dijkstra, ciclo na ordenação topológica, ciclo negativo). Os algoritmos não usam atalhos nativos para o trabalho principal, então `medir` e `contar operacoes` contam comparações e trocas como no código do aluno (as trocas usam `v.trocar`). `algoritmos.mostrarPassos(verdadeiro)` liga o passo a passo: nos passos importantes os algoritmos marcam o passo com `destacar` (a posição trocada, o vértice atual, os visitados) e chamam `desenhar` no vetor ou no grafo, que sai no terminal, no passo a passo e no editor web. As classes de `estruturas` são marcadas com `@visualizar` nas formas e nos nomes de campos da seção 12.2, então `desenhar(p)` funciona com qualquer uma delas; o `Grafo` guarda sempre o peso (1 quando não se informa), e um grafo com todas as arestas de peso 1 é desenhado sem os pesos. Ficaram de fora: remoção na `ArvoreRubroNegra` e na `ArvoreB` (só inserção e busca), pivô aleatório, ir para a definição dentro dos módulos embutidos no servidor de linguagem e importar os módulos no REPL (E2039).

Estado da implementação (biblioteca):
- Texto é tratado por grafemas estendidos (segmentação escrita à mão, no estilo do UAX #29, sem as regras de conjuntos índicos): `tamanho`, `[i]`, `fatiar`, `subtexto`, `inverter`, `caracteres` e o `para cada` sobre texto contam "ñ", "👍🏽" e "👨‍👩‍👧" como um só caractere.
- Expressões regulares com motor próprio (`regex("padrão", "opções")`): classes, quantificadores gulosos e preguiçosos, grupos de captura (também com nome, `(?<nome>...)`), grupos sem captura, alternância, âncoras, `\d \w \s \b` e as opções `i`, `m` e `s`. Os métodos de texto `corresponde`, `buscar`, `buscarTodos`, `substituirTodos` e `dividir` aceitam texto ou regex; na substituição, `$1` e `$<nome>` trazem os grupos. Padrão inválido dá E3070 e busca que trabalha demais dá E3071.
- Globais e apelidos da outra linguagem da seção 11.1 e os métodos da seção 11.2 existem (inclusive os ordinais da tupla, `t.primeiro` até `t.décimo`). `adicionar` devolve o próprio vetor, `obter(chave, se_ausente)` aceita o valor padrão e `maximo`/`minimo`/`ordenado` aceitam `chave:`.
- `matematica` ganhou combinatória, geometria analítica, vetores e matrizes (determinante e inversa por eliminação de Gauss) e frações exatas (`matematica.fracao`). `aleatorio.amostra` sorteia sem repetição.
- `tempo` tem datas com fuso (padrão UTC-3, Brasília), durações, formatação e nomes em pt-BR e `tempo.cronometro()`. Data inválida dá E3072.
- O módulo da tabela chamado `texto.formato` existe como `formatos`: `json`, `csv`, `yaml`, `toml` e `lerJson`, `lerCsv`, `lerYaml`, `lerToml` (YAML e TOML no subconjunto de configuração: mapas, listas, textos, números, lógicos e tabelas). Dado mal formatado dá E3072.
- `arquivos` lista, junta e separa caminhos, testa existência, copia, move e apaga; `arquivos.abrir(caminho, modo)` devolve um arquivo com `finalizar()`, para usar com `tendo`. `sistema` executa processos (`sistema.executar`, E3073 se não puder rodar), escreve no erro padrão, informa a arquitetura e lê argumentos nomeados (`--nome=valor`).
- `rede` (`conformidade/34_modulos_rede_estatistica_cripto_brasil` e `crates/gandr_cli/tests/rede.rs`): cliente HTTP/1.1 escrito à mão sobre TCP, com `obter`, `enviar`, `atualizar`, `modificar`, `remover` e `requisicao`, cabeçalhos, corpo em texto ou JSON (dicionário e vetor viram JSON com `Content-Type: application/json`), respostas com `Content-Length` ou em pedaços, até 5 redirecionamentos (301, 302 e 303 viram GET; 307 e 308 mantêm o método) e tempo limite em milissegundos (30 s se omitido). A resposta tem os campos `estado`, `mensagem` (em português), `ok`, `url` e `cabecalhos` e os métodos `texto()`, `json()` e `cabecalho(nome)`; `rede.cliente(base, cabecalhos)` guarda a URL base. Endereços `https` usam o programa `curl` do sistema (o Gandr não tem TLS próprio); sem ele, o erro E3085 diz que é preciso instalar o curl, e `rede.httpsDisponivel()` avisa antes. `rede.conectar` e `rede.ouvir` dão conexões TCP (`escrever`, `escreverLinha`, `ler`, `lerLinha`, `lerTudo`, `tempoLimite`, `fechar`, com `tendo`), e `rede.servirHttp(porta, tratador, maximo)` é um servidor HTTP mínimo, que chama o tratador com o método, o caminho, os parâmetros, os cabeçalhos e o corpo. Tudo passa pelo `Ambiente` (`conectar_tcp`, `ouvir_tcp`): o ambiente isolado do corretor, dos testes e do editor web recusa com E3064, e o corretor recusa `importar rede` com E2131. Falha de rede (conexão recusada, endereço que não existe, tempo esgotado, resposta que não é HTTP) dá E3085.
- `estatistica`: as funções amostrais (variância, desvio padrão, covariância, assimetria e curtose como no Excel) dividem por n - 1, e `populacao: verdadeiro` divide por n; percentis e quartis pelo método 7 (o do R e do Excel); Spearman com postos médios nos empates; `normalAcumulada` pela função erro complementar e `normalInversa` pela aproximação de Acklam refinada por um passo de Halley; `moda` e `frequencias` aceitam valores de qualquer tipo; `histograma` usa a regra de Sturges quando o número de classes é omitido.
- `cripto`: md5, sha1, sha256 e sha512 escritos à mão (o SHA-256 da prova do corretor passou a usar o mesmo código), HMAC, PBKDF2, base64, base64url e hexadecimal, conferidos com os vetores dos padrões (RFC 1321, FIPS 180, RFC 4231, RFC 6070, FIPS 197 e os casos do NIST para o GCM). `aes256` é AES-256-GCM no mesmo formato da outra linguagem (chave = SHA-256 da chave, nonce = 12 primeiros bytes do MD5 do vetor, saída em hexadecimal com a etiqueta no fim); `deAes256` devolve nulo se a chave ou o texto estiverem errados. As cifras clássicas (César, Vigenère, Atbash, transposição colunar, XOR, o "menino do Acre" da outra linguagem) e o RSA de brinquedo (n de 16 a 62 bits, primos por Miller-Rabin determinístico) são didáticos, e a ajuda diz isso. `bytesAleatorios`, `textoAleatorio`, `inteiroAleatorio` (sem viés), `uuid` e `sal` pedem bytes seguros ao `Ambiente` (`/dev/urandom`); no ambiente isolado eles vêm da semente, para a saída se repetir. `iguais` compara em tempo constante. Entrada inválida (hexadecimal ou base64 mal formado, chave vazia, algoritmo desconhecido) dá E3086.
- `brasil`: validar, formatar, limpar e gerar CPF, CNPJ (inclusive o alfanumérico, com letras valendo o código ASCII menos 48), CNH, PIS, título de eleitor, RENAVAM e número de processo do CNJ (módulo 97); CEP pelas faixas dos Correios (`estadoDoCep`, `faixasDeCep`; `consultarCep` usa o ViaCEP pela rede), telefone fixo e celular com DDD, placa antiga e Mercosul (e a conversão entre elas), linha digitável de boleto (com o fator de vencimento que recomeçou em 1000 em 22/2/2025), e-mail, moeda (`R$ 1.234,56` e `lerMoeda`), números, valores em reais e ordinais por extenso, estados (sigla, nome, capital, região, código do IBGE), regiões e DDDs por estado. A Páscoa sai do algoritmo de Meeus/Jones/Butcher, e dela saem o Carnaval (47 dias antes), a Sexta-feira Santa (2 antes) e o Corpus Christi (60 depois; a biblioteca usada pela outra linguagem soma 70). `feriados(ano)` marca Carnaval e Corpus Christi como pontos facultativos, inclui Nossa Senhora Aparecida a partir de 1980 e o Dia da Consciência Negra a partir de 2024, e `eDiaUtil`, `diasUteis`, `somarDiasUteis` e `proximoDiaUtil` aceitam datas do módulo `tempo` ou textos como `"25/12/2026"` e devolvem datas do `tempo`. Documento com quantidade errada de dígitos nos formatadores dá E3087 (os validadores devolvem falso).
- `dados` tem a tabela de dados no estilo pandas (`dados.tabela`): criada de um dicionário de colunas, de um vetor de registros (dicionários, registros ou objetos) ou de linhas com nomes de colunas; colunas tipadas (inteiro com real vira real; `nulo` é ausente), `formato`, `colunas`, `tipos`, `cabeca(n)`, `cauda(n)`, `info()`, seleção de colunas e linhas (`t["nota"]` é uma série, `t[2]` é a linha como dicionário, `t[["a", "b"]]` seleciona colunas, `t[máscara]` filtra por um vetor de lógicos, `t["c"] = valores` cria ou troca uma coluna), `filtrar` com função, `ordenar` por uma ou mais colunas (estável, ausentes no fim), `agrupar` por uma ou mais colunas com `soma`, `media`, `contagem`, `minimo`, `maximo`, `mediana` e `agregar` (também desvio padrão, variância, primeiro, último ou uma função), `juntar` (interna, esquerda, direita e externa, com sufixos `_x` e `_y`), `novaColuna` calculada (valores ou função por linha), `removerColunas`, `renomear`, `contarAusentes`, `removerAusentes`, `preencherAusentes`, `descrever` (contagem, média, desvio padrão, mínimo, quartis e máximo por coluna numérica), `dinamica` (tabela dinâmica), `concatenar`, `amostra` com a semente de `aleatorio`, `para cada linha em t` e a exibição alinhada por `escreva` e `paraTexto` (números à direita, reais com as mesmas casas por coluna, tabelas longas cortadas no meio). CSV e JSON por `deCsv`, `lerCsv`, `paraCsv`, `salvarCsv`, `deJson`, `lerJson`, `paraJson` e `salvarJson`, com o leitor de CSV de `formatos`. A série (`dados.serie`) tem as estatísticas, `unicos`, `contarValores`, `mapear` e `filtrar`. Coluna inexistente dá E3008 com sugestão do nome parecido; dados que não formam uma tabela dão E3089.
- `imagens` tem a imagem como matriz de pixels (`imagens.Imagem(largura, altura, cor)`, `obter`, `definir`, `pixels`, `cinzas`, `deMatriz`) e cores RGBA (`imagens.cor`) com 33 nomes em português, `"#rrggbb"`, tuplas e tons de cinza. Lê e grava Netpbm (PBM, PGM e PPM, em texto e binário, com comentários e máximo até 65535) e PNG: a leitura tem inflate (deflate e zlib) escrito à mão, os cinco filtros de linha, entrelaçamento Adam7, paleta, transparência e profundidades de 1 a 16 bits; a gravação usa deflate próprio com Huffman fixo e LZ77, com CRC e Adler-32 corretos. Operações: tons de cinza, negativo, brilho, contraste, limiarização, espelhar na horizontal e na vertical, girar 90 graus (uma ou mais vezes), recortar, redimensionar (vizinho mais próximo e bilinear), convolução com núcleo dado (e os núcleos prontos `desfoque`, `gaussiano`, `nitidez`, `bordas`, `sobelX`, `sobelY` e `relevo`), `desfocar`, `nitidez`, `bordas` (Sobel), histograma por canal, desenho de linha (Bresenham, ou grossa), retângulo, círculo (ponto médio) e polígono, vazados ou cheios, e balde de tinta (`preencher`). `mostrar()` desenha no terminal com meios blocos coloridos (ANSI de 24 bits), reduzindo a imagem grande para 64 colunas (ou a largura dada); no editor web, como figura. Imagem inválida dá E3088 e pixel fora da imagem dá E3007.
- `grafico` tem a tartaruga (`grafico.Tartaruga()`: `frente`, `tras`, `esquerda`, `direita`, `levantar`, `abaixar`, `cor`, `espessura`, `irPara`, `apontar`, `casa`, `circulo` com arco, `preencher(cor, funcao)` e `comecarPreenchimento`/`terminarPreenchimento`, `ponto`, `escrever`, `posicao`, `direcao`), a tela de desenho 2D (`grafico.Tela`: `linha`, `retangulo`, `circulo`, `elipse`, `poligono`, `texto`, `ponto`) e os gráficos de dados `barras`, `linhas`, `dispersao`, `pizza` e `histograma`, com `titulo`, `eixos`, `legenda`, `serie`, `cores` e `tamanho` encadeáveis. Tudo sai em SVG (`paraSvg`, `salvar("x.svg")`) e em PNG pelo rasterizador do módulo `imagens` (`paraImagem`, `salvar("x.png")`; os textos ficam de fora do PNG, porque não há fonte embutida). No terminal, `paraTexto` e `mostrar()` escrevem barras com blocos Unicode (com oitavos), linhas, dispersão e desenhos em pontos braille e a pizza como barras de porcentagem; no editor web, `mostrar()` emite a figura SVG. Dados inválidos dão E3090.
- Figuras na saída: `mostrar()` de gráficos, tartarugas, telas e imagens segue o mesmo caminho do `desenhar(valor)`: escreve a versão em texto e avisa o ambiente de que aquele trecho da saída também é uma figura SVG (`Ambiente::figura`). O terminal, os testes e a conformidade veem só o texto; o editor web recebe as figuras ao lado da saída (`figuras: [{inicio, fim, formato, conteudo}]`, ou trechos `{tipo: "figura"}` na execução com perguntas) e `web/desenhos.js` troca cada trecho pela figura, depois de limpar o SVG. Os valores de biblioteca (`Valor::Nativo`) podem ser percorridos com `para cada` e indexados com `[ ]`.
- Objetos da biblioteca com tipo (seção 3.1): as funções dos módulos declaram o objeto que devolvem (`arquivos.abrir` dá `Arquivo`, `tempo.dataHora` dá `Data`, `dados.tabela` dá `Tabela`, `regex` e o literal `r/.../` dão `Regex`), e os métodos desses objetos são conferidos como os de texto e vetor: método inexistente é E2009 com sugestão, número de argumentos errado é E2006 e argumento do tipo errado é E2002, e o retorno também tem tipo (`tabela.coluna("a")` é `Serie`, `data.somarDias(1)` é `Data`). `buscar` em texto e em regex devolve `Correspondencia?` e pede conferência de nulo. A `Resposta` da rede tem os campos `estado` (inteiro), `mensagem`, `url` e `corpo` (texto), `ok` (lógico) e `cabecalhos`; a `Tabela` aceita `t["coluna"]` (`Serie`), `t[i]` (a linha como dicionário), um vetor de nomes ou de lógicos (`Tabela`), `t["coluna"] = valores` e `para cada linha em t`; `Data`, `Duracao` e `Fracao` se comparam com `<`, `<=`, `>` e `>=`; `tendo` aceita `Arquivo`, `Conexao` e `Servidor`, que têm `finalizar()`. O editor completa os métodos e os campos pelo tipo e o hover mostra o nome do objeto. Os tradutores continuam tratando esses objetos como valores da biblioteca de apoio de cada linguagem (`Gandr.java` no Java).
- Para os módulos abertos (receptores `qualquer`), um literal de vetor ou dicionário onde se espera `qualquer` pode misturar tipos (`{"nome": ["Ana"], "nota": [8.5]}` vira `dicionario<texto, qualquer>`), e os argumentos de um método chamado num valor `qualquer` também são verificados como `qualquer`.
- Da outra linguagem ficam de fora os componentes de janela de `compat-interface-grafica` (janela, botão, caixa de texto), que lá rodam num processo externo; o Gandr desenha na saída (terminal ou editor web) em vez de abrir janelas.
- Ainda faltam os operadores aritméticos diretos entre frações (use os métodos `somar`, `subtrair`, `multiplicar` e `dividir`) e o nome de três níveis `texto.formato`.

## 12. Recursos de ensino (diferenciais)

### 12.1 Níveis por disciplina
Declarados no topo do arquivo (`#nivel algoritmos1`) ou no `pacote.toml` da turma. O compilador recusa recursos acima do nível com mensagem que explica que o recurso existe e em que disciplina será visto.

| Nível | Libera |
|---|---|
| `algoritmos1` | variáveis, tipos básicos, operadores, `se`, `escolha` simples, laços, `escreva`/`leia`, vetores, funções simples; tipos podem ser omitidos |
| `algoritmos2` | matrizes, dicionários, conjuntos, tuplas, recursão, funções de ordem superior, texto avançado, arquivos |
| `poo` | a orientação a objetos inteira: classes, `novo`, visibilidade, herança, interfaces, abstratas, polimorfismo, mesclas, extensões, genéricos, sobrecarga de métodos, construtores e operadores, iteradores próprios, decoradores com reflexão, exceções, registros, enumerações, módulos; anotações obrigatórias em parâmetros e propriedades |
| `estruturas` | módulos `estruturas` e `algoritmos`, opcionais avançados |
| `completo` | tudo: FFI, importação dinâmica, `qualquer` |

*Estado:* o nível `estruturas` libera os módulos `estruturas` e `algoritmos` (seção 11.3); abaixo dele, `importar { Pilha } de estruturas` dá E2050 dizendo que o módulo entra em Estruturas de Dados e sugerindo escrever a própria classe ou declarar `#nivel estruturas`. Os outros módulos padrão (`matematica`, `arquivos`, `rede`, `estatistica`, `cripto`, `brasil`, `dados`, `imagens`, `grafico` e os demais da seção 11.3) não dependem do nível: valem em todos, como no `completo`, e o que limita `arquivos`, `sistema` e `rede` é o ambiente isolado e a caixa de areia do corretor (E3064 e E2131). Os opcionais avançados (`?.`, `??`, `!`, `??=`, `se var`) já valem desde `poo`, junto com os anuláveis, e o nível `completo` libera tudo.

*Estado:* a partir de `poo`, propriedade de classe sem tipo escrito (`saldo = 0`) dá E2013 com o tipo inferido na sugestão (`saldo: inteiro = ...`), como já acontecia com parâmetros.

*Estado:* em `algoritmos1` os métodos de texto são só os básicos (`tamanho`, `vazio`, `maiusculo`, `minusculo`, `aparar`, `contem`/`inclui`, `comecaCom`, `terminaCom`, `eNumero`, `comparar`); os demais (`dividir`, `substituir`, `fatiar`, `encontrar`, `inverter`, `contar`, `linhas`, `caracteres`, `repetir`, `semAcentos`) são texto avançado e dão E2050 até `algoritmos2`.

O professor pode criar níveis próprios (lista de recursos permitidos e proibidos), por exemplo proibir `ordenar()` numa lista em que o aluno deve implementar a ordenação.

Estado da implementação: o `pacote.toml` mais próximo do programa (na pasta dele ou acima) pode ter `[turma]` com o `nivel` padrão dos programas e níveis próprios em `[niveis.nome]`, com `base` (um nível da linguagem), `descricao`, `permitidos` (recursos liberados acima da base, com os nomes das mensagens E2050, como `"recursão"`) e `proibidos` (funções e métodos, como `"ordenar"` ou `"vetor.somar"`, recusados com E2150). O programa escolhe o nível com `#nivel nome`, e `gandr executar --nivel nome` impõe um nível (da linguagem ou da turma) a todos os arquivos. A verificação, o servidor de linguagem e o depurador aplicam os mesmos níveis. `gandr novo turma pasta` cria um modelo com dois níveis próprios, exemplos e um exercício; `gandr novo projeto pasta` cria um projeto com módulo e teste.

### 12.2 Memória visível
- `gandr executar --passo-a-passo programa.gandr` no terminal e o painel "Memória" no editor web e no VS Code mostram, a cada passo: quadros da pilha com variáveis, objetos no montão com identificador, setas de referência, valores de vetores e dicionários, e o trecho do código em execução.
- **Voltar no tempo**: a VM grava um registro de eventos e instantâneos periódicos; o aluno arrasta uma linha do tempo para frente e para trás.
- Desenhos específicos para estruturas da biblioteca (lista ligada como caixas e setas, árvore como árvore, grafo como grafo, heap como árvore e vetor), e para classes do aluno marcadas com `@visualizar(como: "lista")`.
- Funções embutidas `memoria()` (imprime o estado atual como texto) e `pausar()` (ponto de parada no código).
  - `memoria()` escreve a pilha (cada quadro com suas variáveis, do mais recente ao programa principal), as globais já declaradas e o montão, com os objetos numerados na ordem em que aparecem (`#1`, `#2`...). A saída é estável e pode ser comparada em testes.
  - `pausar()` avisa o observador da execução (depurador, `--passo-a-passo`); sem observador, num terminal interativo, mostra a memória e espera Enter; sem terminal (entrada redirecionada, testes) não faz nada.
- Explicação em texto de cada passo (modo acessível e para leitor de tela): "linha 5: a variável `i` passou de 2 para 3".

Estado da implementação: `gandr executar --passo-a-passo`, `gandr rastrear` (em texto) e o voltar no tempo do depurador gravam a execução inteira, sem o antigo teto de 10.000 passos: cada passo guarda só a linha e a saída até ali, e a memória completa fica guardada de N em N passos (N começa em 32 e dobra quando passam de 512 retratos). Para ver um passo sem retrato, o programa é reexecutado do início com a mesma entrada, a mesma semente de números aleatórios e os mesmos argumentos, e os retratos de uma janela em volta do passo ficam guardados para andar sem reexecutar de novo. Os números dos objetos (`#1`, `#2`...) valem dentro de um passo e entre passos vizinhos; de uma reexecução para outra podem mudar. `gandr rastrear --json` continua com teto (`--max-passos`, padrão 10.000), porque o JSON leva a memória de cada passo. O relógio (`tempo.milissegundos`) não é repetido na reexecução. O disco e os programas externos são: a primeira execução anota a resposta de cada uso de `arquivos` e de `sistema.executar`, e a reexecução recebe as mesmas respostas na mesma ordem, sem gravar os arquivos de novo nem ler o que a primeira execução deixou. No depurador (`gandr dap` e `gandr depurar`), voltar um passo e voltar até o ponto de parada anterior usam a mesma reexecução, que repete também as variáveis mudadas pelo depurador; o depurador ainda muda variáveis locais e globais com o programa parado e para em todos os erros ou só nos não tratados, conforme o filtro escolhido no editor.

Estado dos desenhos: `@visualizar(como: "forma", opcoes)` marca uma classe com uma das formas `pilha`, `fila`, `deque` (campo `itens`), `fila_circular` (`itens`, `inicio` e `quantidade`: os lugares do vetor, os livres tracejados, a frente, o fim e a volta do último lugar para o primeiro), `lista` (`cabeca`, nós com `valor` e `proximo`), `lista_dupla` (mais `cauda` e `anterior`), `arvore` (`raiz`, nós com `esquerda` e `direita` ou com o vetor `filhos`; a opção `rotulo` mostra outro campo do nó, e um campo `cor` com "vermelho" ou "preto" pinta o nó), `heap` (árvore e vetor com índices), `tabela_hash` (`baldes`, com pares ou nós), `grafo` (`adjacencia`, vizinhos ou pares (vizinho, peso), e o lógico `dirigido`, que sem o campo é deduzido da simetria), `união_busca` (`pai`), `matriz` (`dados`) e `no` (só marca a classe do nó, e pode renomear os campos dele). As opções nomeadas trocam o nome de cada campo (`inicio: "primeiro"`, sem diferença de acento). O verificador recusa forma ou opção desconhecida (E2160, com a forma mais parecida na sugestão), campo que não existe (E2161, com o nome parecido) e campo de tipo que não serve à forma (E2162), e `@visualizar` em função ou método dá E2040; a reflexão mostra o decorador. `desenhar(valor)` escreve o desenho em texto (caixas e setas Unicode; árvore de cima para baixo com ramos; grafo como lista de adjacência e, se couber, também numa grade; heap como árvore e vetor; tabela hash com os baldes) e `desenhar(valor, formato: "svg")` devolve o SVG (árvore pelo algoritmo de Reingold e Tilford, grafo em camadas quando é dirigido sem ciclos e em círculo nos outros casos, listas em linha com setas); vetores, matrizes, tuplas, conjuntos e dicionários também se desenham sem decorador, e objeto sem forma dá E3082. Estruturas com ciclos não travam: a lista circular desenha a volta e o nó já visto numa árvore aparece como `↺`, e cada desenho para em 100 elementos. Os destaques vêm do método opcional `destaques()` (um dicionário de rótulo para valor, nó, índice, par de vértices ou vetor deles) e de `destacar(estrutura, rotulo, valor)`, que vale só para o próximo desenho; no texto cada rótulo ganha uma marca (●, ◆, ■...) e uma legenda, no SVG uma cor. `memoria()` termina com os desenhos das estruturas marcadas, o `--passo-a-passo` desenha as que mudaram em cada passo, `gandr rastrear --json` traz em cada passo `desenhos` (texto e a cena em pixels para o editor web), o depurador mostra a variável virtual `desenho` nos objetos marcados, e `gandr desenhar programa.gandr --formato svg --saida pasta/` grava um arquivo por chamada de `desenhar` ou, sem chamadas, por passo em que uma estrutura muda. No SVG cada peça leva uma classe `d-*` e o arquivo solto sai com as cores claras; no editor web e no app essas classes pintam o desenho com as cores do tema (claro ou escuro, sem fundo próprio), no estilo do site: células arredondadas com o valor em fonte monoespaçada, o copo da pilha com o topo em verde, o tubo da fila com frente e fim. No editor web, `desenhar` aparece como figura na saída (um tipo de saída genérico, documentado em `web/LEIA-ME.md`) e o painel Memória desenha as estruturas a cada passo da linha do tempo. O rastro não roda código do aluno, então ali só valem os destaques de `destacar`.

No editor, o passo a passo desenha todo valor do programa sem decorador nenhum, com o nome da variável: vetores, matrizes, tuplas, conjuntos e dicionários como casas; objetos e registros como cartões; coleções de objetos da mesma classe como tabela; texto percorrido como letras. Objetos ligados entre si viram lista, lista dupla ou circular, árvore, grafo ou tabela hash conforme as ligações que têm na memória, com qualquer nome de classe e de campo; pilha, fila, heap e união e busca feitos sobre um vetor são reconhecidos pelo nome da classe e dos campos. Quando as ligações servem a mais de uma forma, o desenho mostra só os objetos e as setas. O painel escreve a forma que deduziu, e `@visualizar`, quando existe, vale mais que a dedução. As marcas (a casa lida, a escrita, as que o laço já percorreu) vêm das leituras e escritas que a máquina fez ao reexecutar o passo, nunca de uma dedução pelo texto do programa; do texto sai só que variável serve de índice para que estrutura.

### 12.3 Complexidade e medição
```gandr
var r = medir {
    ordenarPorInsercao(v);
};
escreva(r.comparacoes, r.trocas, r.passos, r.tempo);

contar operacoes(n) para n em [100, 1000, 10000] {
    buscaLinear(gerarVetor(n), -1);
}   // escreve a tabela n x operações, um gráfico de barras e a ordem de crescimento estimada

escreva(complexidade(funcao(n) { buscaLinear(gerarVetor(n), -1); }, [100, 1000, 10000]));   // O(n)
```
Contadores de comparações, atribuições, acessos a vetor, chamadas e alocações, além de tempo. Gráfico gerado no editor web e em SVG pela CLI.

- `medir { bloco }` é uma expressão: roda o bloco e devolve um registro `Medicao` com os campos `comparacoes`, `trocas`, `atribuicoes`, `acessos`, `chamadas`, `alocacoes`, `passos` (inteiros) e `tempo` (real, em milissegundos). O bloco lê e muda as variáveis de fora; `retorna` dentro dele é erro (E1006). `escreva(r)` mostra `Medicao: 6 comparacoes, 4 trocas, ...`. Só o bloco é contado: `medir { }` dá zero em tudo.
- O que conta como **troca**: a atribuição em tupla que troca duas posições do mesmo vetor (`v[i], v[j] = v[j], v[i]`) e o método `v.trocar(i, j)` (que também conta 4 acessos e 2 atribuições). Trocar duas variáveis simples (`a, b = b, a`) não é troca de vetor e não conta.
- `contar operacoes(TAMANHO) para n em LISTA { bloco }`: para cada valor de `n` da lista, roda o bloco e conta **comparações + atribuições + acessos** (se as três derem zero, conta os passos da máquina). `TAMANHO` é o valor de n mostrado na tabela (uma expressão em `n`; os parênteses podem ser omitidos e então vale o próprio `n`). A tabela é escrita depois de todas as rodadas.
- A ordem de crescimento é escolhida entre O(1), O(log n), O(n), O(n log n), O(n²), O(n³) e O(2ⁿ): vence a candidata f(n) para a qual operações / f(n) varia menos (em escala logarítmica). São precisos pelo menos dois tamanhos diferentes; tamanhos que crescem bastante (10 vezes) dão estimativas melhores. Operações feitas dentro de funções da biblioteca (como `vetor(n, 0)` ou `ordenar()`) não são contadas como comparações ou acessos.
- `complexidade(f, tamanhos)` faz a mesma estimativa sem escrever a tabela e devolve o texto, por exemplo `"O(n²)"` (tamanhos padrão: 10, 100 e 1000).

Estado da implementação: `gandr executar programa.gandr --grafico contagem.svg` grava, além da tabela, um gráfico de barras em SVG para cada `contar operacoes` do programa (o segundo vira `contagem-2.svg`, e assim por diante), com a medida contada e a ordem de crescimento estimada no título.

### 12.4 Diagramas a partir do código
- `gandr diagrama classes` gera diagrama de classes UML (Mermaid `classDiagram`, PlantUML e SVG) com herança, interfaces, composição, visibilidade e multiplicidade inferida dos tipos. A outra linguagem não gera diagrama de classes.
- `gandr diagrama fluxo funcao` gera fluxograma (Mermaid e SVG) cobrindo todos os construtos (o da outra linguagem deixa 11 construtos como "não implementado").
- `gandr diagrama chamadas` gera a árvore de recursão de uma execução (ótimo para Fibonacci e merge sort).

Estado da implementação (fase 3): os diagramas saem em `--formato mermaid|plantuml|svg` (o fluxograma em Mermaid ou SVG; a árvore de chamadas também em `texto`) e `--saida arquivo`; `chamadas` aceita `--entrada` para programas que usam `leia`. O editor web desenha o diagrama de classes, o fluxograma e a árvore de chamadas em SVG.

### 12.5 Para o professor
- **Formato de exercício** (`exercicio.toml`): enunciado em Markdown, nível, arquivos iniciais, testes públicos e ocultos (entrada e saída esperada, ou testes em Gandr), limites de tempo e memória, funções proibidas, pesos e rubrica.
- `gandr corrigir exercicio.toml respostas/` roda cada resposta em sandbox (sem arquivos, rede ou FFI, com limite de passos e memória), gera nota, relatório por aluno e planilha CSV, e saída JUnit e TAP para integração contínua.
- Plataforma de turmas própria (contas, turmas, atividades com prazo e nota, painel do professor; veja o estado abaixo) e exportação para Google Classroom em fase posterior.
- Detecção de similaridade entre respostas por comparação de árvores (para apoiar a verificação de plágio, sempre com revisão humana).
- Modo prova: nível travado, bibliotecas restritas e registro de execuções.

Estado da implementação (fase 3), com o guia completo em [`docs/testes-e-corretor.md`](testes-e-corretor.md):
- `exercicio.toml` aceita `titulo`, `nivel`, `enunciado` (ou `enunciado_arquivo`), `arquivo_inicial` (ou `arquivo_inicial_arquivo`), `funcoes_proibidas`, `limite_passos`, `limite_tempo_ms`, `limite_memoria_mb`, `testes_gandr`, `peso_testes_gandr`, `desconto_funcao_proibida`, `modo_prova`, `modulos_permitidos`, `pacotes_permitidos`, a rubrica (`[[criterio]]` com `nome`, `peso` e `testes`, `sem_funcoes_proibidas`, `compila` ou `manual`) e uma tabela `[[teste]]` por caso, com `nome`, `entrada`, `saida`, `peso` e `oculto`. `gandr exercicio novo` cria um modelo, `gandr exercicio verificar` confere o arquivo e `gandr exercicio empacotar` gera o `exercicio.json` (formato `gandr-exercicio-1`, só com os testes públicos) que o editor web abre por `?exercicio=endereco` ou pelo botão Abrir exercício.
- O editor web baixa a resposta como `nome-do-aluno.gandr`, começando com `// exercício: <titulo>` e `// aluno: <nome>`; o corretor lê o nome do aluno dessa linha ou, sem ela, do nome do arquivo. Respostas em `.alg` e `.por` também são corrigidas.
- A caixa de areia impõe o nível do exercício, recusa `importar` de `arquivos`, `sistema` e `rede` (E2131), detecta funções proibidas pela árvore sintática, em chamadas e métodos (E2130, nota zero ou o desconto configurado), e para laços infinitos pelo limite de passos (10 milhões se omitido), de tempo (2 s por teste) e de memória (256 MiB por teste). A resposta roda num ambiente isolado (sem disco, rede nem variáveis do sistema; `tempo.dormir` não espera de verdade). O modo prova trava o nível (qualquer outro `#nivel` é recusado), restringe os módulos a `modulos_permitidos` e registra cada correção em `prova.log` com horário e SHA-256 da resposta. Com rubrica, a nota é a soma ponderada dos critérios e o relatório mostra a tabela da rubrica (critérios manuais ficam "a avaliar"). `--similaridade[=limiar]` compara as respostas pela árvore sintática normalizada (nomes, comentários e espaços não contam; o arquivo inicial é descontado) e grava `similaridade.csv`, com a coluna `revisao` do professor mantida entre correções, e `similaridade.md` com os dois códigos de cada par.
- A saída é comparada primeiro exatamente; se diferir, são tolerados espaços e tabulações no fim das linhas e a falta da quebra de linha final.
- Os módulos embutidos escritos em Gandr (`estruturas` e `algoritmos`) entram na correção como os nativos: a resposta que os importa é compilada junto com eles, e `modulos_permitidos` também os aceita e os recusa (E2131).
- *Estado (fase 5):* o banco [`exercicios/`](../exercicios/LEIA-ME.md) tem 123 exercícios no formato do corretor (40 de Algoritmos 1, 30 de Algoritmos 2, 25 de POO e 25 de Estruturas de Dados), por disciplina e assunto, cada um com testes públicos e ocultos e uma pasta `professor/` com o gabarito e respostas erradas típicas; a primeira linha de cada errada (`// espera: ...`) diz o que o relatório precisa apontar. O teste `banco_exercicios` corrige tudo a cada `cargo test`: os gabaritos tiram 10 e as erradas são recusadas pelo motivo esperado. O livro-texto [`docs/livro`](livro/LEIA-ME.md) (29 capítulos das quatro disciplinas e 8 apêndices) tem cada bloco `gandr` executado pelo teste `livro`, que confere a saída ou o erro mostrado logo abaixo; `gandr livro` lista, mostra e busca os capítulos no terminal.

Estado da implementação (fase 5):
- Similaridade: `gandr similaridade respostas/ [--limite 0.8] [--base modelo.gandr] [--saida relatório.html|json|texto]` compara as respostas duas a duas por três medidas resistentes a disfarces: tokens normalizados (nomes, números e textos genéricos, comentários e espaços ignorados, laços igualados) com ladrilhos de no mínimo 8 tokens (Greedy String Tiling), winnowing de 5-gramas de tokens (como o MOSS) e a sequência de nós da árvore sintática de cada função (com `para` reescrito como `enquanto`, `x = x + 1`, `x += 1` e `x++` igualados; a ordem das funções não conta). A semelhança é a média das duas medidas mais altas; o código do professor é descontado nas três. O relatório HTML é autocontido, com os trechos coincidentes lado a lado e realçados, e todos os formatos avisam que a semelhança é um indício, não uma prova. `gandr corrigir --similaridade` grava `similaridade.html`, `.md` e `.csv` (com as três medidas e a coluna `revisao` mantida).
- Turmas: `gandr turmas servir --config turmas.toml` (crate `gandr_turmas`, HTTP sobre a biblioteca padrão, SQLite no servidor) é a plataforma de turmas do Gandr. Contas com e-mail e senha (Argon2id, sessão em cookie `HttpOnly`, token anti-CSRF), turmas com código de entrada e importação da lista, atividades (exercício com abertura, prazo, nota máxima, limite de tentativas e desconto do atraso, valendo a melhor tentativa; ou prova com janela de horário, valendo a última entrega de cada questão), correção numa fila com `corretores` vagas e o painel do professor aberto pela turma. HTTPS fica com um proxy reverso (nginx ou Caddy). Erros E2200 (`turmas.toml` inválido, inclusive o `lti.toml` antigo, que não vale mais) e E2203 (pedido recusado pelo servidor: sessão, turma, horário, tentativas ou prova terminada). Guia em [`docs/turmas.md`](turmas.md). O LTI 1.3 saiu: o Moodle, o Canvas e o Blackboard não são mais usados. A exportação para o Google Classroom continua para depois.
- Gandr em páginas de aula: `web/gandr-script.js`, incluído em qualquer HTML, executa cada `<script type="text/gandr">` no `gandr.wasm` do editor (sem servidor) e mostra a saída logo depois do script ou no elemento de `data-saida`, com `data-entrada`, `data-botao` (executa no clique), `data-mostrar-codigo` e os erros formatados como no terminal (código, trecho com `^^^`, sugestão). Exemplo em `web/exemplos/script.html`; documentação em `web/LEIA-ME.md`.

### 12.6 Ajuda embutida
`ajuda` (como na outra linguagem) para palavra-chave, tipo, função, método, módulo e classe do usuário, gerada da mesma documentação que o editor usa. `ajuda(erro)` explica a última mensagem de erro.

```gandr
ajuda();                  // lista os assuntos
ajuda("para");            // palavra-chave, com exemplo
ajuda("vetor.ordenar");   // método de um tipo
ajuda(tamanho);           // função da biblioteca (pelo valor ou pelo nome)
ajuda("matemática");      // módulo padrão
ajuda(Conta);             // classe do programa: campos, métodos, tipos e comentários ///
```

Na linha de comando: `gandr ajuda texto.dividir`, `gandr ajuda "contar operações"` ou `gandr ajuda Conta programa.gandr` (classes e funções do arquivo); `gandr ajuda` sem nome mostra a ajuda da linha de comando. Para um nome desconhecido a ajuda sugere o mais parecido ("Você quis dizer `enquanto`?"). O texto vem das descrições da biblioteca padrão e de um catálogo curto de palavras-chave, com um exemplo cada.

Estado da implementação: `ajuda("E3007")` e `gandr ajuda E3007` explicam um código do catálogo de erros e avisos (o mesmo texto de `gandr explicar`). Dentro de um `pegue`, `ajuda(erro)` mostra a classe e a mensagem daquele erro e, para os erros da máquina, a explicação do código dele; um erro criado pelo programa (`falhar Erro("...")`) mostra a mensagem e a ajuda da classe.

## 13. Testes embutidos
```gandr
importar { teste, grupo, afirmar, antesDeCada } de testes;

grupo("Pilha", funcao() {
    var p: Pilha<inteiro>;
    antesDeCada(funcao() { p = novo Pilha(); });

    teste("empilhar aumenta o tamanho", funcao() {
        p.empilhar(1);
        afirmar.igual(p.tamanho(), 1);
    });

    teste.parametrizado("soma", [(1, 2, 3), (2, 2, 4)], funcao(a, b, esperado) {
        afirmar.igual(a + b, esperado);
    });
});

@teste
funcao testeRaiz() {
    afirmar.aproximado(raiz(2), 1.41421, tolerancia: 1e-5);
}
```
Cobre tudo da outra linguagem (`teste`, `grupo`, `pular`, `apenas`, quatro ganchos, `igual`, `diferente`, `verdadeiro`, `falso`, `nulo`, `erro`, arquivos `*.teste.gandr`, cobertura LCOV) e acrescenta igualdade estrutural com diferença destacada, `aproximado`, `contem`, `tipo`, `maiorQue`, `menorQue`, `lanca(TipoDeErro)`, mensagem personalizada, testes parametrizados, limite de tempo por teste, testes de entrada e saída (`afirmar.saida(programa, entrada, esperado)`), modo observação, relatórios JUnit, TAP e JSON.

Estado da implementação (fase 3):
- `teste`, `grupo`, os quatro ganchos e `resumo` são importados de `testes`; `afirmar` está sempre disponível. `teste.pular`, `teste.apenas` e `teste.parametrizado` também existem com os nomes `pularTeste`, `apenasTeste` e `testeParametrizado`, para importar pelo nome.
- `gandr testar [arquivos ou pastas]` acha os `*.teste.gandr`, roda cada teste com seu próprio limite de passos (`--passos`) e de tempo (`--limite-tempo ms`), aceita `--filtro`, `--formato texto|tap|junit|json`, `--saida`, `--cobertura` e `--lcov caminho`. Funções com `@teste` e `afirmar.saida` só rodam em `gandr testar` e na aba Testes do editor web.
- Os blocos `@exemplo` dos comentários de documentação viram testes: `gandr testar` acha os arquivos `.gandr` comuns que têm exemplos e roda cada bloco depois do código do arquivo. As linhas do bloco que começam com `=>` dizem o que o exemplo deve escrever; sem elas, basta o exemplo rodar sem erro. O bloco vai até a próxima marca (`@retorna`, `@exemplo` etc.) ou o fim do comentário, e cercas ```` ``` ```` são ignoradas.
- `gandr testar --observar` roda de novo a cada arquivo `.gandr` salvo. A seção `[testes]` do `pacote.toml` (`pastas`, `limite_tempo_ms`, `passos`) dá os padrões.
- A cobertura LCOV traz linhas (`DA`), funções (`FN`/`FNDA`) e ramos (`BRDA`) de `se`, `enquanto`, `para` e `escolha`.
- A aba Testes do editor web roda os `*.teste.gandr` do projeto aberto no navegador, com limite de passos por teste e filtro pelo nome; lá não há cobertura nem formatos de saída.

## 14. Dialetos e compatibilidade
O Gandr tem uma árvore sintática central; dialetos são front-ends que produzem essa árvore e herdam verificador, VM, depurador, visualizador, LSP e corretor.

| Dialeto | Extensão | Prioridade |
|---|---|---|
| Gandr padrão | `.gandr` | fase 1 |
| Compatibilidade outra linguagem (roda programas outra linguagem sem mudar, com avisos de migração) | `.compat`, `.egua` | fase 3 |
| VisuAlg | `.alg` | fase 3 |
| Portugol Studio | `.por` | fase 3 |
| Pituguês e sintaxe por indentação estilo Python | `.pitu`, `.pitugues` | fase 5 |
| Potigol, Mapler, Calango, Portugol IPT | `.poti`, `.mapler`, `.calango`, `.ipt` | fase 5 |
| BIRL, Égua clássico, Prisma, Tenda, Guarani | `.birl`, `.egua`, `.prisma`, `.tenda`, `.guarani` | fase 5 (curiosidade) |

O modo de compatibilidade outra linguagem é estratégico: permite que turmas que já usam outra linguagem migrem trazendo o código.

Estado da implementação (fase 3): VisuAlg, Portugol Studio e outra linguagem são traduzidos para a árvore do Gandr pela crate `gandr_dialetos`. `gandr programa.alg` roda direto, os erros (de tipos e de execução, também em `gandr verificar`, no servidor de linguagem e no depurador) apontam para a linha e o texto do arquivo original, com uma nota que mostra a linha traduzida quando ela difere, e `gandr traduzir programa.alg [--saida programa.gandr]` grava a tradução, que evita conversões e parênteses desnecessários (variáveis da outra linguagem que só guardam inteiros viram `inteiro`, e `escreva("...\n")` do Portugol Studio vira um `escreva` simples). O servidor de linguagem, o depurador e o corretor aceitam os três. Os programas de teste dos dialetos VisuAlg e Portugol Studio, e uma amostra dos testes do interpretador do núcleo da outra linguagem (70 que passam e 44 pendentes, um por recurso ainda não traduzido), vêm da outra linguagem e ficam em `terceiros/compat/`, com a licença MIT original e um `NOTICE`.

Estado da implementação (fase 5): Pituguês, Potigol, Calango, Mapler, Portugol IPT, BIRL, Prisma, Tenda e Guarani também são traduzidos pela crate `gandr_dialetos` (o Égua clássico usa o tradutor da outra linguagem, que aceita `senãose`; o Rantiaquin não tem código na outra linguagem). Os quatro imperativos clássicos e o BIRL saem com os tipos do Gandr; os dinâmicos usam a árvore da outra linguagem, e nos que não declaram variáveis a primeira atribuição vira `var`. O dialeto vem de `gandr traduzir arquivo --de <dialeto>`, da diretiva `#dialeto nome` na primeira linha (que vale mais do que a extensão; nome desconhecido dá E1512) ou da extensão. O recuo errado do Pituguês dá E1511 e o recurso que o Gandr ainda não traduz dá E1506. Os 63 programas próprios de `conformidade/38_dialetos_restantes` (com entrada e erros esperados) rodam no teste `dialetos_restantes`; o guia com uma seção e uma tabela de equivalência por dialeto, e o que fica de fora, está em [`docs/dialetos.md`](dialetos.md).

Estado da implementação (tradução para outras linguagens): `gandr traduzir programa.gandr --para python|javascript|java [--saida pasta] [--forçar]` converte o programa verificado (e os módulos que ele importa, um arquivo para cada; os de um pacote vão para `pacotes/<nome>/`) em Python 3, JavaScript ES2020 ou Java 17, pela crate `gandr_tradutores` (trait `Tradutor`), com um módulo de apoio gerado junto (`gandr_apoio.py`, `gandr_apoio.js` ou `Gandr.java`) que tem as funções da biblioteca com os mesmos nomes e o mesmo comportamento. No Java o código sai com tipos: classes, `record`, `enum`, `sealed interface` para enumerações com dados, `List`, `Map` e `Set`, e os módulos `estruturas` e `algoritmos` são traduzidos junto (o desenho deles vira comentário e `algoritmos.mostrarPassos` dá E4001). O que só existe dentro do Gandr (`medir`, `contarOperacoes`, `memoria()`, `pausar()`, `ajuda`, `refletir`, o corretor, os desenhos) dá o erro E4001, a biblioteca que ainda não tem apoio (no Python e no JavaScript, também os módulos `estruturas` e `algoritmos`, escritos em Gandr) dá E4002 e `#nivel` dá o aviso W0401; `--forçar` traduz assim mesmo, com comentários no lugar. Sem `--para`, `gandr traduzir` continua convertendo os dialetos para Gandr. O editor web mostra a tradução no botão Ver em Python/JS. Um bloco `externo` também dá E4001, porque chama código nativo pela máquina do Gandr. Dos 465 programas de `conformidade/` sem erro esperado, 342 são traduzidos para Python e JavaScript e 341 dão a mesma saída em cada um; 352 são traduzidos para Java e 351 dão a mesma saída; o guia, com as diferenças de comportamento e a lista do que fica de fora, está em [`docs/traducao.md`](traducao.md).

## 15. Gramática formal (núcleo, EBNF)

```ebnf
programa        = { diretiva } { declaracao } ;
diretiva        = "#" ( "nível" IDENT | "paradigma" IDENT ) ;

declaracao      = [ decoradores ] ( decl_var | decl_const | decl_funcao | decl_classe
                | decl_interface | decl_mescla | decl_enum | decl_registro | decl_extensao
                | decl_tipo | importar | exportar | instrucao ) ;
decoradores     = { "@" nome_pontuado [ "(" [ args_nomeados ] ")" ] } ;

decl_var        = ( "var" | "variável" ) alvo_decl [ ":" tipo ] [ "=" expressao ] fim ;
decl_const      = ( "const" | "constante" | "fixo" ) alvo_decl [ ":" tipo ] "=" expressao fim ;
alvo_decl       = IDENT { "," IDENT } | "(" alvo_decl { "," alvo_decl } ")"
                | "[" IDENT { "," IDENT } [ "," "..." IDENT ] "]" | "{" IDENT { "," IDENT } "}" ;

decl_funcao     = [ "exportar" ] "função" IDENT [ genericos ] "(" [ params ] ")" [ ":" tipo ] bloco ;
params          = param { "," param } ;
param           = [ "..." ] IDENT [ ":" tipo ] [ "=" expressao ] ;
genericos       = "<" IDENT [ ":" tipo { "+" tipo } ] { "," IDENT [ ":" tipo ] } ">" ;

decl_classe     = [ "exportar" ] { "abstrata" | "final" | "estrangeira" | "estático" } "classe" IDENT [ genericos ]
                  [ "herda" tipo ] [ "implementa" tipo { "," tipo } ] [ "mescla" tipo { "," tipo } ]
                  "{" { membro } "}" ;
membro          = [ decoradores ] [ visibilidade ] { "estático" | "abstrato" | "final" }
                  ( propriedade | metodo | construtor | acessor | sobrecarga | aninhada ) | bloco_modificador ;
aninhada        = decl_classe | decl_interface | decl_registro | decl_enum ;
visibilidade    = "público" | "privado" | "protegido" ;
bloco_modificador = ( visibilidade | "estático" | "abstrato" ) "{" { membro } "}" ;
propriedade     = IDENT ":" tipo [ acessores_auto ] [ "=" expressao ] fim ;
acessores_auto  = "{" "obter" ";" [ [ visibilidade ] "definir" ";" ] "}" ;
metodo          = IDENT [ genericos ] "(" [ params ] ")" [ ":" tipo ] ( bloco | fim ) ;
construtor      = "construtor" "(" [ params ] ")" bloco ;
acessor         = ( "obter" IDENT ":" tipo bloco ) | ( "definir" IDENT "(" param ")" bloco ) ;
sobrecarga      = "operador" OP "(" [ params ] ")" [ ":" tipo ] bloco ;

decl_interface  = [ "exportar" ] "interface" IDENT [ genericos ] [ "herda" tipo { "," tipo } ]
                  "{" { assinatura | ( "padrão" metodo ) } "}" ;
decl_mescla     = [ "exportar" ] "mescla" IDENT "{" { membro } "}" ;
decl_enum       = [ "exportar" ] "enumeração" IDENT [ genericos ] "{" variante { "," variante } [ "," ] "}" ;
variante        = IDENT [ "(" campo { "," campo } ")" ] ;
decl_registro   = [ "exportar" ] "registro" IDENT [ genericos ] "{" campo { "," campo } [ "," ] "}" ;
campo           = IDENT ":" tipo [ "=" expressao ] ;
decl_extensao   = "extensão" tipo "{" { metodo } "}" ;
decl_tipo       = "tipo" IDENT [ genericos ] "=" tipo fim ;

importar        = ( "importar" ( nome_pontuado | TEXTO )
                | "importar" "{" item_imp { "," item_imp } "}" "de" ( nome_pontuado | TEXTO )
                | "importar" "tudo" "como" IDENT "de" ( nome_pontuado | TEXTO ) ) fim ;
item_imp        = IDENT [ "como" IDENT ] ;
exportar        = "exportar" ( declaracao | "{" item_imp { "," item_imp } "}" [ "de" ( nome_pontuado | TEXTO ) ] ) ;

instrucao       = se | enquanto | fazer | repita | para | escolha | tente | tendo | rotulado
                | "retorna" [ expressao ] fim | "produzir" expressao fim
                | "sustar" [ IDENT ] [ expressao ] fim
                | "continua" [ IDENT ] fim | "falhar" expressao fim
                | "asserção" expressao [ "," expressao ] fim | expressao fim | bloco ;
se              = "se" ( expressao | "var" padrao "=" expressao ) bloco [ "senão" ( se | bloco ) ] ;
enquanto        = "enquanto" ( expressao | "var" padrao "=" expressao ) bloco ;
fazer           = ( "fazer" | "faça" ) bloco "enquanto" expressao fim ;
repita          = "repita" bloco "até" expressao fim ;
para            = "para" IDENT "de" expressao "até" expressao [ "passo" expressao ] bloco
                | "para" padrao "em" expressao bloco
                | "para" "cada" padrao ( "em" | "de" ) expressao bloco [ "senão" bloco ]
                | "para" "(" [ decl_var | expressao ] ";" [ expressao ] ";" [ expressao ] ")" bloco ;
escolha         = "escolha" expressao "{" { "caso" padrao { "," padrao } [ "se" expressao ] ":" corpo_caso }
                  [ "padrão" ":" corpo_caso ] "}" ;
tente           = "tente" bloco { "pegue" [ "(" IDENT [ ":" tipo { "|" tipo } ] ")" ] [ "quando" expressao ] bloco }
                  [ "senão" bloco ] [ "finalmente" bloco ] ;
tendo           = "tendo" [ IDENT "=" ] expressao "como" IDENT bloco ;
rotulado        = IDENT ":" ( enquanto | para | repita | fazer ) ;
bloco           = "{" { declaracao } "}" ;

padrao          = "_" | literal | IDENT | tipo [ IDENT ] | nome_pontuado "(" [ campo_padrao { "," campo_padrao } ] ")"
                | "(" padrao { "," padrao } ")" | "[" [ item_vetor { "," item_vetor } ] "]"
                | expressao ( ".." | "..=" ) expressao | padrao "|" padrao ;
campo_padrao    = [ IDENT ":" ] padrao ;
item_vetor      = padrao | "..." ( IDENT | "_" ) ;      (* no máximo um "..." por vetor *)

tipo            = tipo_base { "[]" } [ "?" ] | "(" tipo { "," tipo } ")" | "função" "(" [ tipo { "," tipo } ] ")" ":" tipo ;
tipo_base       = nome_pontuado [ "<" tipo { "," tipo } ">" ] ;

expressao       = atribuicao ;
(* precedência conforme a tabela da seção 2.5; cada nível é uma regra
   nivel_n = nivel_n+1 { OP_n nivel_n+1 } com a associatividade indicada *)
primario        = literal | IDENT | "isto" | "super" | "(" expressao ")" | tupla | vetor | dicionario
                | conjunto | compreensao | lambda | "novo" tipo "(" [ args ] ")" | "tipo" "de" unario
                | se_expr | "leia" [ "(" [ args ] ")" ] ;
fim             = ";" ;   (* obrigatório, como em C# e Java; sem ele, E1011 *)
```

A gramática completa (173 regras, com todos os níveis de expressão, padrões, classes, módulos, exceções, geradores e as diretivas) mora no repositório como `gramatica/gandr.ebnf`. Ela é gerada da gramática tree-sitter do editor por `node editores/gerar-ebnf.js`, e o CI confere que está em dia; a gramática tree-sitter e o parser são testados contra o mesmo corpus de programas em `conformidade/`, e um teste confere que toda palavra reservada aparece na gramática.

Estado da implementação (fase 3): por baixo da AST há uma árvore sintática concreta sem perdas (módulo `cst` de `gandr_sintaxe`, no estilo do rowan), com nós tipados para declarações, classes, membros, funções, parâmetros, tipos, blocos, comandos e expressões, e com toda a trivia (espaços, quebras de linha e comentários). O texto da árvore é sempre igual à fonte, mesmo com erros de sintaxe; os testes conferem a ida e volta em todos os programas de `conformidade/` e `exemplos/`. O formatador lê dela os comentários, o servidor de linguagem as dobras e a seleção por intervalo, e `gandr cst programa.gandr` mostra a árvore.

Estado da implementação (editores): fora do compilador, a gramática tree-sitter em `editores/tree-sitter-gandr` acompanha esta seção e a sintaxe das fases 1 a 5 (blocos `externo`, genéricos, decoradores, casamento de padrões com construtores, tipos, intervalos, alternativas e guardas, desestruturação com `...resto`, regex literal, interpolação, compreensões, fatias, laço como valor, `#nivel`, `#dicas` e `#formas`, módulos, apelidos de tipo e `substituir`); `node editores/tree-sitter-gandr/test/conformidade.js` analisa todos os programas de `conformidade/` e `exemplos/` e só aceita erro de sintaxe nos programas que o compilador também rejeita (os programas dos dialetos, que não são `.gandr`, ficam de fora, como na extensão). A gramática, com as consultas de realce, escopos, recuo, dobras, injeções, objetos de texto e etiquetas, serve aos pacotes do Neovim, Helix, Zed e Emacs; a gramática TextMate da extensão do VS Code serve também ao plugin das IDEs da JetBrains e ao Sublime Text. Todos ligam o editor a `gandr lsp` e, onde há cliente de DAP, a `gandr dap` (`editores/LEIA-ME.md`). Nenhum pacote foi publicado; os comandos de publicação estão documentados, e `docs/linguist.md` reúne o que seria enviado ao GitHub Linguist.

## 16. Exemplos completos

### 16.1 Algoritmos 1
```gandr
#nivel algoritmos1

var n = leia.inteiro("Quantos números? ");
var soma = 0;
para i de 1 ate n {
    var x = leia.inteiro("Número ${i}: ");
    soma += x;
}
escreva("Média: ${formatar(real(soma) / n, casas: 2)}");
```

### 16.2 POO
```gandr
#nivel poo

interface Animal {
    nome(): texto;
    som(): texto;
}

classe abstrata AnimalBase implementa Animal {
    protegido apelido: texto;
    construtor(apelido: texto) { isto.apelido = apelido; }
    nome(): texto { retorna isto.apelido; }
    abstrato som(): texto;
}

classe Cachorro herda AnimalBase {
    @sobrescreve som(): texto { retorna "au au"; }
}

classe Gato herda AnimalBase {
    @sobrescreve som(): texto { retorna "miau"; }
}

var bichos: Animal[] = [novo Cachorro("Rex"), novo Gato("Mimi")];
para cada b em bichos {
    escreva("${b.nome()} faz ${b.som()}");
}
```

### 16.3 Estruturas de Dados
```gandr
#nivel estruturas

classe No<T> {
    valor: T;
    proximo: No<T>? = nulo;
    construtor(valor: T) { isto.valor = valor; }
}

@visualizar(como: "lista", inicio: "início")
classe ListaLigada<T> {
    privado inicio: No<T>? = nulo;
    privado qtd: inteiro = 0;

    inserirNoInicio(v: T) {
        var novoNo = novo No(v);
        novoNo.proximo = isto.inicio;
        isto.inicio = novoNo;
        isto.qtd += 1;
    }

    @complexidade("O(n)")
    contem(v: T): logico {
        var atual = isto.inicio;
        enquanto var no = atual {
            se no.valor == v { retorna verdadeiro; }
            atual = no.proximo;
        }
        retorna falso;
    }

    tamanho(): inteiro { retorna isto.qtd; }
}

var l = novo ListaLigada<inteiro>();
para i de 1 ate 5 { l.inserirNoInicio(i); }
pausar();            // abre o painel de memória e mostra as caixas e setas da lista
escreva(l.contem(3));
```

### 16.4 Teste usado pelo corretor
```gandr
// testes/media.teste.gandr
importar { teste, afirmar } de testes;
importar { media } de "../resposta.gandr";

teste("média de três notas", funcao() {
    afirmar.aproximado(media([7.0, 8.0, 9.0]), 8.0);
});

teste("vetor vazio falha com ErroDeValor", funcao() {
    afirmar.lanca(ErroDeValor, funcao() { media([]); });
});
```
