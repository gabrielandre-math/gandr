//! Catálogo de códigos de diagnóstico.
//!
//! Faixas: `E0xxx` léxicos, `E1xxx` sintáticos, `E2xxx` de nomes e tipos,
//! `E3xxx` de execução, `E4xxx` de tradução para outras linguagens, `W0xxx`
//! avisos e `D0xxx` dicas pedagógicas.
//! `gandr explicar CÓDIGO` mostra a explicação longa, com exemplo errado e
//! corrigido.

pub struct Entrada {
    pub codigo: &'static str,
    pub titulo: &'static str,
    pub explicacao: &'static str,
}

macro_rules! catalogo {
    ($( $codigo:literal, $titulo:literal, $explicacao:literal; )*) => {
        pub const CODIGOS: &[Entrada] = &[
            $( Entrada { codigo: $codigo, titulo: $titulo, explicacao: $explicacao }, )*
        ];
    };
}

catalogo! {
    "E0001", "caractere inesperado",
    "O lexador encontrou um caractere que não faz parte de nenhuma palavra, número ou operador do Gandr.\n\nErrado:\n    var preço = 10 $\n\nCerto:\n    var preço = 10\n\nSe você queria escrever um texto, coloque-o entre aspas.";

    "E0002", "texto não foi fechado",
    "Todo texto que abre aspas precisa fechar com as mesmas aspas na mesma linha. Para textos com várias linhas, use três aspas.\n\nErrado:\n    escreva(\"Olá)\n\nCerto:\n    escreva(\"Olá\")\n    var poema = \"\"\"\n        primeira linha\n        segunda linha\n    \"\"\"";

    "E0003", "número inválido",
    "O número está escrito de um jeito que o Gandr não reconhece, ou não cabe num `inteiro` de 64 bits (de -9223372036854775808 até 9223372036854775807).\n\nExemplos válidos: 42, 1_000_000, 0xFF, 0b1010, 0o17, 3.14, 2.5e-3.";

    "E0004", "comentário de bloco não foi fechado",
    "Um comentário que começa com /* precisa terminar com */. Comentários de bloco podem ser aninhados, então cada /* precisa do seu */.";

    "E0005", "caractere mal escrito",
    "Um caractere é escrito entre crases e contém exatamente um símbolo: `a`, `7`, `\\n`. Para textos use aspas.\n\nErrado:\n    var letra = `ab`\n\nCerto:\n    var letra = `a`\n    var palavra = \"ab\"";

    "E0006", "sequência de escape desconhecida",
    "Dentro de textos, a barra invertida começa uma sequência especial. As válidas são: \\n (nova linha), \\t (tabulação), \\\\ (barra), \\\" e \\' (aspas), \\` (crase), \\$ (cifrão), \\0, \\e (o caractere de escape, usado em cores do terminal), \\xNN (código com dois dígitos hexadecimais, de 00 a FF) e \\u{código}.\n\nPara escrever caminhos do Windows sem escapes, use texto cru: c\"C:\\pasta\\arquivo\".";

    "E0007", "interpolação mal formada",
    "Dentro de um texto, ${expressão} insere o valor da expressão. A interpolação precisa fechar com } e não pode ser vazia.\n\nErrado:\n    escreva(\"Olá, ${nome\")\n\nCerto:\n    escreva(\"Olá, ${nome}\")";

    "E0008", "regex mal escrito",
    "O literal `r/padrao/opcoes` cria um regex, um padrão para buscar em textos. O padrão é conferido ao ler o programa: cada `(` precisa de `)`, cada `[` precisa de `]`, `*`, `+` e `?` precisam de algo antes para repetir e a `\\` não pode ficar sozinha no fim. Para usar um desses símbolos como caractere comum, ponha `\\` antes; a `/` dentro do padrão é escrita `\\/`. As opções, logo depois da `/` final, são i (ignora maiúsculas e minúsculas), m (`^` e `$` em cada linha) e s (o ponto pega a quebra de linha).\n\nErrado:\n    var preço = r/R$ (\\d+/\n\nCerto:\n    var preço = r/R\\$ (\\d+)/\n    var data = r/\\d{2}\\/\\d{2}\\/\\d{4}/";

    "E1000", "o arquivo não pôde ser analisado",
    "O editor (pelo servidor de linguagem) não conseguiu terminar a análise do arquivo, então não há como apontar erros, completar nomes ou rodar o programa por ele. Quase sempre este aviso aparece junto com outro erro, que é o que precisa ser corrigido. Se ele aparecer sozinho, é um defeito do Gandr: rode `gandr verificar arquivo.gandr` no terminal para ver a mensagem completa e, se puder, avise quem cuida do Gandr.";

    "E1001", "símbolo inesperado",
    "O parser esperava outra coisa neste ponto. A mensagem diz o que era esperado. Muitas vezes o problema está um pouco antes: um parêntese que não fechou, uma vírgula a mais, uma palavra digitada errado.";

    "E1002", "bloco ou parêntese não foi fechado",
    "Cada (, [ e { precisa do seu par ), ] e }. O Gandr mostra onde o símbolo foi aberto. Indentar o código ajuda a enxergar qual bloco ficou aberto.";

    "E1003", "faltou uma expressão",
    "Neste ponto o Gandr esperava um valor: um número, um texto, um nome de variável, uma chamada de função, uma conta.\n\nErrado:\n    var x =\n\nCerto:\n    var x = 10";

    "E1004", "não dá para atribuir a isto",
    "Do lado esquerdo do = só podem ficar coisas que guardam valor: uma variável (x), uma posição de vetor (v[i]) ou de dicionário (d[\"chave\"]).\n\nErrado:\n    3 = x\n    soma(a, b) = 10\n\nCerto:\n    x = 3";

    "E1005", "atribuição não é expressão",
    "No Gandr, atribuir (=) é uma instrução, não um valor. Isso evita o erro clássico de escrever = no lugar de == dentro de uma condição.\n\nErrado:\n    se x = 3 { ... }\n\nCerto:\n    se x == 3 { ... }";

    "E1006", "instrução fora do lugar",
    "`sustar` e `continua` só existem dentro de um laço, e `retorna` e `produzir` só existem dentro de uma função. Fora deles não há para onde sair.";

    "E1007", "diretiva desconhecida",
    "Diretivas começam com # no topo do arquivo. Há três: #nível, com os níveis algoritmos1, algoritmos2, poo, estruturas e completo; #dicas, que liga ou desliga avisos e dicas pelo código (sem códigos, vale para todas as dicas D) ou muda a gravidade deles (`#dicas erro D0003`, `#dicas aviso D0005`); e #formas, que aceita só as palavras no imperativo (imperativa), só no infinitivo (infinitiva) ou as duas (ambas).\n\nExemplo:\n    #nível algoritmos1\n    #dicas desligar D0003, D0010\n    #dicas ligar D0009\n    #dicas erro W0101\n    #formas imperativa";

    "E1008", "recurso ainda não implementado",
    "Este recurso faz parte da especificação do Gandr, mas ainda não chegou nesta versão. A mensagem diz o que fazer enquanto isso, quando há uma alternativa.";

    "E1009", "parâmetros mal declarados",
    "Os parâmetros de uma função precisam ter nomes diferentes, e os que têm valor padrão vêm depois dos que não têm.\n\nErrado:\n    função f(a = 1, b) { }\n\nCerto:\n    função f(b, a = 1) { }";

    "E1010", "declaração de classe mal formada",
    "A declaração de classe tem uma combinação que o Gandr não aceita: herdar de duas classes, marcar como abstrata algo que não é classe, ou repetir um modificador.\n\nO Gandr tem herança simples: uma classe herda de uma só classe mãe. Para reunir comportamentos de várias fontes, use interfaces.\n\nErrado:\n    classe Pato herda Ave herda Nadador { }\n\nCerto:\n    interface Nadador { nadar() }\n    classe Pato herda Ave implementa Nadador { nadar() { escreva(\"nadando\") } }\n\nTambém caem aqui: `estatico` antes de `interface`, `registro` ou `enumeracao`; classe estática marcada como `abstrato` ou `final`; e um bloco de acessores mal escrito. Uma propriedade automática tem `obter` uma vez, primeiro, e no máximo um `definir`, que pode ser `privado` ou `protegido`.\n\nErrado:\n    saldo: real { definir; obter; }\n\nCerto:\n    saldo: real { obter; privado definir; } = 0.0;";

    "E1011", "falta `;` no fim da instrução",
    "Como em C# e Java, toda instrução simples termina em `;`: declarações (`var`, `const`), atribuições, chamadas, `retorna`, `pare`, `continua`, `importar` e `exportar`. Instruções que terminam num bloco, como `se`, `enquanto`, `para`, `funcao` e `classe`, não levam `;` depois da `}`.\n\nO editor oferece a correção na lâmpada (Alt+Enter). Para um projeto escrito antes desta regra, `gandr migrar` põe o `;` em todos os arquivos de uma vez.\n\nErrado:\n    var total = 0\n    escreva(total)\n\nCerto:\n    var total = 0;\n    escreva(total);";

    "E1020", "programa aninhado demais",
    "A árvore do programa pode ter até 256 níveis. Cada parêntese, bloco, tipo dentro de tipo, operador unário e cada operador de uma cadeia (`a + b + c + ...`) conta um nível dentro do anterior. O limite existe para que um programa fundo demais dê este erro, em vez de fazer o Gandr parar sem explicação. Programas escritos à mão quase nunca chegam perto; quando chegam, normalmente é uma expressão gigante ou código gerado.\n\nErrado:\n    var total = v[0] + v[1] + v[2] + ... + v[299]\n\nCerto:\n    var total = 0\n    para cada x em v { total += x }";

    "E1021", "parâmetro variádico mal declarado",
    "Um parâmetro variádico (`...nome`) recebe num vetor todos os argumentos que sobram depois dos outros parâmetros. Por isso ele fica sempre por último e não tem valor padrão: sem argumentos a mais, ele já recebe um vetor vazio.\n\nErrado:\n    função juntar(...partes: texto[], separador: texto) { }\n    função somar(...ns: inteiro[] = []) { }\n\nCerto:\n    função juntar(separador: texto, ...partes: texto[]) { }\n    função somar(...ns: inteiro[]) { }";

    "E1022", "desestruturação mal escrita",
    "`var [a, b, ...resto] = v` separa um vetor e `var {nome, idade} = r` separa campos. O resto (`...nome`) só existe na forma com colchetes e fica por último, porque recebe todos os elementos que sobram. Como os nomes recebem partes de um valor, a desestruturação sempre precisa de `=` e do valor.\n\nErrado:\n    var [primeiro, ...meio, último] = v\n    var {nome, ...outros} = pessoa\n    var [a, b]: inteiro[]\n\nCerto:\n    var [primeiro, ...resto] = v\n    var {nome, idade} = pessoa\n    var [a, b] = [1, 2]";

    "E1023", "forma da palavra fora da escolhida em #formas",
    "Várias palavras reservadas têm duas formas, imperativa e infinitiva: retorna/retornar, escolha/escolher, repita/repetir, continua/continuar, tente/tentar, pegue/pegar e faça/fazer. Sem diretiva, as duas valem. Com `#formas imperativa` no topo do arquivo, só a imperativa vale; com `#formas infinitiva`, só a infinitiva. Isso ajuda a turma a escrever do mesmo jeito.\n\nErrado:\n    #formas imperativa\n    função dobro(x: inteiro): inteiro { retornar x * 2 }\n\nCerto:\n    #formas imperativa\n    função dobro(x: inteiro): inteiro { retorna x * 2 }";

    "E1024", "palavra de outra linguagem",
    "A instrução começa com uma palavra de outra linguagem de programação (`while`, `for`, `if`, `return`, `break`, `function`...) ou com uma forma em português que o Gandr não usa (`quebrar`, `parar`). O Gandr tem palavras próprias para cada uma delas, e a mensagem diz qual usar.\n\nErrado:\n    while x < 10 {\n        x += 1\n    }\n\nCerto:\n    enquanto x < 10 {\n        x += 1\n    }\n\nAlgumas trocas: while -> enquanto, for -> para, if -> se, else -> senão, return -> retorna, break e quebrar -> sustar, continue -> continua, function e def -> função, switch -> escolha, try -> tente, catch -> pegue, throw -> falhar, new -> novo, && -> e, || -> ou.\n\nO mesmo código aparece para uma palavra do Gandr escrita com maiúscula (`Var`, `Se`): a linguagem diferencia maiúsculas de minúsculas, e as palavras dela são em minúsculas. Dentro de uma classe, o método começa direto pelo nome, sem `funcao`.";

    "E1025", "tipo na frente do nome",
    "Em C, C# e Java o tipo vem antes do nome (`int x = 5;`). Em Gandr a variável começa com `var`, e o tipo vem depois do nome e de `:`. O tipo pode até ficar de fora quando há um valor. A mesma ordem vale para parâmetros, campos e o retorno das funções.\n\nErrado:\n    inteiro x = 5;\n    inteiro dobro(inteiro n) { retorna n * 2; }\n\nCerto:\n    var x: inteiro = 5;\n    funcao dobro(n: inteiro): inteiro { retorna n * 2; }";

    "E1026", "número com vírgula",
    "No código, as casas decimais são separadas por ponto, como em quase toda linguagem. A vírgula separa valores, então `1,75` são dois números: 1 e 75. Na leitura do teclado, `leia.real()` aceita os dois jeitos.\n\nErrado:\n    var altura = 1,75;\n\nCerto:\n    var altura = 1.75;";

    "E1027", "vetor com tamanho no tipo",
    "Em C e no VisuAlg o tamanho do vetor faz parte da declaração (`float notas[5]`). Em Gandr o tipo é só `real[]`, e o vetor é criado já com os elementos: com `vetor(tamanho, valor)` ou com a lista deles. O vetor também pode crescer com `adicionar`.\n\nErrado:\n    var notas: real[5];\n\nCerto:\n    var notas = vetor(5, 0.0);\n    var dias = [\"seg\", \"ter\", \"qua\"];\n    var nomes: texto[] = [];";

    "E1501", "caractere inesperado no dialeto",
    "O tradutor de dialetos (VisuAlg, Portugol Studio ou outra linguagem) encontrou um caractere que não faz parte da linguagem do arquivo. A posição indicada é a do arquivo original.\n\nErrado (VisuAlg):\n    x <- 10 $\n\nCerto:\n    x <- 10";

    "E1502", "texto não fechado no dialeto",
    "Um texto do programa original abre aspas e não fecha na mesma linha.\n\nErrado (Portugol Studio):\n    escreva(\"Olá)\n\nCerto:\n    escreva(\"Olá\")";

    "E1503", "comentário não fechado no dialeto",
    "Um comentário de várias linhas do programa original não foi fechado: `{` sem `}` no VisuAlg, ou `/*` sem `*/` no Portugol Studio e na outra linguagem.";

    "E1504", "sintaxe inválida no dialeto",
    "O programa original tem uma construção que a linguagem do dialeto não aceita naquele ponto. A mensagem diz o que era esperado e o que foi encontrado.\n\nErrado (VisuAlg):\n    se x > 10\n        escreval(\"grande\")\n    fimse\n\nCerto:\n    se x > 10 entao\n        escreval(\"grande\")\n    fimse";

    "E1505", "bloco não fechado no dialeto",
    "Um bloco do programa original foi aberto e não foi fechado, ou falta uma parte obrigatória (como o `inicio` de um algoritmo do VisuAlg ou a `funcao inicio()` do Portugol Studio).\n\nErrado (VisuAlg):\n    enquanto i < 10 faca\n        i <- i + 1\n    fimalgoritmo\n\nCerto:\n    enquanto i < 10 faca\n        i <- i + 1\n    fimenquanto\n    fimalgoritmo";

    "E1506", "recurso do dialeto não suportado",
    "O programa usa um recurso do dialeto que o tradutor ainda não converte para Gandr, como interfaces e classes abstratas da outra linguagem, herança de várias classes ou um `pare` no meio de um `caso` do Portugol Studio. Reescreva esse trecho de outro jeito ou escreva o programa direto em Gandr.";

    "E1507", "nome não declarado no dialeto",
    "O programa usa uma variável ou função que não foi declarada. No VisuAlg as variáveis ficam na seção `var`; no Portugol Studio, cada variável é declarada com seu tipo antes de ser usada.\n\nErrado (VisuAlg):\n    var\n        x: inteiro\n    inicio\n        y <- 2\n\nCerto:\n    var\n        x, y: inteiro\n    inicio\n        y <- 2";

    "E1508", "biblioteca do dialeto não suportada",
    "O programa inclui uma biblioteca do Portugol Studio que não tem equivalente no Gandr, ou usa uma biblioteca que não foi incluída. As bibliotecas traduzidas são Matematica, Util, Texto, Tipos e Calendario.\n\nErrado:\n    inclua biblioteca Graficos --> g\n\nCerto:\n    inclua biblioteca Matematica --> mat";

    "E1509", "argumento inválido para leia",
    "O comando `leia` do programa original recebeu algo que não é uma variável, como um número ou uma conta. O `leia` só guarda o valor lido numa variável (ou posição de vetor).\n\nErrado:\n    leia(x + 1)\n\nCerto:\n    leia(x)";

    "E1510", "número inválido no dialeto",
    "Um número do programa original está escrito de um jeito que o dialeto não aceita ou não cabe num inteiro de 64 bits.";

    "E1511", "indentação inconsistente no dialeto",
    "No Pituguês, como no Python, a indentação marca onde cada bloco começa e termina. Uma linha recuada sem que a anterior abra um bloco (com `:` no fim), ou que volta para um recuo que nenhum bloco anterior usou, deixa o programa ambíguo.\n\nErrado (Pituguês):\n    se x > 0:\n        escreva(\"positivo\")\n      escreva(\"fim\")\n\nCerto:\n    se x > 0:\n        escreva(\"positivo\")\n    escreva(\"fim\")\n\nUse sempre o mesmo número de espaços para cada nível (quatro é o costume) e não misture tabulações com espaços.";

    "E1512", "dialeto desconhecido na diretiva",
    "A diretiva `#dialeto` no topo do arquivo diz em que dialeto o programa está escrito, e o nome dado não é de nenhum dialeto que o Gandr conhece. Os nomes aceitos são visualg, portugol, compat, pitugues, potigol, mapler, calango, ipt, birl, prisma, tenda e guarani (sem diferença de maiúsculas e acentos). O mesmo nome serve para `gandr traduzir arquivo --de nome`.\n\nErrado:\n    #dialeto potigó\n\nCerto:\n    #dialeto potigol";

    "E2001", "operação com tipos que não combinam",
    "Cada operador aceita certos tipos. `+` soma números, junta textos e junta vetores, mas não mistura texto com número. O Gandr não converte valores escondido; a conversão é sempre explícita. A única exceção é inteiro com real, em que o inteiro vira real (1 + 2.5 dá 3.5).\n\nErrado:\n    escreva(\"Total: \" + total)\n\nCerto:\n    escreva(\"Total: ${total}\")\n    escreva(\"Total: \" + texto(total))";

    "E2002", "argumento de tipo incompatível",
    "O valor passado para a função não é do tipo que o parâmetro espera.\n\nErrado:\n    função dobro(x: inteiro): inteiro { retorna x * 2 }\n    escreva(dobro(\"3\"))\n\nCerto:\n    escreva(dobro(3))\n    escreva(dobro(inteiro(\"3\")))";

    "E2003", "tipo incompatível na atribuição",
    "A variável foi declarada com um tipo e recebeu um valor de outro tipo. Um `real` pode ter parte fracionária, e guardá-lo num `inteiro` perderia essa parte, por isso o Gandr não deixa (na outra linguagem isso passa em silêncio).\n\nErrado:\n    var total: inteiro = 7.5\n\nCerto:\n    var total: inteiro = truncar(7.5)\n    var total: real = 7.5";

    "E2004", "retorno de tipo incompatível",
    "A função declara que devolve um tipo, mas o `retorna` entrega outro.\n\nErrado:\n    função média(a: inteiro, b: inteiro): inteiro { retorna (a + b) / 2.0 }   // com 2.0 a conta dá real\n\nCerto:\n    função média(a: inteiro, b: inteiro): inteiro { retorna (a + b) / 2 }     // divisão inteira\n    função média(a: inteiro, b: inteiro): real { retorna (a + b) / 2.0 }";

    "E2005", "comparação entre tipos diferentes",
    "Comparar valores de tipos que nunca são iguais (como texto e inteiro) sempre dá falso, e quase sempre é engano. Converta um dos lados antes.\n\nErrado:\n    se leia() == 5 { ... }\n\nCerto:\n    se leia.inteiro() == 5 { ... }";

    "E2006", "número de argumentos errado",
    "A chamada passa mais ou menos argumentos do que a função recebe. A mensagem mostra a assinatura da função.";

    "E2007", "argumento nomeado inválido",
    "O nome usado no argumento não é um parâmetro da função, ou o mesmo parâmetro foi passado duas vezes.\n\nExemplo válido:\n    função somar(a: inteiro, b: inteiro = 0): inteiro { retorna a + b }\n    escreva(somar(b: 3, a: 2))";

    "E2008", "isto não é uma função",
    "Só dá para chamar com parênteses o que é função. Verifique se o nome não foi reaproveitado para uma variável.\n\nO mesmo código aparece ao mudar o que não muda: um campo `constante`, um campo de registro ou uma propriedade só com `obter`, fora do construtor.\n\nErrado:\n    classe Conta { titular: texto { obter; } }\n    c.titular = \"Bia\";\n\nCerto:\n    classe Conta { titular: texto { obter; privado definir; } }   // muda só dentro da classe";

    "E2009", "o tipo não tem este método",
    "O método chamado não existe para este tipo de valor. A mensagem sugere o nome mais parecido. Use ajuda no REPL (:métodos texto) para ver a lista completa.";

    "E2010", "condição precisa ser lógica",
    "Condições de `se`, `enquanto`, `fazer`, `repita` e do operador ? : precisam ser `logico` (verdadeiro ou falso). O Gandr não trata número, texto ou vetor como verdadeiro ou falso, porque cada linguagem faz isso de um jeito e confunde.\n\nErrado:\n    se lista { ... }\n    enquanto n { ... }\n\nCerto:\n    se não lista.vazio() { ... }\n    enquanto n != 0 { ... }";

    "E2011", "e, ou e não exigem valores lógicos",
    "`e`, `ou` e `nao` são sempre operadores lógicos. Para operar bits de inteiros use &, |, ^, ~, << e >>.\n\nErrado:\n    var x = 6 e 3\n\nCerto:\n    var x = 6 & 3        // bits: 2\n    var ok = a > 0 e b > 0";

    "E2012", "índice inválido",
    "Vetores e textos são indexados por inteiro, começando em 0. Dicionários são indexados pelo tipo da chave.\n\nErrado:\n    v[1.5]\n    v[\"0\"]\n\nCerto:\n    v[1]";

    "E2013", "tipo desconhecido",
    "O nome usado como tipo não existe. Tipos disponíveis: inteiro, real, lógico, texto, caractere, qualquer, vazio, T[] (vetor), dicionário<K, V>, (A, B) (tupla), T? (opcional) e funcao(A): R. O mesmo código aparece quando falta o tipo onde ele é obrigatório: parâmetros e propriedades de classe a partir do nível poo, e campos iniciados só com `nulo`.";

    "E2014", "valor não pode ser percorrido",
    "`para cada` percorre vetores, textos (caractere por caractere), dicionários (pares chave e valor) e intervalos (1..10). Números não podem ser percorridos; use um intervalo.\n\nErrado:\n    para cada i em 10 { ... }\n\nCerto:\n    para cada i em 0..10 { ... }\n    para i de 0 até 9 { ... }";

    "E2015", "vetor com tipos misturados",
    "Os elementos de um vetor têm todos o mesmo tipo. Inteiros e reais juntos viram vetor de real. Para guardar valores de tipos diferentes, use uma tupla (1, \"a\") ou, se precisar mesmo, qualquer[].";

    "E2016", "nulo onde não cabe",
    "`nulo` só cabe em tipos opcionais, escritos com ? no fim (inteiro?). Assim o verificador garante que você tratou o caso vazio antes de usar o valor.\n\nErrado:\n    var x: inteiro = nulo\n\nCerto:\n    var x: inteiro? = nulo\n    escreva(x ?? 0)";

    "E2017", "falta retornar valor",
    "A função declara um tipo de retorno, mas algum caminho chega ao fim sem `retorna`.\n\nErrado:\n    função sinal(x: inteiro): inteiro {\n        se x > 0 { retorna 1 }\n        senão se x < 0 { retorna -1 }\n    }\n\nCerto: acrescente um `retorna 0` no fim.";

    "E2018", "tipo não pode ser chave de dicionário",
    "Chaves de dicionário precisam ser comparáveis de forma exata: inteiro, texto, caractere, lógico ou tuplas desses tipos. Reais não servem (0.1 + 0.2 não é exatamente 0.3) e vetores mudam depois de inseridos.";

    "E2019", "valor padrão precisa ser constante",
    "O valor padrão de um parâmetro precisa ser um literal (número, texto, lógico, nulo) para que fique claro, olhando a assinatura, o que a função recebe.";

    "E2020", "não dá para alterar este nome",
    "Constantes (const, fixo) e a variável de controle de um `para` não podem receber outro valor. No `para`, quem muda a variável é o próprio laço.\n\nErrado:\n    para i de 1 até 10 { i = i + 1 }\n\nCerto: use `passo` para pular valores:\n    para i de 1 até 10 passo 2 { ... }";

    "E2021", "variável sem tipo nem valor",
    "Uma variável declarada sem valor inicial precisa dizer o tipo, para que o Gandr saiba o que ela guarda e com que valor começa (0, 0.0, \"\", falso, [] ou nulo).\n\nErrado:\n    var total\n\nCerto:\n    var total: inteiro\n    var total = 0";

    "E2023", "chamada recursiva sem tipo de retorno",
    "A função chama a si mesma, mas o Gandr ainda não sabe que tipo ela devolve. Escreva o tipo de retorno na declaração.\n\nCerto:\n    função fatorial(n: inteiro): inteiro {\n        se n <= 1 { retorna 1 }\n        retorna n * fatorial(n - 1)\n    }";

    "E2024", "valor de caso precisa ser constante",
    "Cada `caso` de um `escolha` compara com um valor fixo: um número, um texto, um caractere, um lógico ou um intervalo de números como 1..=5. Para condições mais gerais, use `se`/`senao se`.\n\nErrado:\n    escolha nota {\n        caso media: escreva(\"na média\")\n    }\n\nCerto:\n    se nota == media { escreva(\"na média\") }";

    "E2022", "função não devolve valor",
    "A função tem retorno `vazio`, então o resultado dela não pode ser usado como valor.\n\nErrado:\n    var x = escreva(\"oi\")";

    "E2031", "membro não visível aqui",
    "O membro foi declarado `privado` ou `protegido`. Um membro privado só pode ser usado dentro da própria classe; um protegido, dentro da classe e das subclasses.\n\nErrado:\n    classe Conta { privado saldo: real = 0 }\n    var c = novo Conta()\n    escreva(c.saldo)\n\nCerto:\n    classe Conta {\n        privado saldo: real = 0\n        obter saldoAtual: real { retorna isto.saldo }\n    }\n    escreva(c.saldoAtual)\n\nNuma propriedade com `privado definir;`, todos leem e só a classe altera; fora dela, mudar o valor dá este erro. Uma classe aninhada `privado` só pode ser usada dentro da classe de fora, e um método público não pode devolver nem receber um tipo aninhado privado.\n\nErrado:\n    classe Lista { privado classe No { } }\n    var n = novo Lista.No();\n\nCerto:\n    classe Lista { público classe No { } }\n    var n = novo Lista.No();";

    "E2032", "herança inválida",
    "Uma classe só pode herdar de outra classe (não de interface, registro ou enumeração), não pode herdar de uma classe `final` e não pode herdar de si mesma, direta ou indiretamente. `implementa` recebe apenas interfaces.\n\nErrado:\n    interface Voador { voar() }\n    classe Ave herda Voador { }\n\nCerto:\n    classe Ave implementa Voador { voar() { escreva(\"voando\") } }\n\nUma classe `estatico` não herda de outra nem implementa interfaces, e nenhuma classe herda dela: ela só agrupa membros estáticos, como `static class` do C#.";

    "E2033", "classe abstrata ou método sem implementação",
    "Uma classe abstrata ou interface não pode ser criada com `novo`; ela existe para ser herdada. E toda classe concreta precisa implementar os métodos abstratos herdados e os métodos das interfaces que declara.\n\nErrado:\n    classe abstrata Forma { abstrato área(): real }\n    classe Quadrado herda Forma { lado: real = 1 }\n\nCerto:\n    classe Quadrado herda Forma {\n        lado: real = 1\n        @sobrescreve\n        área(): real { retorna isto.lado * isto.lado }\n    }";

    "E2034", "sobrescrita inválida",
    "Ao redefinir um método herdado, marque-o com `@sobrescreve`, e mantenha os mesmos parâmetros e o mesmo tipo de retorno. Se `@sobrescreve` aparece num método que não existe na classe mãe, provavelmente o nome está errado. Métodos `final` não podem ser redefinidos. Um método com o mesmo nome e outros tipos de parâmetro, sem `@sobrescreve`, não redefine: é mais uma versão (sobrecarga).\n\nErrado:\n    classe Cachorro herda Animal {\n        @sobrescreve\n        falr(): texto { retorna \"au\" }\n    }\n\nCerto:\n    classe Cachorro herda Animal {\n        @sobrescreve\n        falar(): texto { retorna \"au\" }\n    }";

    "E2035", "criação de objeto inválida",
    "Objetos de classe são criados com `novo`. Registros e erros são criados chamando o nome direto: `Ponto(x: 1, y: 2)`, `ErroDeValor(\"mensagem\")`. Enumerações têm seus valores fixos: `Cor.Vermelho`.\n\nErrado:\n    var c = Conta(\"Ana\")\n\nCerto:\n    var c = novo Conta(\"Ana\")\n\nDe uma classe `estatico` não se cria objeto, e ela não tem construtor: use os membros pelo nome da classe, como `Matematica.dobro(2)`.";

    "E2036", "construtor ou super inválido",
    "`super` só existe dentro de métodos de uma classe que herda de outra. Se o construtor da classe mãe recebe argumentos, o construtor da filha precisa chamar `super.construtor(...)` com eles.\n\nErrado:\n    classe Aluno herda Pessoa {\n        construtor(nome: texto, curso: texto) { isto.curso = curso }\n    }\n\nCerto:\n    classe Aluno herda Pessoa {\n        construtor(nome: texto, curso: texto) {\n            super.construtor(nome)\n            isto.curso = curso\n        }\n    }";

    "E2037", "variante ou padrão inválido",
    "O padrão do `caso` (ou do `se var` e do `enquanto var`) não combina com o valor. Cada forma de padrão casa com um tipo de valor:\n\n    caso 1 | 2 | 3:            alternativas (sem dar nomes)\n    caso 4..=9:                intervalo\n    caso x se x < 0:           nome com guarda\n    caso _:                    qualquer valor\n    caso texto t:              tipo (t é o valor já como texto)\n    caso (0, y):               tupla com o mesmo número de elementos\n    caso [primeiro, ...resto]: vetor (um `...` no máximo)\n    caso Círculo(r):           variante, com um nome ou padrão por campo\n    caso Ponto(x: 0):          registro ou variante pelos nomes dos campos\n\nErrado:\n    enumeração Forma { Círculo(raio: real), Quadrado(lado: real) }\n    escolha f { caso Círculo(r, x): escreva(r) }\n\nCerto:\n    escolha f {\n        caso Círculo(r) se r > 10.0: escreva(\"grande\")\n        caso Círculo(r): escreva(r)\n        caso Quadrado(lado: l): escreva(l)\n    }\n\nNomes não podem aparecer em padrões alternativos (`caso 1 | x`), nem num caso com vários padrões separados por vírgula: quando outro padrão casa, o nome ficaria sem valor.";

    "E2038", "erro inválido em falhar ou pegue",
    "`falhar` recebe um objeto de erro (como `ErroDeValor(\"mensagem\")`) ou um texto. `pegue (e: Tipo)` só aceita classes que herdam de `Erro`.\n\nErrado:\n    falhar 42\n\nCerto:\n    falhar ErroDeValor(\"o valor precisa ser positivo\")";

    "E2039", "módulo ou importação inválida",
    "O módulo não foi encontrado, o nome importado não é exportado por ele, ou os módulos se importam em ciclo. Só o que está marcado com `exportar` pode ser importado.\n\nErrado:\n    importar { auxiliar } de geometria   // auxiliar não foi exportada\n\nCerto:\n    // em geometria.gandr\n    exportar função área(r: real): real { retorna 3.14 * r * r }\n    // no programa\n    importar { área } de geometria";

    "E2040", "decorador desconhecido ou mal usado",
    "Os decoradores do Gandr são `@sobrescreve` (em métodos que redefinem um herdado), `@obsoleto(\"mensagem\")` (em funções e métodos) e `@memorizar` (em funções, guarda os resultados já calculados).\n\nErrado:\n    @sobreescreve\n    falar(): texto { retorna \"au\" }\n\nCerto:\n    @sobrescreve\n    falar(): texto { retorna \"au\" }";

    "E2041", "isto fora de método",
    "`isto` é o objeto que recebeu a chamada do método. Ele só existe dentro de métodos (não estáticos) de uma classe.\n\nErrado:\n    função mostrar() { escreva(isto.nome) }\n\nCerto:\n    classe Pessoa {\n        nome: texto = \"\"\n        mostrar() { escreva(isto.nome) }\n    }";

    "E2043", "métodos padrão em conflito",
    "Quando uma classe implementa duas interfaces que trazem o mesmo método já pronto (com corpo), o Gandr não escolhe um deles por conta própria: a classe escreve a sua versão, que pode combinar as duas.\n\nErrado:\n    interface Saudação { saudar(): texto { retorna \"olá\" } }\n    interface Cumprimento { saudar(): texto { retorna \"bom dia\" } }\n    classe Pessoa implementa Saudação, Cumprimento { }\n\nCerto:\n    classe Pessoa implementa Saudação, Cumprimento {\n        saudar(): texto { retorna \"olá, bom dia\" }\n    }";

    "E2050", "recurso acima do nível da disciplina",
    "O arquivo declara um nível (#nível) e usa um recurso que só é visto numa disciplina mais adiante. O recurso existe no Gandr; ele só está travado neste nível para que a turma siga a ordem do curso.\n\nNíveis: algoritmos1 (variáveis, se, laços, vetores, funções simples), algoritmos2 (matrizes, dicionários, tuplas, recursão, funções como valores), poo, estruturas e completo.";

    "E2060", "valor que não pode ser fatiado",
    "A fatia `v[i:j:k]` pega um pedaço de um vetor, de um texto ou de uma tupla: começa na posição `i`, para antes da posição `j` e anda de `k` em `k`. Qualquer um dos três pode ficar de fora (`v[:j]`, `v[i:]`, `v[::-1]`), e posições negativas contam a partir do fim (`v[-2:]` são os dois últimos). Outros valores, como números e dicionários, não têm posições para fatiar.\n\nErrado:\n    var n = 12345\n    escreva(n[0:2])\n\nCerto:\n    var n = 12345\n    escreva(texto(n)[0:2])   // \"12\"";

    "E2061", "laço usado como valor com `sustar` errado",
    "Um laço pode ser usado como valor: `sustar valor` sai do laço e dá esse valor a ele; se o laço termina sem `sustar`, o valor é o do bloco `senao` (ou nulo, sem `senao`). O `sustar` com valor só tem sentido num laço usado assim, e todos os `sustar valor` e o `senao` precisam dar valores do mesmo tipo. Um `sustar` sem valor dentro desse laço dá nulo, e o tipo do laço vira opcional.\n\nErrado:\n    para cada x em v {\n        se x > 10 { sustar x }\n    }\n    var r = para cada x em v { se x > 10 { sustar x } } senão { \"nenhum\" }\n\nCerto:\n    var r = para cada x em v { se x > 10 { sustar x } } senão { -1 }\n    escreva(r)   // o primeiro valor acima de 10, ou -1";

    "E2062", "valor que não pode ser desestruturado assim",
    "Cada forma de desestruturação separa um tipo de valor: colchetes separam vetores (`var [a, b, ...resto] = v`), chaves separam campos de registros e objetos (`var {nome, idade} = pessoa`) e parênteses separam tuplas (`var (q, r) = divmod(17, 5)`). Cada nome recebe o tipo da parte que separa: num vetor de inteiros, `a` e `b` são inteiros e `resto` é um inteiro[]. Para pegar um campo com outro nome, escreva `{nome: n}`.\n\nErrado:\n    var [a, b] = (1, 2)\n    var {x} = [1, 2]\n\nCerto:\n    var (a, b) = (1, 2)\n    var [x, y] = [1, 2]";

    "E2063", "apelido de tipo inválido",
    "`tipo Nome = ...` dá outro nome a um tipo: `tipo Matriz = real[][]` faz `Matriz` valer o mesmo que `real[][]` em anotações, parâmetros, retornos e campos. O apelido é declarado no topo do arquivo e vale para o arquivo inteiro; um apelido pode usar os anteriores e as classes do arquivo. O nome não pode ser de um tipo que já existe (como `inteiro` ou uma classe) nem repetir outro apelido.\n\nErrado:\n    tipo texto = inteiro[]\n    função f() {\n        tipo Local = inteiro\n    }\n\nCerto:\n    tipo Matriz = real[][]\n    tipo Nomes = texto[]\n    função traço(m: Matriz): real { ... }";

    "E2064", "`nunca` usado do jeito errado",
    "`nunca` é o tipo de retorno de uma função que não volta para quem a chamou: ela sempre falha ou fica num laço sem fim. Por isso o corpo não pode chegar ao fim nem ter `retorna`, e nenhuma variável ou parâmetro tem esse tipo. Em troca, depois de chamar uma função `nunca` o verificador sabe que o resto do bloco não roda, e uma função que precisa devolver valor pode terminar com essa chamada.\n\nErrado:\n    função erro(msg: texto): nunca {\n        escreva(msg)\n    }\n\nCerto:\n    função erro(msg: texto): nunca {\n        falhar Erro(msg)\n    }\n    função sinal(n: inteiro): texto {\n        se n > 0 { retorna \"positivo\" }\n        se n < 0 { retorna \"negativo\" }\n        erro(\"zero não tem sinal\")\n    }";

    "E2065", "efeito numa função @pura",
    "A função (ou método) está marcada com `@pura`, que promete calcular o resultado só a partir dos parâmetros. Dentro dela não vale mudar uma variável de fora, alterar o conteúdo de um vetor, dicionário ou objeto recebido (`v[0] = 1`, `v.adicionar(x)`, `isto.campo = x`), escrever, ler, mexer com arquivos nem depender do relógio ou de sorteio. Também não vale chamar outra função que faça uma dessas coisas. Variáveis criadas dentro da própria função podem mudar à vontade.\n\nErrado:\n    var total = 0\n    @pura\n    função somar(v: inteiro[]): inteiro {\n        para cada x em v { total += x }\n        retorna total\n    }\n\nCerto:\n    @pura\n    função somar(v: inteiro[]): inteiro {\n        var total = 0\n        para cada x em v { total += x }\n        retorna total\n    }";

    "E2066", "argumento inválido em decorador de ensino",
    "Os decoradores de ensino têm argumentos fixos. `@pura` não recebe nenhum. `@complexidade` recebe a notação O entre aspas, com os parênteses fechados: `@complexidade(\"O(n log n)\")` (valem também `Θ(...)` e `Ω(...)`); ela aparece na `ajuda` da função. `@limiteTempo` recebe um tempo positivo, como texto com a unidade (`\"2s\"`, `\"1,5s\"`, `\"500ms\"`) ou como número de segundos (`2`, `0.5`); no `gandr testar`, o teste que passar do limite falha.\n\nErrado:\n    @complexidade(n)\n    @limiteTempo(\"duas horas\")\n\nCerto:\n    @complexidade(\"O(n)\")\n    @limiteTempo(\"2s\")";

    "E2067", "parâmetro variádico que não é vetor",
    "Os argumentos que sobram chegam ao parâmetro variádico juntos num vetor, então o tipo dele é sempre um vetor: `...valores: real[]` recebe cada argumento como real e, dentro da função, `valores` é um real[]. Sem tipo, cada argumento pode ser de qualquer tipo.\n\nErrado:\n    função média(...valores: real): real { }\n\nCerto:\n    função média(...valores: real[]): real {\n        se valores.tamanho() == 0 { retorna 0.0 }\n        retorna valores.somar() / valores.tamanho()\n    }\n    escreva(média(7.5, 8.0, 9.5))";

    "E2068", "`??=` em valor que não é opcional",
    "`x ??= v` guarda `v` em `x` só quando `x` é nulo; é o mesmo que `se x == nulo { x = v }`. Por isso o lado esquerdo precisa ser opcional (`T?`): um valor que não é opcional nunca é nulo e a atribuição nunca aconteceria.\n\nErrado:\n    var total = 10\n    total ??= 5\n\nCerto:\n    var total: inteiro? = nulo\n    total ??= 5      // total agora é 5\n    total ??= 8      // continua 5";

    "E2069", "variável usada antes de receber valor",
    "A variável foi declarada sem valor e o seu tipo não tem valor padrão (objetos de classes, registros e enumerações, funções e conjuntos). Num dos caminhos até o uso ela ainda não recebeu nada, então valeria nulo e o programa pararia ali. A verificação segue os caminhos do programa: um `se` sem `senao`, um laço que pode não rodar e um `tente` que pode falhar antes da atribuição não contam como atribuição certa.\n\nErrado:\n    var p: Ponto\n    se lido { p = novo Ponto() }\n    escreva(p.x)\n\nCerto:\n    var p: Ponto\n    se lido { p = novo Ponto() } senão { p = novo Ponto(0, 0) }\n    escreva(p.x)\n\nTipos com valor padrão (inteiro, real, texto, lógico, caractere, vetores, dicionários) recebem só a dica D0002.";

    "E2070", "redefinição de função da biblioteca",
    "A declaração no topo do arquivo usa o nome de uma função global da biblioteca (`tamanho`, `somar`, `texto`, `raiz`...). Depois dela, o nome passaria a ser a sua variável ou função em todo o arquivo, e a da biblioteca sumiria sem aviso. Se a troca é de propósito, escreva `substituir` na frente da declaração.\n\nErrado:\n    var tamanho = 3\n    escreva(tamanho([1, 2]))   // tamanho já não é a função\n\nCerto:\n    var largura = 3\n\nOu, de propósito:\n    substituir função somar(n: inteiro): inteiro { ... }";

    "E2101", "nome não definido",
    "O nome não foi declarado antes de ser usado, ou foi declarado num bloco que já fechou. Confira a grafia: o Gandr diferencia `media` de `média` e sugere o nome mais parecido.";

    "E2102", "nome já declarado",
    "Já existe uma variável, constante ou função com este nome neste mesmo bloco. Escolha outro nome ou remova a declaração repetida (para mudar o valor, use só `nome = valor`, sem `var`).\n\nNuma classe, métodos e construtores podem ter várias versões com o mesmo nome (sobrecarga), como em C# e Java, desde que difiram na quantidade ou nos tipos dos parâmetros. Duas versões com os mesmos tipos de parâmetro são uma declaração repetida, mesmo que os nomes dos parâmetros ou o tipo de retorno mudem.\n\nErrado:\n    área(lado: real): real { retorna lado * lado; }\n    área(raio: real): real { retorna 3.14 * raio * raio; }\n\nCerto:\n    área(lado: real): real { retorna lado * lado; }\n    área(largura: real, altura: real): real { retorna largura * altura; }\n\nDentro de uma classe, um campo ou método não pode ter o nome de uma classe aninhada nela, porque `Mapa.Ponto` passaria a ter dois sentidos.";

    "E2103", "chamada ambígua",
    "O método (ou construtor) tem várias versões, e os argumentos servem igualmente bem a duas delas. O Gandr escolhe a versão como o C#: ganha a que casa com cada argumento pelo menos tão bem quanto as outras e melhor em algum; o tipo igual vence uma conversão (`inteiro` para `real`), e a classe mais próxima vence a mãe. Quando nenhuma ganha, a escolha fica com você: converta um argumento para o tipo da versão desejada.\n\nErrado:\n    classe Conta {\n        soma(a: inteiro, b: real): real { retorna a + b; }\n        soma(a: real, b: inteiro): real { retorna a + b; }\n    }\n    novo Conta().soma(1, 2);\n\nCerto:\n    novo Conta().soma(1, real(2));";

    "E2104", "nenhuma versão serve",
    "O método (ou construtor) tem várias versões, e nenhuma recebe esses argumentos: a quantidade ou algum tipo não bate. A mensagem lista as versões que existem.\n\nErrado:\n    classe Forma {\n        área(): real { retorna 0.0; }\n        área(escala: real): real { retorna escala; }\n    }\n    novo Forma().área(\"grande\");\n\nCerto:\n    novo Forma().área(2.0);";

    "E2105", "constante fora da faixa do tipo",
    "Os tipos com tamanho (`int`, `long`, `short`, `byte`, `sbyte`, `ushort`, `uint`, `float` e `double`) são apelidos de `inteiro` e `real` com a faixa do C#: `byte` vai de 0 a 255, `sbyte` de -128 a 127, `short` de -32768 a 32767, `ushort` de 0 a 65535, `int` de -2147483648 a 2147483647, `uint` de 0 a 4294967295 e `float` até cerca de 3.4e38. `long` e `double` têm a mesma faixa de `inteiro` e `real`.\n\nUma constante escrita no programa que não cabe no tipo do lugar onde é guardada (variável, parâmetro, campo, retorno ou elemento de vetor) é um erro antes de rodar, como o CS0031 do C#.\n\nErrado:\n    var nota: byte = 300;\n\nCerto:\n    var nota: short = 300;";

    "E2130", "função proibida no exercício",
    "O exercício pede que a solução seja escrita sem esta função (ou método), para treinar a lógica que ela esconde. O corretor procura chamadas e métodos com este nome na resposta. Sem desconto definido pelo professor, a nota é zero; com desconto (`desconto_funcao_proibida` no exercicio.toml), a nota perde esse valor.\n\nReescreva a parte que usa a função com laços, comparações e variáveis.";

    "E2131", "recurso recusado pelo corretor",
    "Na correção automática a resposta roda isolada: não pode importar outros arquivos, nem usar os módulos `arquivos`, `sistema` e `rede`, nem ler ou gravar o disco. A entrada vem de `leia()` (o corretor fornece a entrada de cada teste) e a resposta sai por `escreva()`.\n\nTire o `importar` e escreva tudo no próprio arquivo da resposta.";

    "E2132", "nível acima do exercício",
    "O professor fixou um nível (#nível) para o exercício, e a resposta declara um nível mais avançado. A resposta é recusada para que a turma use só o que já foi visto. Apague a linha `#nivel` da resposta (o corretor usa o nível do exercício) ou escreva o nível do exercício.";

    "E2133", "exercício mal escrito",
    "O arquivo exercicio.toml tem um erro: um campo obrigatório faltando (`titulo`, `enunciado` ou pelo menos um `[[teste]]`), um campo com o tipo errado, um campo desconhecido ou um TOML inválido. A mensagem diz a linha e o campo.\n\nRode `gandr exercicio novo pasta` para ver um exemplo completo.";

    "E2150", "recurso proibido pelo nível da turma",
    "O professor criou um nível próprio no pacote.toml da turma (seção `[niveis.nome]`) e proibiu esta função ou método nele, para que a turma escreva a lógica à mão. Por exemplo, numa lista de ordenação o nível pode proibir `ordenar`.\n\nErrado (no nível `sem-ordenar`):\n    v.ordenar()\n\nCerto:\n    para i de 0 até tamanho(v) - 2 {\n        para j de 0 até tamanho(v) - 2 - i {\n            se v[j] > v[j + 1] {\n                var aux = v[j]\n                v[j] = v[j + 1]\n                v[j + 1] = aux\n            }\n        }\n    }";

    "E2151", "pacote.toml inválido",
    "O pacote.toml mais próximo do programa (na pasta dele ou numa pasta acima) tem um erro: TOML inválido, um nível próprio sem `base` ou com uma base desconhecida, um nível com o nome de um nível da linguagem, `turma.nivel` que não existe, listas que não são de textos, ou uma dependência mal escrita em [dependencias] (nome fora do padrão, versão inválida, `caminho` junto com `git`). A mensagem diz o campo.\n\nExemplo de nível próprio:\n    [niveis.sem-ordenar]\n    base = \"algoritmos1\"\n    proibidos = [\"ordenar\"]\n    permitidos = [\"recursão\"]\n\nRode `gandr novo turma pasta` para ver um pacote.toml completo.";

    "E2170", "pacote não declarado",
    "Um arquivo importa um pacote que está instalado, mas que o pacote.toml de quem importa não declara. Isso acontece quando o pacote veio só como dependência de outro pacote: ele pode sumir numa atualização, então o Gandr pede que o projeto o declare.\n\nErrado (pacote.toml sem `texto-util`):\n    importar { maiúsculas } de \"texto-util\"\n\nCerto:\n    gandr pacote adicionar texto-util\n\nDepois disso o pacote.toml ganha a linha `texto-util = \"^1.0.0\"` na seção [dependencias] e o importar funciona.";

    "E2171", "pacote não instalado",
    "O pacote.toml declara o pacote, mas ele não está na pacote.trava ou os arquivos dele não estão no cache (`~/.gandr/pacotes`). Acontece depois de clonar um projeto, de editar o pacote.toml à mão ou de apagar o cache.\n\nRode na pasta do projeto:\n    gandr pacote instalar\n\nO comando escolhe as versões, baixa o que falta e grava a pacote.trava.";

    "E2172", "versão de pacote incompatível",
    "O pacote.toml pede uma versão (ou uma origem) do pacote que a versão gravada na pacote.trava não atende. Normalmente o pacote.toml foi editado depois da última instalação.\n\nPor exemplo, o pacote.toml pede `cores = \"^2.0\"` e a trava tem `cores` 1.4.0.\n\nRode `gandr pacote instalar` para escolher uma versão compatível, ou volte o pacote.toml para o requisito antigo.";

    "E2160", "forma de desenho inválida em @visualizar",
    "O decorador `@visualizar` diz como desenhar os objetos da classe no passo a passo, no `memoria()`, no painel Memória do editor e em `desenhar(valor)`. Ele precisa de uma forma conhecida (`como:`) e só aceita as opções daquela forma, sempre com textos.\n\nFormas: \"pilha\", \"fila\", \"deque\", \"lista\", \"lista_dupla\", \"árvore\", \"heap\", \"tabela_hash\", \"grafo\", \"união_busca\", \"matriz\" e \"nó\" (marca a classe do nó).\n\nErrado:\n    @visualizar(como: \"listinha\")\n    classe Lista { ... }\n\nCerto:\n    @visualizar(como: \"lista\")\n    classe Lista {\n        cabeça: Nó? = nulo\n    }\n\nAs opções trocam o nome de um campo: `@visualizar(como: \"lista\", inicio: \"primeiro\", proximo: \"seguinte\")`.";

    "E2161", "campo do desenho não existe",
    "Cada forma de `@visualizar` lê campos com nomes combinados: a pilha, a fila e o heap leem `itens`; a lista lê `cabeca` e, em cada nó, `valor` e `proximo`; a árvore lê `raiz` e, em cada nó, `valor` e `esquerda`/`direita` (ou `filhos`); a tabela hash lê `baldes`; o grafo lê `adjacencia`; a união e busca lê `pai`; a matriz lê `dados`. Se o seu campo tem outro nome, diga o nome com a opção da forma.\n\nErrado:\n    @visualizar(como: \"pilha\")\n    classe Pilha {\n        elementos: inteiro[] = []\n    }\n\nCerto:\n    @visualizar(como: \"pilha\", itens: \"elementos\")\n    classe Pilha {\n        elementos: inteiro[] = []\n    }";

    "E2162", "campo do desenho com tipo incompatível",
    "O campo existe, mas não tem o tipo que a forma de `@visualizar` desenha: `itens` e `baldes` precisam ser vetores, `cabeca` e `raiz` precisam guardar um nó (objeto) ou nulo, `adjacencia` precisa ser um dicionário, `pai` um vetor de inteiros e `dados` um vetor de vetores.\n\nErrado:\n    @visualizar(como: \"pilha\")\n    classe Pilha {\n        itens: texto = \"\"\n    }\n\nCerto:\n    @visualizar(como: \"pilha\")\n    classe Pilha {\n        itens: texto[] = []\n    }";

    "E2190", "tipo que não passa para o C",
    "Cada parâmetro de uma função `externo` precisa de um tipo, e o tipo precisa ser um dos que a máquina sabe passar para uma biblioteca em C. São eles: `inteiro` (o `long long` do C, 64 bits), `inteiro32` (o `int`), `real` (o `double`), `texto` (um `const char *` terminado em zero) e `logico` (um `int` que vale 0 ou 1). No retorno também vale `vazio` (o `void`), ou nenhum tipo.\n\nErrado:\n    externo \"m\" {\n        função cos(x): real              // falta o tipo\n        função soma(v: real[]): real     // vetor não passa\n    }\n\nCerto:\n    externo \"m\" {\n        função cos(x: real): real\n    }\n\nPara passar estruturas, vetores ou ponteiros, escreva em C uma função de apoio que receba só esses tipos.";

    "E2191", "bloco externo mal formado",
    "O bloco `externo \"biblioteca\" { ... }` declara funções de uma biblioteca nativa (escrita em C) para o programa chamar. Ele tem regras próprias: fica no topo do arquivo (fora de funções e blocos), tem o nome da biblioteca, e cada função tem no máximo 6 parâmetros, sem valor padrão e sem `...`. O limite de 6 vem da tabela fixa de formas de chamada que a máquina usa no lugar da libffi.\n\nErrado:\n    função f() {\n        externo \"m\" { função cos(x: real): real }\n    }\n\nCerto:\n    externo \"m\" {\n        função cos(x: real): real\n    }\n\n    função f() { escreva(cos(0.0)) }\n\nO bloco exige o nível completo e só funciona com permissão para a FFI (veja E3120).";

    "E2200", "turmas.toml inválido",
    "O `gandr turmas servir` lê a configuração do servidor no `turmas.toml`: a seção [servidor] (endereço público, pasta do editor, pasta dos dados) e os [[exercicio]] oferecidos. A mensagem diz o campo que falta ou está errado.\n\nExemplo mínimo:\n    [servidor]\n    endereco = \"https://gandr.escola.edu.br\"\n    editor = \"web/dist\"\n    dados = \"dados\"\n\n    [[exercicio]]\n    id = \"soma\"\n    arquivo = \"exercicios/soma/exercicio.toml\"\n\n`gandr turmas exemplo` mostra um turmas.toml comentado e o guia completo está em docs/turmas.md. O `lti.toml` antigo, com [ferramenta] e [[plataforma]], não vale mais: o Gandr deixou o LTI e as turmas ficam no próprio servidor. Troque [ferramenta] por [servidor] e apague as [[plataforma]].";

    "E2203", "pedido recusado pelo servidor das turmas",
    "O servidor das turmas (`gandr turmas servir`) recusou o pedido do editor ou do painel. A mensagem diz o motivo; os mais comuns são:\n    - a sessão acabou: entre de novo com e-mail e senha;\n    - você não está na turma da atividade, ou ela foi arquivada;\n    - a atividade ainda não abriu, já fechou ou acabaram as tentativas;\n    - a prova já terminou para você, ou o tempo dela acabou;\n    - o painel pediu algo que só o professor da turma pode fazer.\n\nQuando a correção foi feita mas a nota não pôde ser guardada, a resposta continua no editor: copie o código antes de fechar e entregue de novo quando o problema for resolvido. Erros do próprio servidor (banco, disco) aparecem no terminal onde o `gandr turmas servir` está rodando.";

    "E2210", "o corpo do `paralelo para cada` grava fora dele",
    "As voltas de `paralelo para cada` rodam ao mesmo tempo, cada núcleo com a sua cópia dos valores. Se o corpo gravasse numa variável de fora (ou mudasse um vetor, dicionário ou objeto de fora), cada núcleo mudaria a sua cópia e o resultado dependeria de qual terminou primeiro. Por isso o compilador recusa.\n\nErrado:\n    var soma = 0\n    paralelo para cada x em v {\n        soma = soma + x\n    }\n\nCerto: o corpo calcula e escreve, e o resultado que interessa sai com `sustar`:\n    var primeiro = paralelo para cada x em v {\n        se éPrimo(x) { sustar x }\n    }\n\nPara juntar resultados, use tarefas: cada `tarefa` devolve o seu valor e `aguardar` entrega na ordem que você pedir.\n    var a = tarefa somar(v, 0, 500)\n    var b = tarefa somar(v, 500, 1000)\n    escreva(aguardar a + aguardar b)";

    "E2211", "`retorna`, ou `sustar` de um laço de fora, dentro do `paralelo para cada`",
    "O corpo do `paralelo para cada` roda em outros núcleos, como uma função à parte, então não dá para retornar da função de fora nem pular para um laço de fora lá de dentro. Para parar o laço use `sustar` (que pode levar um valor); para pular para a próxima volta, `continua`.\n\nErrado:\n    função achar(v: inteiro[]): inteiro {\n        paralelo para cada x em v {\n            se x > 10 { retorna x }\n        }\n        retorna -1\n    }\n\nCerto:\n    função achar(v: inteiro[]): inteiro {\n        var r = paralelo para cada x em v {\n            se x > 10 { sustar x }\n        }\n        retorna r ?? -1\n    }";

    "E2212", "`tarefa` ou `aguardar` mal usado",
    "`tarefa` vem antes de uma chamada de função e roda essa chamada em outro núcleo: o programa segue sem esperar. `aguardar` recebe a tarefa, espera ela terminar e devolve o resultado da função.\n\nErrado:\n    var t = tarefa 2 + 3        // não é uma chamada\n    var r = aguardar 10          // não é uma tarefa\n\nCerto:\n    var t = tarefa calcular(dados)\n    escreva(\"enquanto isso...\")\n    var r = aguardar t\n\nA função roda sobre cópias dos argumentos e das variáveis globais: o que ela mudar fica na cópia. O que volta é o resultado.";

    "E2213", "gerador mal formado",
    "Uma função com `produzir` é um gerador: cada `produzir` entrega um item e pausa a função até o próximo pedido. Por isso o tipo de retorno é `Iteravel<T>` (ou `Iterador<T>`), e o `retorna` só encerra, sem valor.\n\nErrado:\n    função pares(n: inteiro): inteiro {\n        para i de 0 até n { produzir i * 2; }\n        retorna 0;\n    }\n\nCerto:\n    função pares(n: inteiro): Iterável<inteiro> {\n        para i de 0 até n { produzir i * 2; }\n    }\n    para cada p em pares(5) { escreva(p); }\n\nUm gerador também não roda em `paralelo` nem dentro de uma função de uma linha.";

    "E3001", "estouro de inteiro",
    "O resultado não cabe num `inteiro` de 64 bits (o maior é 9223372036854775807). Em vez de dar um número errado em silêncio, o Gandr para e avisa. Fatoriais passam do limite a partir de 21!.\n\nPara números maiores, use `inteiroGrande`, que não tem limite (literal com sufixo g, como `1g`, ou a conversão `inteiroGrande(n)`), ou `real` (aproximado).";

    "E3002", "divisão por zero",
    "Não existe divisão por zero. Verifique o divisor antes de dividir:\n\n    se n != 0 { escreva(soma / n) }";

    "E3003", "conversão inválida",
    "O texto não representa um valor do tipo pedido. Por exemplo, inteiro(\"12a\") não é um inteiro.\n\nPara ler do teclado com nova tentativa automática, use leia.inteiro() ou leia.real().";

    "E3004", "expoente negativo em potência de inteiros",
    "2 ** -1 é 0.5, que não é inteiro. Use um real na base: 2.0 ** -1.";

    "E3005", "variável sem valor",
    "A variável foi declarada sem valor inicial e lida antes de receber um. Dê um valor na declaração (var x = 0) ou atribua antes de usar.";

    "E3006", "passo zero",
    "Um laço `para` com passo 0 nunca terminaria, e um intervalo ou uma fatia com passo 0 (`1..10 passo 0`, `v[::0]`) nunca andariam. Use um passo positivo para contar para cima ou negativo para contar para baixo.";

    "E3007", "índice fora dos limites",
    "Vetores e textos começam no índice 0 e vão até tamanho - 1. Um vetor de 3 elementos tem os índices 0, 1 e 2.\n\nErrado:\n    para i de 0 até v.tamanho() { escreva(v[i]) }\n\nCerto:\n    para i de 0 até v.tamanho() - 1 { escreva(v[i]) }\n    para cada x em v { escreva(x) }";

    "E3008", "chave inexistente",
    "O dicionário não tem esta chave. Teste antes com `contem` ou use obter(chave, padrão).\n\n    se d.contem(\"ana\") { escreva(d[\"ana\"]) }\n    escreva(d.obter(\"ana\", 0))";

    "E3009", "coleção vazia",
    "A operação precisa de pelo menos um elemento (por exemplo, remover o último, achar o máximo). Teste com vazio() antes.";

    "E3010", "valor nulo",
    "O operador ! (desembrulhar) foi aplicado a um opcional que estava nulo. Use ?? para dar um valor padrão:\n\n    escreva(x ?? 0)";

    "E3011", "tipo errado durante a execução",
    "Um valor do tipo `qualquer` (ou de um parâmetro sem tipo declarado) chegou com um tipo que a operação não aceita. Declarar os tipos dos parâmetros faz o verificador achar este erro antes de rodar.";

    "E3012", "operação matemática inválida",
    "A operação não tem resultado para esses valores, como raiz de número negativo ou sorteio entre um mínimo maior que o máximo. A mensagem diz qual valor causou o problema.";

    "E3013", "estrutura com ciclo ou funda demais",
    "O valor não pode ser escrito no formato pedido. Um vetor, dicionário ou objeto que aparece dentro de si mesmo (um ciclo) nunca terminaria de ser escrito em JSON, e valores com centenas de níveis, um dentro do outro, também são recusados.\n\nErrado:\n    var a: qualquer[] = [1, 2]\n    a.adicionar(a)\n    escreva(formatos.json(a))\n\nCerto: guarde um identificador no lugar da referência que fecha o ciclo.\n    var pessoas = {1: {\"nome\": \"Ana\", \"amigo\": 2}, 2: {\"nome\": \"Bia\", \"amigo\": 1}}\n\n`escreva` aceita ciclos: mostra `[...]` no lugar da repetição.";

    "E3014", "dispersão inválida",
    "A classe define `dispersao()` para ser usada em conjuntos e como chave de dicionário, mas o método não devolveu um inteiro. `dispersao()` deve devolver um inteiro que só depende dos campos que o `operador ==` compara: objetos iguais precisam ter a mesma dispersão.\n\nCerto:\n    classe Ponto {\n        x: inteiro\n        y: inteiro\n        construtor(x: inteiro, y: inteiro) { isto.x = x; isto.y = y }\n        operador ==(o: Ponto): lógico { retorna isto.x == o.x e isto.y == o.y }\n        dispersão(): inteiro { retorna isto.x * 31 + isto.y }\n    }";

    "E3015", "vetor com tamanho diferente na desestruturação",
    "Sem resto, `var [a, b] = v` precisa de um vetor com exatamente um elemento para cada nome; com resto, `var [a, b, ...resto] = v` precisa de pelo menos um elemento para cada nome antes do resto (o resto pode ficar vazio). Como o tamanho de um vetor só é conhecido durante a execução, a conferência acontece nesse momento.\n\nErrado:\n    var [a, b] = [1, 2, 3]\n\nCerto:\n    var [a, b, ...resto] = [1, 2, 3]   // resto é [3]";

    "E3016", "estouro de decimal",
    "Um `decimal` guarda até 28 dígitos exatos. Quando uma conta gera mais casas depois da vírgula, elas são arredondadas (para o par mais próximo, como fazem os bancos); quando a parte inteira sozinha passa de 28 dígitos, não há o que cortar e o Gandr para.\n\nErrado:\n    var d = decimal(\"9999999999999999999999999999\") + 1\n\nCerto (inteiro sem limite):\n    var g = 9999999999999999999999999999g + 1";

    "E3017", "potência grande demais",
    "Uma potência de `inteiroGrande` daria um número com mais de 100000 dígitos. Calcular e mostrar um número assim leva muito tempo e muita memória, então o Gandr para antes.\n\nErrado:\n    escreva(10g ** 1000000)\n\nCerto (aproximado):\n    escreva(2.0 ** 1000)";

    "E3020", "estouro de pilha",
    "Chamadas demais, uma dentro da outra, quase sempre por recursão sem caso base (ou com caso base que nunca é alcançado). Confira se a função para em algum momento e se cada chamada se aproxima do caso base.\n\n    função fatorial(n: inteiro): inteiro {\n        se n <= 1 { retorna 1 }          // caso base\n        retorna n * fatorial(n - 1)      // aproxima do caso base\n    }";

    "E3021", "limite de passos atingido",
    "O programa executou mais instruções do que o limite configurado (usado pelo corretor e pelo editor web). Provavelmente há um laço que nunca termina: confira se a condição muda dentro do laço.";

    "E3022", "execução interrompida",
    "O programa foi parado de fora antes de terminar: o botão Parar do editor, o depurador ou o `gandr testar` com limite de tempo (`--limite-tempo` ou `limite_tempo_ms` no pacote.toml), quando um teste passa do tempo. O programa em si pode não ter erro nenhum; se ele foi parado por demorar, procure um laço que não termina ou um algoritmo lento demais para o tamanho dos dados.";

    "E3023", "limite de memória atingido",
    "O programa passou do limite de memória configurado (no corretor, `limite_memoria_mb` do exercicio.toml). Costuma ser um laço que acrescenta elementos sem parar, uma recursão que cria vetores a cada chamada ou um vetor muito maior do que o problema precisa.\n\nErrado:\n    var v: inteiro[] = []\n    enquanto verdadeiro { v.adicionar(1) }\n\nConfira a condição de parada dos laços e se as estruturas crescem só o necessário.";

    "E3024", "limite de tempo atingido",
    "O programa rodou por mais tempo do que o limite configurado (no corretor, `limite_tempo_ms` do exercicio.toml). Pode ser um laço que nunca termina, um algoritmo lento demais para o tamanho da entrada ou uma espera longa com `tempo.dormir`.\n\nConfira a condição de parada dos laços, troque o algoritmo por um mais eficiente (por exemplo, busca binária no lugar de busca linear) e tire as esperas que o exercício não pede.";

    "E3026", "estouro de tipo com tamanho",
    "Um valor calculado ao rodar não coube no tipo com tamanho do lugar onde ia ser guardado: um `byte` que passou de 255, um `int` que passou de 2147483647, um `float` que passou de 3.4e38. O Gandr confere a faixa antes de guardar e para, como o C# faz dentro de um bloco `checked`. Sem `checked`, o C# daria a volta na faixa e guardaria outro número em silêncio (255 + 1 vira 0 num `byte`); a mensagem mostra esse número.\n\nO Gandr confere variáveis, parâmetros, campos, retornos, elementos guardados por índice e os métodos `adicionar`, `empilhar` e `inserir` de vetores. Um valor que já vem de um lugar com o mesmo tipo, ou com um tipo menor (um `byte` guardado num `int`), não é conferido de novo.\n\nErrado:\n    var b: byte = 250;\n    para (var k = 0; k < 10; k++) { b++; }\n\nCerto:\n    var b: int = 250;\n    para (var k = 0; k < 10; k++) { b++; }";

    "E3030", "a entrada acabou",
    "O programa pediu mais dados com leia() do que foram digitados ou fornecidos no arquivo de entrada.";

    "E3040", "asserção falhou",
    "Uma `assercao` encontrou a condição falsa. Asserções documentam o que o programador tem certeza de que é verdade; quando falham, há um defeito antes deste ponto.";

    "E2042", "tipo não atende à restrição",
    "Uma classe ou função genérica declarou o que espera do parâmetro de tipo (por exemplo `<T: Comparavel>`), e o tipo usado não atende.\n\nErrado:\n    função maior<T: Comparável>(a: T, b: T): T { ... }\n    maior(novo Caixa(), novo Caixa())   // Caixa não implementa Comparável\n\nCerto:\n    classe Caixa implementa Comparável<Caixa> {\n        peso: inteiro = 0\n        comparar(outra: Caixa): inteiro { retorna isto.peso - outra.peso }\n    }";

    "E3050", "erro não tratado",
    "Um erro foi lançado com `falhar` (ou aconteceu durante a execução) e nenhum `tente ... pegue` o tratou, então o programa parou.\n\nPara tratar:\n    tente {\n        conta.sacar(500)\n    } pegue (e: ErroDeValor) {\n        escreva(\"não deu:\", e.mensagem)\n    }";

    "E3060", "erro de arquivo",
    "O arquivo não pôde ser lido ou escrito: ele não existe, o caminho está errado ou falta permissão. Confira o caminho (relativo à pasta onde o programa roda) e use `arquivos.existe(caminho)` antes de ler.";

    "E3061", "objeto sem o membro pedido",
    "Durante a execução, o objeto não tinha o campo ou método usado. Isso acontece quando o valor é de outro tipo do que o esperado (por exemplo, `qualquer`).";

    "E3031", "membro não visível durante a execução",
    "O campo é `privado` (só a própria classe usa) ou `protegido` (a classe e as subclasses usam), e foi lido ou alterado de fora, por meio de um valor do tipo `qualquer`. O verificador não sabe a classe de um valor `qualquer`, então a regra é conferida quando o programa roda.\n\nErrado:\n    classe Conta { privado saldo: real = 0 }\n    var c: qualquer = novo Conta()\n    escreva(c.saldo)\n\nCerto: use um método ou acessor público da classe.\n    classe Conta {\n        privado saldo: real = 0\n        obter saldoAtual: real { retorna isto.saldo }\n    }";

    "E3064", "recurso bloqueado neste ambiente",
    "O programa tentou usar arquivos, programas externos ou a rede num ambiente que não permite: o corretor automático, os testes e o editor web rodam a resposta isolada, sem acesso ao disco, a outros programas nem à rede.\n\nNa correção automática, a entrada vem de `leia()` e a saída vai para `escreva()`. Tire o uso de `arquivos`, de `sistema.executar` (ou da rede) da resposta.";

    "E3070", "expressão regular inválida",
    "O padrão da expressão regular está mal escrito: um parêntese ou colchete sem par, um quantificador sem nada antes, uma opção desconhecida ou um escape que não existe. `regex(fonte, opcoes)` cria durante a execução o mesmo valor que o literal `r/fonte/opcoes` e confere as mesmas regras (no literal o erro sai na leitura, como E0008). Num texto Gandr a barra invertida também é escape, por isso `\\d` no padrão se escreve `\"\\\\d\"` (ou use um texto cru, `c\"\\d\"`).\n\nErrado:\n    regex(\"[0-9\", \"\")\n    regex(\"a{2,1}\", \"\")\n\nCerto:\n    regex(\"[0-9]+\", \"\")\n    regex(\"a{1,2}\", \"i\")\n\nOpções: i (ignora maiúsculas e minúsculas), m (^ e $ valem em cada linha), s (o ponto também casa com a quebra de linha). Para procurar um símbolo especial ao pé da letra, escape-o com barra invertida: \\. \\( \\[.";

    "E3071", "expressão regular trabalhou demais",
    "A busca testou caminhos demais e foi interrompida para o programa não travar. Isso acontece com quantificadores aninhados que podem dividir o mesmo texto de muitas formas, como (a+)+ ou (a|a)*.\n\nErrado:\n    \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaab\".corresponde(\"(a+)+c\")\n\nCerto:\n    \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaab\".corresponde(\"a+c\")";

    "E3072", "dados mal formatados",
    "O texto não está no formato pedido (JSON, CSV, YAML ou TOML). A mensagem mostra a linha e a coluna onde a leitura parou.\n\nErrado:\n    formatos.lerJson(\"{nome: 1}\")      // em JSON as chaves têm aspas\n\nCerto:\n    formatos.lerJson(\"{\\\"nome\\\": 1}\")";

    "E3073", "processo não pôde rodar",
    "`sistema.executar` não conseguiu iniciar o programa pedido: ele não existe, não está no caminho (PATH) ou o ambiente não permite criar processos (como no editor do navegador).\n\nConfira o nome do programa e teste no terminal antes.";

    "E3074", "teste passou do limite de tempo",
    "A função de teste está marcada com `@limiteTempo` e o corpo dela levou mais do que o limite para terminar. O teste falha mesmo que as afirmações tenham passado: o limite serve para cobrar uma solução eficiente (por exemplo, ordenar 100.000 números em menos de um segundo). Os ganchos `antesDeCada` e `depoisDeCada` não entram na conta.\n\nConfira se o algoritmo tem a complexidade esperada (um laço dentro de outro sobre os mesmos dados costuma ser O(n²)) ou, se o limite estava apertado demais, aumente-o: `@limiteTempo(\"2s\")`.";

    "E3080", "estrutura de dados cheia",
    "A estrutura tem uma capacidade fixa e já está com todos os lugares ocupados, então não cabe mais um elemento (o estouro, ou overflow). É o caso da `FilaCircular` do módulo `estruturas`, que reserva um vetor de tamanho fixo no construtor.\n\nErrado:\n    var f = novo FilaCircular<inteiro>(2)\n    f.enfileirar(1)\n    f.enfileirar(2)\n    f.enfileirar(3)      // não cabe\n\nCerto:\n    se f.cheia() { f.desenfileirar() }\n    f.enfileirar(3)\n\nSe o tamanho não é conhecido de antemão, use uma estrutura que cresce, como `Fila` ou `Deque`.";

    "E3081", "entrada inválida para o algoritmo",
    "O algoritmo só funciona quando a entrada cumpre uma condição, e esta entrada não cumpre. Exemplos do módulo `algoritmos`: a ordenação topológica pede um grafo dirigido sem ciclos; Dijkstra pede arestas sem peso negativo (use Bellman-Ford); Bellman-Ford para quando acha um ciclo de peso negativo, em que o caminho mínimo não existe; a ordenação por contagem pede inteiros não negativos; a busca binária pede um vetor ordenado.\n\nA mensagem diz qual condição falhou. Confira os dados antes de chamar o algoritmo, ou escolha outro algoritmo que aceite essa entrada.";

    "E3082", "não foi possível desenhar",
    "`desenhar(valor)` desenha vetores (com os índices), tuplas, conjuntos, dicionários e objetos de classes marcadas com `@visualizar`. Um número, um texto ou um objeto de classe sem `@visualizar` não tem desenho, e o formato precisa ser \"texto\" ou \"svg\".\n\nErrado:\n    classe Pilha { itens: inteiro[] = [] }\n    desenhar(Pilha())\n\nCerto:\n    @visualizar(como: \"pilha\")\n    classe Pilha { itens: inteiro[] = [] }\n    desenhar(Pilha())";

    "E3085", "falha de rede",
    "Uma operação do módulo `rede` não deu certo: o servidor não existe, recusou a conexão, demorou mais que o tempo limite, fechou a conexão no meio ou respondeu algo que não é HTTP. A mensagem diz o endereço e o motivo.\n\nEndereços com https precisam do programa `curl` instalado (o Gandr não tem TLS próprio); sem ele, use http ou instale o curl.\n\nExemplo:\n    importar rede\n    tente {\n        var r = rede.obter(\"http://localhost:8080/\", tempoLimite: 2000)\n        escreva(r.estado)\n    } pegue (e) {\n        escreva(\"sem resposta: \" + e.mensagem)\n    }\n\nNa correção automática e nos testes a rede é sempre recusada (E3064).";

    "E3086", "entrada inválida para o módulo cripto",
    "A função do módulo `cripto` recebeu um valor que não serve: um texto que não é hexadecimal ou Base64 válido, uma chave vazia, um algoritmo desconhecido, um número fora da faixa do RSA de brinquedo ou um módulo que não tem inverso. A mensagem diz o que faltou.\n\nErrado:\n    cripto.deHex(\"xyz\")\n    cripto.vigenere(\"texto\", \"\")\n\nCerto:\n    cripto.deHex(\"6f69\")          // \"oi\"\n    cripto.vigenere(\"texto\", \"chave\")\n\nAs cifras do módulo (César, Vigenère, XOR, RSA de brinquedo) são para aprender: nunca proteja dados reais com elas.";

    "E3087", "documento brasileiro inválido",
    "A função do módulo `brasil` precisa de um documento ou código bem formado (CPF, CNPJ, CEP, placa, telefone, data) e recebeu outro. As funções de validação (`cpfValido`, `cnpjValido`...) nunca dão este erro: elas respondem falso. Ele aparece nas que transformam o valor, como `formatarCpf`, e na consulta de CEP.\n\nErrado:\n    brasil.formatarCpf(\"123\")\n\nCerto:\n    se brasil.cpfValido(cpf) {\n        escreva(brasil.formatarCpf(cpf))\n    }";

    "E3088", "imagem inválida",
    "O arquivo ou texto não é uma imagem que o módulo `imagens` saiba ler, ou está corrompido. São aceitos PNG (todos os tipos de cor, com ou sem entrelaçamento) e Netpbm: P1 e P4 (PBM, preto e branco), P2 e P5 (PGM, tons de cinza) e P3 e P6 (PPM, colorido). A mensagem diz o que estava errado: assinatura, cabeçalho, CRC de um pedaço do PNG, soma Adler-32 dos dados comprimidos ou pixels faltando. Também aparece com um núcleo de convolução que não é uma matriz quadrada de lado ímpar ou com um tamanho de imagem impossível.\n\nErrado:\n    imagens.deTexto(\"P3 2 2 255 1 2 3\")   // faltam pixels\n\nCerto:\n    imagens.deTexto(\"P2 2 1 255 0 255\")   // 2 x 1, preto e branco";

    "E3089", "tabela com dados incompatíveis",
    "A operação do módulo `dados` recebeu dados que não combinam com a tabela: colunas de tamanhos diferentes, uma coluna nova com mais ou menos valores do que a tabela tem linhas, uma agregação desconhecida, uma estatística numa coluna de textos ou uma origem que não vira tabela.\n\nErrado:\n    dados.tabela({\"nome\": [\"Ana\", \"Bia\"], \"nota\": [8]})\n\nCerto:\n    dados.tabela({\"nome\": [\"Ana\", \"Bia\"], \"nota\": [8, nulo]})   // nulo marca o valor ausente\n\nAgregações aceitas: soma, média, mediana, mínimo, máximo, contagem.";

    "E3090", "gráfico com dados inválidos",
    "O gráfico recebeu dados que não dá para desenhar: rótulos e valores de tamanhos diferentes, valores que não são números, uma pizza com valor negativo ou sem nenhum valor positivo, ou uma série de outro tipo de gráfico.\n\nErrado:\n    grafico.barras([\"jan\", \"fev\"], [10])\n\nCerto:\n    grafico.barras([\"jan\", \"fev\"], [10, 12])";

    "E3091", "gerador esgotado ou reentrante",
    "O gerador já entregou todos os itens e recebeu outro pedido de `proximo()`, ou pediu o próximo item a si mesmo enquanto ainda rodava.\n\nConfira antes de pedir:\n    var it = pares(3).iterador();\n    enquanto it.temProximo() { escreva(it.proximo()); }\n\nOu percorra com `para cada`, que para sozinho no fim.";

    "E3120", "biblioteca nativa sem permissão",
    "O programa usa um bloco `externo`, que chama funções de uma biblioteca em C. Uma função em C roda fora das proteções do Gandr: pode ler e apagar arquivos, travar o programa ou corromper a memória se for declarada com os tipos errados. Por isso essa porta vem fechada.\n\nNo terminal, quem roda o programa abre a porta:\n    gandr executar --permitir-ffi programa.gandr\n    gandr compilar --permitir-ffi programa.gandr -o programa\n\nNum projeto com pacote.toml, a permissão pode ficar no arquivo:\n    [permissões]\n    ffi = true\n\nO corretor automático, os testes, o modo isolado e o editor web recusam sempre, mesmo com permissão.";

    "E3121", "biblioteca ou função nativa não encontrada",
    "A máquina não achou a biblioteca do bloco `externo` ou não achou nela a função declarada. O nome da biblioteca pode ser curto ou um caminho: \"c\" e \"m\" são a libc e a libm do sistema; um nome como \"contas\" vira libcontas.so (Linux), libcontas.dylib (macOS) ou contas.dll (Windows), procurados nos lugares de costume do sistema; um caminho como \"./libcontas.so\" é usado como está. O nome da função tem de ser o do C, exatamente (maiúsculas contam).\n\nExemplo:\n    externo \"m\" {\n        função cos(x: real): real\n    }\n\nA mensagem traz a resposta do sistema, que costuma dizer o que faltou.";

    "E3122", "argumento que não cabe no tipo do C",
    "O valor passado para uma função `externo` não cabe no tipo de C declarado: um inteiro grande demais para um `inteiro32` (que vai de -2147483648 a 2147483647) ou um texto com o caractere nulo (\\0) no meio, que em C marcaria o fim do texto.\n\nErrado:\n    externo \"c\" { função abs(x: inteiro32): inteiro32 }\n    escreva(abs(5000000000))\n\nCerto: declare o parâmetro como `inteiro` (o `long long` do C) se a função aceitar, ou confira o valor antes de chamar.";

    "E3130", "valor que não passa para outro núcleo",
    "`tarefa` e `paralelo para cada` mandam para os outros núcleos cópias dos valores que a função usa: números, textos, vetores, dicionários, conjuntos, tuplas, objetos, classes e funções. Alguns valores não têm cópia, porque representam algo que só existe onde foi criado: um arquivo aberto, uma conexão, um iterador ou outra tarefa.\n\nErrado:\n    var arq = arquivos.abrir(\"dados.txt\", \"l\")\n    var t = tarefa contarLinhas(arq)\n\nCerto: passe o nome e abra dentro da função:\n    var t = tarefa contarLinhas(\"dados.txt\")";

    "E3099", "erro interno do Gandr",
    "Isto é um defeito do Gandr, não do seu programa. Por favor, relate em github.com/gabrielandre-math/gandr com o código que causou o erro.";

    "E4001", "construção sem tradução fiel",
    "`gandr traduzir --para python` e `--para javascript` transformam o programa em código da outra linguagem, mas alguns recursos só existem dentro do Gandr: `medir`, `contarOperacoes`, `complexidade`, `memoria()`, `coletarCiclos()`, `pausar()`, `ajuda()`, `refletir()`, os módulos `testes`, `teste` e `afirmar`, os desenhos e as importações calculadas durante a execução. Eles dependem do contador de operações, do depurador ou da própria máquina do Gandr, e a outra linguagem não tem nada igual.\n\nO tradutor recusa o programa e aponta cada uso. Para traduzir mesmo assim, use `--forcar`: a construção vira um comentário (como instrução) ou uma chamada que lança `ErroNaoImplementado` (como valor), e o resto do programa é traduzido normalmente.\n\nExemplo:\n    medir(funcao() { ordenar(v) })      // sem tradução\n\nNa tradução, meça o tempo com `tempo.milissegundos()`, que existe nos dois módulos de apoio.";

    "E4002", "função da biblioteca sem tradução",
    "A função ou o método da biblioteca do Gandr ainda não tem versão no módulo de apoio da outra linguagem (`gandr_apoio.py` ou `gandr_apoio.js`), ou um nome do programa não pode virar um nome válido no destino (como um caminho de módulo com caracteres especiais).\n\nO tradutor recusa o programa e aponta cada uso. Com `--forcar`, a chamada é traduzida assim mesmo e falha ao rodar, se chegar a ser executada. A lista do que é traduzido está em docs/traducao.md; para seguir, troque a chamada por um código equivalente com as funções que já têm tradução.";

    "E4101", "construção fora do subconjunto do back-end C",
    "`gandr compilar --para c` traduz o programa para C legível, uma função de C para cada função do Gandr, mas só para um subconjunto da linguagem: inteiros, reais, lógicos, caracteres e textos; `se`, `escolha`, os laços, `sustar` e `continua` (com rótulos); funções com recursão, valores padrão e argumentos nomeados; vetores desses tipos (também vetores de vetores); classes com herança, interfaces, membros estáticos e propriedades; `escreva`, `leia` e as funções de matemática mais comuns.\n\nRegistros, enumerações, dicionários, tuplas, opcionais que não são objetos, funções anônimas, `tente`, módulos do programa e genéricos ficam de fora. O tradutor recusa o programa e aponta cada uso, para que o C gerado nunca se comporte diferente da máquina do Gandr.\n\nPara um executável com o programa inteiro, use o compilador de sempre, que leva a máquina do Gandr junto:\n    gandr compilar programa.gandr -o programa\n\nA lista completa do subconjunto está em docs/compilacao.md.";

    "E4102", "tipo fora do subconjunto do back-end C",
    "O back-end C (`gandr compilar --para c`) só sabe representar os tipos básicos (`inteiro`, `real`, `logico`, `caractere`, `texto`) e vetores deles, inclusive vetores de vetores. Uma variável, um parâmetro ou um retorno de outro tipo, como `qualquer`, `inteiro?`, `dicionario<texto, inteiro>`, uma tupla, uma função guardada em variável ou um objeto de classe, não tem tradução.\n\nUm tipo `qualquer` costuma aparecer quando a variável não tem anotação e o valor inicial não diz o tipo; anotar ajuda:\n    var total: inteiro = 0\n\nSe o programa precisa desses tipos, gere o executável com `gandr compilar programa.gandr`, que aceita a linguagem inteira.";

    "E4103", "função da biblioteca sem versão no back-end C",
    "A função ou o método da biblioteca padrão ainda não tem versão no apoio em C que vai junto do arquivo gerado por `gandr compilar --para c`. Já têm: `escreva`, `leia` (com `leia.inteiro` e `leia.real`), `tamanho`, `texto`, `inteiro`, `real`, `absoluto`, `raiz`, `potencia`, `maximo`, `minimo`, `caractere`, `vetor(n, valor)`, as funções trigonométricas, logaritmos, `piso` e `teto` de `matematica`, e os métodos mais simples de vetor e texto (veja docs/compilacao.md).\n\nTroque a chamada por um laço ou uma conta equivalente, ou gere o executável com `gandr compilar programa.gandr`, que leva a biblioteca inteira.";

    "E4110", "executável com programa estragado",
    "Um executável gerado por `gandr compilar` leva o programa anexado no fim do próprio arquivo, com uma soma de verificação. Ao iniciar, ele confere a soma, a versão do formato e a biblioteca padrão com que o programa foi compilado. Este erro aparece quando o arquivo foi alterado ou cortado depois de gerado (uma cópia incompleta, um antivírus, uma ferramenta que mexeu no binário) ou quando o runtime usado em `--runtime` é de outra versão do Gandr.\n\nGere o executável de novo:\n    gandr compilar programa.gandr -o programa\n\nNo macOS, assine depois de gerar (`codesign -s - programa`); outras ferramentas de assinatura podem mexer no arquivo de um jeito que o runtime não reconhece.";

    "W0101", "variável nunca usada",
    "A variável recebe valor mas nunca é lida. Pode ser um resto de código ou um erro de digitação em outro lugar. Se for proposital, comece o nome com _.";

    "W0102", "nome esconde outro",
    "Uma variável num bloco interno tem o mesmo nome de outra de fora (da mesma função ou uma variável global do arquivo). Dentro do bloco, o nome se refere só à de dentro, o que costuma confundir.";

    "W0103", "o laço não executa nenhuma vez",
    "No `para i de A ate B`, o passo padrão é 1. Se A é maior que B, o laço não executa. Para contar para baixo, escreva o passo:\n\n    para i de 10 até 1 passo -1 { escreva(i) }";

    "W0104", "código inalcançável",
    "As instruções depois de `retorna`, `sustar` ou `continua` no mesmo bloco nunca executam. Num `escolha`, um `caso` que vem depois de outro que já casa com qualquer valor (como `caso _:` ou `caso n:`), ou depois de casos que já cobrem todos os valores, também nunca executa.\n\nErrado:\n    escolha n {\n        caso _: escreva(\"outro\")\n        caso 0: escreva(\"zero\")\n    }\n\nCerto:\n    escolha n {\n        caso 0: escreva(\"zero\")\n        caso _: escreva(\"outro\")\n    }";

    "W0105", "escolha não cobre todas as variantes",
    "O `escolha` sobre uma enumeração não tem `caso` para todas as variantes nem um `padrao`. Se o valor for uma variante esquecida, nenhum caso executa. O mesmo vale para lógicos (faltou `verdadeiro` ou `falso`), opcionais (faltou `nulo`) e vetores (faltou algum tamanho, como o vetor vazio). Casos com guarda (`caso x se ...`) não contam, porque a guarda pode ser falsa.\n\nAcrescente os casos que faltam, um `caso _:` ou um `padrao { }`.";

    "W0106", "pegue inalcançável",
    "Um `pegue` anterior já trata esse tipo de erro (ou uma classe mãe dele), então este nunca executa. Coloque os `pegue` mais específicos primeiro.\n\nErrado:\n    tente { ... } pegue (e: Erro) { ... } pegue (e: ErroDeValor) { ... }\n\nCerto:\n    tente { ... } pegue (e: ErroDeValor) { ... } pegue (e: Erro) { ... }";

    "W0107", "uso de algo obsoleto",
    "A função ou método foi marcado com `@obsoleto` por quem o escreveu: ele ainda funciona, mas deve ser trocado. A mensagem do aviso diz o que usar no lugar.";

    "W0110", "padrão que sempre casa",
    "`se var` e `enquanto var` servem para valores que podem não casar com o padrão: opcionais (`T?`), que podem ser nulos, e padrões que testam variantes, tamanhos ou valores. Quando o padrão casa com qualquer valor, o `senao` nunca executa e o `enquanto var` nunca para.\n\nErrado:\n    var n = 3\n    se var x = n { escreva(x) }\n\nCerto:\n    var nome: texto? = procurar(\"ana\")\n    se var x = nome { escreva(x) } senão { escreva(\"não achei\") }";

    "W0111", "`substituir` sem nada a substituir",
    "`substituir` na frente de uma declaração diz que ela redefine de propósito uma função global da biblioteca. Não há função da biblioteca com esse nome, então o `substituir` não faz nada e pode ser tirado.";

    "W0112", "limite de tempo fora de teste",
    "`@limiteTempo` só é aplicado pelo `gandr testar`, nas funções marcadas com `@teste`. Numa função comum ele não muda nada: a função roda sem limite. Marque a função com `@teste` ou tire o decorador.\n\nCerto:\n    @teste\n    @limiteTempo(\"1s\")\n    função ordena_rapido() {\n        afirmar.igual(ordenado([3, 1, 2]), [1, 2, 3])\n    }";

    "W0113", "divisão inteira com a barra invertida",
    "Como em C# e Java, `/` entre dois inteiros já é a divisão inteira: corta a parte fracionária em direção a zero (7 / 2 é 3 e -7 / 2 é -3). Basta um dos lados ser real para o resultado ser real (7.0 / 2 é 3.5). A `\\` é a forma antiga da divisão inteira, herdada da outra linguagem e do VisuAlg; ela ainda funciona, mas vai sair da linguagem.\n\nAntes:\n    var meio = (início + fim) \\ 2\n\nAgora:\n    var meio = (início + fim) / 2\n\nPara o resultado real, converta um dos lados:\n    var média = real(soma) / quantidade";

    "W0114", "real com mais casas do que o float guarda",
    "Um `float` do C# e do Java guarda cerca de 7 dígitos significativos. O Gandr guarda o `float` com a precisão do `real` (só a faixa é conferida), mas o programa traduzido para C# ou Java perde as últimas casas, e o resultado pode mudar. O aviso mostra o número que o C# guardaria.\n\nPara manter todas as casas, use `double` ou `real`.\n\nAntes:\n    var pi: float = 3.14159265;\n\nDepois:\n    var pi: double = 3.14159265;";

    "W0115", "atribuição que não muda nada",
    "Os dois lados da atribuição são a mesma variável, então ela continua com o valor que tinha. O caso mais comum é o construtor em que o parâmetro tem o nome do campo: dentro do método, o nome sozinho é o parâmetro, e o campo só é alcançado com `isto`.\n\nErrado:\n    classe Conta {\n        privado saldo: real = 0;\n        construtor(saldo: real) {\n            saldo = saldo;\n        }\n    }\n\nCerto:\n    classe Conta {\n        privado saldo: real = 0;\n        construtor(saldo: real) {\n            isto.saldo = saldo;\n        }\n    }";

    "W0116", "divisão inteira num lugar real",
    "Como em C# e Java, `/` entre dois inteiros é a divisão inteira: 7 / 2 é 3. Guardar o resultado numa variável `real` não traz as casas de volta, porque a conversão acontece depois da conta: `var m: real = 7 / 2;` guarda 3.0. O mesmo vale para `acertos / total * 100`: as casas somem antes da multiplicação. O aviso também aparece quando uma média ou uma porcentagem é calculada só com inteiros.\n\nPara manter as casas, um dos lados da divisão precisa ser real.\n\nErrado:\n    var soma = 7 + 8;\n    var media: real = soma / 2;\n\nCerto:\n    var soma = 7 + 8;\n    var media: real = real(soma) / 2;\n\nSe a divisão inteira é o que você quer, guarde o resultado numa variável `: inteiro`.";

    "W0117", "linha sem efeito",
    "A linha faz uma conta, escreve um nome ou chama uma função que só devolve um valor, e o resultado se perde. O programa segue como se ela não existisse.\n\nSem efeito:\n    x + 1;\n    oi;\n    soma(2, 3);\n\nCom efeito:\n    x = x + 1;\n    oi();\n    escreva(soma(2, 3));";

    "W0118", "`^` no lugar da potência",
    "No Gandr, como em C# e Java, `^` compara os bits de dois inteiros: `2 ^ 3` é 1. A potência é `**`: `2 ** 3` é 8.\n\nErrado:\n    var area = lado ^ 2;\n\nCerto:\n    var area = lado ** 2;\n\nO aviso não aparece em programas que usam outros operadores de bits, como `&` e `|`.";

    "W0119", "textos lidos juntados com +",
    "`leia()` devolve texto, e `+` entre dois textos junta um no outro: quem digita 2 e 3 vê 23.\n\nJunta:\n    var a = leia(\"a: \");\n    var b = leia(\"b: \");\n    escreva(a + b);\n\nSoma:\n    var a = leia.inteiro(\"a: \");\n    var b = leia.inteiro(\"b: \");\n    escreva(a + b);";

    "W0120", "`=+` no lugar de `+=`",
    "`x =+ 1` guarda o número +1 em `x` e perde o valor que estava lá. Para somar ao valor que já existe, o sinal vem antes: `x += 1`.\n\nTroca o valor:\n    x =+ 1;\n\nSoma:\n    x += 1;";

    "W0121", "`%d` dentro do escreva",
    "`%d`, `%f` e `%s` são do `printf` do C. O `escreva` mostra o texto como está e, depois dele, os outros valores.\n\nMostra `valor %d 3`:\n    escreva(\"valor %d\", x);\n\nMostra `valor 3`:\n    escreva(\"valor ${x}\");";

    "W0122", "falta o `$` no texto",
    "Para pôr o valor de uma variável no meio do texto, o nome vai entre `${` e `}`. Sem o `$`, as chaves e o nome aparecem na tela como estão.\n\nMostra `Oi {nome}`:\n    escreva(\"Oi {nome}\");\n\nMostra `Oi Ana`:\n    escreva(\"Oi ${nome}\");";

    "W0150", "divisão da outra linguagem",
    "Na outra linguagem, `/` divide e dá um número que pode ter casas decimais (7 / 2 escreve 3.5). No Gandr, como em C# e Java, `/` entre dois inteiros é a divisão inteira (7 / 2 é 3) e basta um lado real para o resultado ser real. Por isso a tradução converte um lado com `real(...)`.\n\noutra linguagem:\n    escreva(7 / 2)\n\nGandr:\n    escreva(real(7) / 2)\n\nPara a divisão inteira, escreva só `/` entre inteiros:\n    escreva(7 / 2)";

    "W0151", "objeto criado sem novo",
    "Na outra linguagem, um objeto é criado chamando a classe como função: `Pessoa(\"Ana\")`. No Gandr, a criação é sempre com `novo`.\n\noutra linguagem:\n    var p = Pessoa(\"Ana\")\n\nGandr:\n    var p = novo Pessoa(\"Ana\")";

    "W0152", "campos de classe declarados automaticamente",
    "Na outra linguagem, um campo passa a existir quando o construtor faz `isto.nome = ...`. No Gandr, os campos são declarados no começo da classe, com tipo e valor inicial. O tradutor declarou os campos como `qualquer`.\n\nGandr:\n    classe Pessoa {\n        nome: texto = \"\"\n        construtor(nome: texto) { isto.nome = nome }\n    }";

    "W0154", "texto somado com outro valor",
    "Na outra linguagem, `\"Total: \" + 10` junta o número ao texto. No Gandr, a conversão é sempre explícita: use `texto(...)` ou a interpolação `${...}`.\n\nGandr:\n    escreva(\"Total: \" + texto(total))\n    escreva(\"Total: ${total}\")";

    "W0155", "função com outro nome no Gandr",
    "A função ou método da outra linguagem existe no Gandr com outro nome (por exemplo, `ordenar` é `ordenado`, `filtrarPor` é `filtrar` e `empilhar` é `adicionar`). O tradutor trocou o nome; ao migrar o programa, use o nome do Gandr. O mesmo aviso aparece para `tipo de`, que no Gandr dá `inteiro` ou `real` em vez de `numero`.";

    "W0156", "variáveis sem tipo",
    "A outra linguagem deixa uma variável guardar valores de qualquer tipo. O tradutor declarou as variáveis como `qualquer`, o que funciona, mas tira do Gandr a chance de achar erros antes de rodar. Ao migrar, declare o tipo de cada variável.\n\nGandr:\n    var idade: inteiro = 0\n    var nome: texto = \"\"";

    "W0157", "erro capturado é um objeto",
    "No `pegue (erro)`, o erro é um objeto. Para ler a mensagem, use `erro.mensagem`.\n\nGandr:\n    tente { ... } pegue (erro) { escreva(erro.mensagem) }";

    "W0158", "comando do dialeto ignorado",
    "O programa usa um comando que não muda o resultado no Gandr (como `pausa`, `timer` ou `arquivo` do VisuAlg) e o tradutor o deixou de fora. Se o programa dependia dele, a saída pode ser diferente.";

    "W0159", "finalmente ainda não existe no Gandr",
    "O Gandr ainda não tem o bloco `finalmente`. O tradutor colocou o conteúdo dele logo depois do `tente`, o que dá o mesmo resultado quando nenhum `retorna` ou erro novo sai do meio do `tente` ou do `pegue`.";

    "W0160", "nome do programa trocado na tradução",
    "O programa original usa como nome de variável, função ou registro uma palavra que o Gandr já usa (como `funcao`, `escreva` ou `tamanho`). O tradutor acrescentou `_` ao fim desse nome, só nele, para o programa traduzido compilar. Ao migrar, escolha um nome que diga o que a variável guarda.\n\nVisuAlg:\n    var funcao: inteiro\n\nGandr:\n    var funcao_: inteiro = 0";

    "W0401", "nível ignorado na tradução",
    "A diretiva `#nivel` limita os recursos que o aluno pode usar no Gandr, mas Python e JavaScript não têm nada parecido. A tradução sai com todos os recursos liberados, e a diretiva vira só um comentário no topo do arquivo traduzido.";

    "D0001", "comparação exata de reais",
    "Reais são aproximados: 0.1 + 0.2 == 0.3 dá falso. Compare com uma tolerância:\n\n    se absoluto(a - b) < 0.000001 { ... }";

    "D0002", "variável lida antes de receber valor",
    "A variável foi declarada sem valor (`var x: inteiro`) e é lida antes de qualquer atribuição. Ela vale o padrão do tipo (0, 0.0, \"\", falso), mas quem lê o programa não sabe se isso foi intencional: quase sempre é um esquecimento.\n\nErrado:\n    var soma: inteiro\n    para i de 1 até 10 { soma = soma + i }\n\nCerto:\n    var soma = 0\n    para i de 1 até 10 { soma = soma + i }\n\nPara desligar: #dicas desligar D0002";

    "D0003", "troca sem variável auxiliar",
    "Para trocar os valores de duas variáveis, `a = b` seguido de `b = a` não funciona: depois da primeira linha as duas já valem b, e o valor antigo de a se perdeu.\n\nErrado:\n    a = b\n    b = a\n\nCerto:\n    var aux = a\n    a = b\n    b = aux\n\nOu, com tupla:\n    a, b = b, a\n\nNum vetor, `v[i], v[j] = v[j], v[i]` ou `v.trocar(i, j)` (os dois contam como troca no `medir`).";

    "D0004", "condição constante em laço",
    "A condição do laço é um valor fixo. Com `enquanto verdadeiro` (ou `repita ... ate falso`) sem `sustar`, `retorna` ou `falhar` dentro, o laço nunca termina. Com `enquanto falso`, o corpo nunca executa.\n\nErrado:\n    enquanto verdadeiro {\n        escreva(\"de novo\")\n    }\n\nCerto:\n    var vezes = 0\n    enquanto vezes < 3 {\n        escreva(\"de novo\")\n        vezes += 1\n    }\n\n`enquanto verdadeiro` com um `sustar` dentro é um padrão comum e não recebe esta dica.";

    "D0005", "laço que não altera a variável da condição",
    "A condição do laço depende só de variáveis que o corpo não muda. Se ela for verdadeira na primeira volta, será verdadeira para sempre: o laço não termina.\n\nErrado:\n    var i = 0\n    enquanto i < 10 {\n        escreva(i)\n    }\n\nCerto:\n    var i = 0\n    enquanto i < 10 {\n        escreva(i)\n        i += 1\n    }";

    "D0006", "recursão sem caso base",
    "A função chama a si mesma em todo caminho, sem nenhum `se` (ou outro desvio) que pare a recursão. Cada chamada faz outra, até a pilha estourar (E3020).\n\nErrado:\n    função fatorial(n: inteiro): inteiro {\n        retorna n * fatorial(n - 1)\n    }\n\nCerto:\n    função fatorial(n: inteiro): inteiro {\n        se n <= 1 { retorna 1 }\n        retorna n * fatorial(n - 1)\n    }";

    "D0007", "método que não usa isto",
    "O método não lê nem muda nenhum campo do objeto e não chama outros métodos dele. Ele não precisa de um objeto: pode ser `estatico` (chamado pela classe) ou uma função fora da classe.\n\nErrado:\n    classe Conversor {\n        paraFahrenheit(c: real): real { retorna c * 9 / 5 + 32 }\n    }\n    var f = novo Conversor().paraFahrenheit(25)\n\nCerto:\n    classe Conversor {\n        estático paraFahrenheit(c: real): real { retorna c * 9 / 5 + 32 }\n    }\n    var f = Conversor.paraFahrenheit(25)\n\nMétodos de classes com herança, interfaces ou mesclas não recebem esta dica, porque podem estar redefinindo um método da mãe.";

    "D0008", "atributo público que poderia ser privado",
    "O campo é público e pode mudar, mas nenhum código fora da classe o usa. Deixá-lo privado garante que só os métodos da classe mudem o estado do objeto (encapsulamento), e você pode trocar a forma de guardar o dado sem quebrar quem usa a classe.\n\nErrado:\n    classe Contador {\n        valor: inteiro = 0\n        incrementar() { isto.valor += 1 }\n        atual(): inteiro { retorna isto.valor }\n    }\n\nCerto:\n    classe Contador {\n        privado valor: inteiro = 0\n        incrementar() { isto.valor += 1 }\n        atual(): inteiro { retorna isto.valor }\n    }\n\nClasses exportadas, com herança ou com filhas não recebem esta dica.";

    "D0009", "variável de uma letra fora de laço",
    "Nomes de uma letra são normais para contadores de laço (i, j, k), mas fora disso não dizem o que a variável guarda. Esta dica vem desligada; o professor liga com #dicas ligar D0009.\n\nErrado:\n    var x = leia.real(\"salário: \")\n\nCerto:\n    var salário = leia.real(\"salário: \")";

    "D0010", "escolha sem padrão em tipo não exaustivo",
    "O `escolha` compara um inteiro, real, texto ou caractere, que podem ter infinitos valores, e não tem `padrao`. Para um valor que nenhum caso cobre, nada acontece, sem aviso.\n\nErrado:\n    escolha opção {\n        caso 1: escreva(\"novo jogo\")\n        caso 2: escreva(\"sair\")\n    }\n\nCerto:\n    escolha opção {\n        caso 1: escreva(\"novo jogo\")\n        caso 2: escreva(\"sair\")\n        padrão: escreva(\"opção inválida\")\n    }\n\nPara enumerações o Gandr confere se todas as variantes têm caso (W0105).";

    "D0011", "classe com muitos métodos estáticos",
    "A classe só tem métodos estáticos e nada de cada objeto (nem campos, nem métodos comuns). Ela funciona como uma caixa de funções; criar objetos dela não serve para nada. Em Gandr, funções soltas num arquivo próprio, importadas com `importar`, fazem o mesmo papel com menos cerimônia.\n\nErrado:\n    classe Util {\n        estático dobro(n: inteiro): inteiro { retorna n * 2 }\n        estático triplo(n: inteiro): inteiro { retorna n * 3 }\n        estático metade(n: inteiro): inteiro { retorna n / 2 }\n    }\n\nCerto (arquivo util.gandr):\n    exportar função dobro(n: inteiro): inteiro { retorna n * 2 }\n    exportar função triplo(n: inteiro): inteiro { retorna n * 3 }\n    exportar função metade(n: inteiro): inteiro { retorna n / 2 }";
}

pub fn titulo_do_codigo(codigo: &str) -> Option<&'static str> {
    CODIGOS
        .iter()
        .find(|e| e.codigo.eq_ignore_ascii_case(codigo))
        .map(|e| e.titulo)
}

pub fn explicacao_longa(codigo: &str) -> Option<&'static str> {
    CODIGOS
        .iter()
        .find(|e| e.codigo.eq_ignore_ascii_case(codigo))
        .map(|e| e.explicacao)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codigos_unicos_e_bem_formados() {
        let mut vistos = std::collections::HashSet::new();
        for e in CODIGOS {
            assert!(vistos.insert(e.codigo), "código repetido: {}", e.codigo);
            assert_eq!(e.codigo.len(), 5);
            assert!(matches!(&e.codigo[..1], "E" | "W" | "D"));
            assert!(!e.titulo.contains('\u{2014}') && !e.explicacao.contains('\u{2014}'));
        }
    }

    /// Códigos que aparecem no código sem estar no catálogo, de propósito.
    const FORA_DO_CATALOGO: &[(&str, &str)] = &[
        (
            "E0000",
            "fim pedido pelo próprio programa (sistema.sair), nunca mostrado",
        ),
        ("E9999", "código inexistente usado nos testes da ajuda"),
        ("W0001", "código inexistente usado nos testes da ajuda"),
    ];

    /// Os códigos escritos como texto (`"E2063"`) num arquivo Rust.
    fn codigos_no_texto(texto: &str) -> Vec<String> {
        let b = texto.as_bytes();
        let mut achados = Vec::new();
        for i in 0..b.len().saturating_sub(6) {
            let c = &b[i..i + 7];
            if c[0] == b'"'
                && matches!(c[1], b'E' | b'W' | b'D')
                && c[2..6].iter().all(u8::is_ascii_digit)
                && c[6] == b'"'
            {
                achados.push(String::from_utf8_lossy(&c[1..6]).into_owned());
            }
        }
        achados
    }

    /// Os códigos dos diagnósticos esperados (`erro[E2063]`) num `.erros`.
    fn codigos_nos_erros(texto: &str) -> Vec<String> {
        texto
            .lines()
            .filter_map(|l| {
                let i = l.find('[')?;
                let f = l[i..].find(']')? + i;
                let dentro = &l[i + 1..f];
                (i > 0
                    && l[..i].chars().all(|c| c.is_ascii_lowercase())
                    && dentro.len() == 5
                    && matches!(&dentro[..1], "E" | "W" | "D"))
                .then(|| dentro.to_string())
            })
            .collect()
    }

    fn arquivos(dir: &std::path::Path, extensao: &str, saida: &mut Vec<std::path::PathBuf>) {
        let Ok(ler) = std::fs::read_dir(dir) else {
            return;
        };
        for e in ler.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    arquivos(&p, extensao, saida);
                }
            } else if p.extension().is_some_and(|x| x == extensao) {
                saida.push(p);
            }
        }
    }

    #[test]
    fn codigos_usados_estao_no_catalogo() {
        let catalogo: std::collections::HashSet<&str> = CODIGOS.iter().map(|e| e.codigo).collect();
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut fontes = Vec::new();
        arquivos(&raiz.join("crates"), "rs", &mut fontes);
        // os módulos da biblioteca escritos em Gandr também lançam erros com código
        arquivos(&raiz.join("crates"), "gandr", &mut fontes);
        let mut erros = Vec::new();
        arquivos(&raiz.join("conformidade"), "erros", &mut erros);
        assert!(fontes.len() > 50 && erros.len() > 50);
        let mut faltando = std::collections::BTreeMap::<String, Vec<String>>::new();
        let mut olhar = |p: &std::path::Path, codigos: Vec<String>| {
            for c in codigos {
                if !catalogo.contains(c.as_str()) && !FORA_DO_CATALOGO.iter().any(|(f, _)| *f == c)
                {
                    let nome = p.strip_prefix(&raiz).unwrap_or(p).display().to_string();
                    faltando.entry(c).or_default().push(nome);
                }
            }
        };
        for p in &fontes {
            if p.ends_with("gandr_diagnosticos/src/catalogo.rs") {
                continue;
            }
            olhar(p, codigos_no_texto(&std::fs::read_to_string(p).unwrap()));
        }
        for p in &erros {
            olhar(p, codigos_nos_erros(&std::fs::read_to_string(p).unwrap()));
        }
        assert!(
            faltando.is_empty(),
            "códigos fora do catálogo: {faltando:?}"
        );
    }
}
