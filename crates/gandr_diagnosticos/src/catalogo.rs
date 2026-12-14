//! Catálogo de códigos de diagnóstico.
//!
//! Faixas: `E0xxx` léxicos, `E1xxx` sintáticos, `E2xxx` de nomes e tipos,
//! `E3xxx` de execução, `W0xxx` avisos e `D0xxx` dicas pedagógicas.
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
    "Dentro de textos, a barra invertida começa uma sequência especial. As válidas são: \\n (nova linha), \\t (tabulação), \\\\ (barra), \\\" e \\' (aspas), \\` (crase), \\$ (cifrão), \\0 e \\u{código}.\n\nPara escrever caminhos do Windows sem escapes, use texto cru: c\"C:\\pasta\\arquivo\".";

    "E0007", "interpolação mal formada",
    "Dentro de um texto, ${expressão} insere o valor da expressão. A interpolação precisa fechar com } e não pode ser vazia.\n\nErrado:\n    escreva(\"Olá, ${nome\")\n\nCerto:\n    escreva(\"Olá, ${nome}\")";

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
    "`sustar` e `continua` só existem dentro de um laço, e `retorna` só existe dentro de uma função. Fora deles não há para onde sair.";

    "E1007", "diretiva desconhecida",
    "Diretivas começam com # no topo do arquivo. A diretiva disponível é #nível, com os níveis algoritmos1, algoritmos2, poo, estruturas e completo.\n\nExemplo:\n    #nível algoritmos1";

    "E1008", "recurso ainda não implementado",
    "Este recurso faz parte da especificação do Gandr, mas ainda não chegou nesta versão. O roteiro do projeto diz em qual fase ele entra (classes, exceções e módulos estão na fase 2).";

    "E1009", "parâmetros mal declarados",
    "Os parâmetros de uma função precisam ter nomes diferentes, e os que têm valor padrão vêm depois dos que não têm.\n\nErrado:\n    função f(a = 1, b) { }\n\nCerto:\n    função f(b, a = 1) { }";

    "E2001", "operação com tipos que não combinam",
    "Cada operador aceita certos tipos. `+` soma números, junta textos e junta vetores, mas não mistura texto com número. O Gandr não converte valores escondido; a conversão é sempre explícita. A única exceção é inteiro com real, em que o inteiro vira real (1 + 2.5 dá 3.5).\n\nErrado:\n    escreva(\"Total: \" + total)\n\nCerto:\n    escreva(\"Total: ${total}\")\n    escreva(\"Total: \" + texto(total))";

    "E2002", "argumento de tipo incompatível",
    "O valor passado para a função não é do tipo que o parâmetro espera.\n\nErrado:\n    função dobro(x: inteiro): inteiro { retorna x * 2 }\n    escreva(dobro(\"3\"))\n\nCerto:\n    escreva(dobro(3))\n    escreva(dobro(inteiro(\"3\")))";

    "E2003", "tipo incompatível na atribuição",
    "A variável foi declarada com um tipo e recebeu um valor de outro tipo. Um `real` pode ter parte fracionária, e guardá-lo num `inteiro` perderia essa parte, por isso o Gandr não deixa (na outra linguagem isso passa em silêncio).\n\nErrado:\n    var total: inteiro = 7.5\n\nCerto:\n    var total: inteiro = truncar(7.5)\n    var total: real = 7.5";

    "E2004", "retorno de tipo incompatível",
    "A função declara que devolve um tipo, mas o `retorna` entrega outro.\n\nErrado:\n    função metade(x: inteiro): inteiro { retorna x / 2 }   // `/` dá real\n\nCerto:\n    função metade(x: inteiro): inteiro { retorna x \\ 2 }   // divisão inteira\n    função metade(x: inteiro): real { retorna x / 2 }";

    "E2005", "comparação entre tipos diferentes",
    "Comparar valores de tipos que nunca são iguais (como texto e inteiro) sempre dá falso, e quase sempre é engano. Converta um dos lados antes.\n\nErrado:\n    se leia() == 5 { ... }\n\nCerto:\n    se leia.inteiro() == 5 { ... }";

    "E2006", "número de argumentos errado",
    "A chamada passa mais ou menos argumentos do que a função recebe. A mensagem mostra a assinatura da função.";

    "E2007", "argumento nomeado inválido",
    "O nome usado no argumento não é um parâmetro da função, ou o mesmo parâmetro foi passado duas vezes.\n\nExemplo válido:\n    função somar(a: inteiro, b: inteiro = 0): inteiro { retorna a + b }\n    escreva(somar(b: 3, a: 2))";

    "E2008", "isto não é uma função",
    "Só dá para chamar com parênteses o que é função. Verifique se o nome não foi reaproveitado para uma variável.";

    "E2009", "o tipo não tem este método",
    "O método chamado não existe para este tipo de valor. A mensagem sugere o nome mais parecido. Use ajuda no REPL (:métodos texto) para ver a lista completa.";

    "E2010", "condição precisa ser lógica",
    "Condições de `se`, `enquanto`, `fazer`, `repita` e do operador ? : precisam ser `lógico` (verdadeiro ou falso). O Gandr não trata número, texto ou vetor como verdadeiro ou falso, porque cada linguagem faz isso de um jeito e confunde.\n\nErrado:\n    se lista { ... }\n    enquanto n { ... }\n\nCerto:\n    se não lista.vazio() { ... }\n    enquanto n != 0 { ... }";

    "E2011", "e, ou e não exigem valores lógicos",
    "`e`, `ou` e `não` são sempre operadores lógicos. Para operar bits de inteiros use &, |, ^, ~, << e >>.\n\nErrado:\n    var x = 6 e 3\n\nCerto:\n    var x = 6 & 3        // bits: 2\n    var ok = a > 0 e b > 0";

    "E2012", "índice inválido",
    "Vetores e textos são indexados por inteiro, começando em 0. Dicionários são indexados pelo tipo da chave.\n\nErrado:\n    v[1.5]\n    v[\"0\"]\n\nCerto:\n    v[1]";

    "E2013", "tipo desconhecido",
    "O nome usado como tipo não existe. Tipos disponíveis: inteiro, real, lógico, texto, caractere, qualquer, vazio, T[] (vetor), dicionário<K, V>, (A, B) (tupla), T? (opcional) e função(A): R.";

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
    "Cada `caso` de um `escolha` compara com um valor fixo: um número, um texto, um caractere, um lógico ou um intervalo de números como 1..=5. Para condições mais gerais, use `se`/`senão se`.\n\nErrado:\n    escolha nota {\n        caso media: escreva(\"na média\")\n    }\n\nCerto:\n    se nota == media { escreva(\"na média\") }";

    "E2022", "função não devolve valor",
    "A função tem retorno `vazio`, então o resultado dela não pode ser usado como valor.\n\nErrado:\n    var x = escreva(\"oi\")";

    "E2050", "recurso acima do nível da disciplina",
    "O arquivo declara um nível (#nível) e usa um recurso que só é visto numa disciplina mais adiante. O recurso existe no Gandr; ele só está travado neste nível para que a turma siga a ordem do curso.\n\nNíveis: algoritmos1 (variáveis, se, laços, vetores, funções simples), algoritmos2 (matrizes, dicionários, tuplas, recursão, funções como valores), poo, estruturas e completo.";

    "E2101", "nome não definido",
    "O nome não foi declarado antes de ser usado, ou foi declarado num bloco que já fechou. Confira a grafia: o Gandr diferencia `media` de `média` e sugere o nome mais parecido.";

    "E2102", "nome já declarado",
    "Já existe uma variável, constante ou função com este nome neste mesmo bloco. Escolha outro nome ou remova a declaração repetida (para mudar o valor, use só `nome = valor`, sem `var`).";

    "E3001", "estouro de inteiro",
    "O resultado não cabe num `inteiro` de 64 bits (o maior é 9223372036854775807). Em vez de dar um número errado em silêncio, o Gandr para e avisa. Fatoriais passam do limite a partir de 21!.\n\nPara números maiores, use `real` (aproximado).";

    "E3002", "divisão por zero",
    "Não existe divisão por zero. Verifique o divisor antes de dividir:\n\n    se n != 0 { escreva(soma / n) }";

    "E3003", "conversão inválida",
    "O texto não representa um valor do tipo pedido. Por exemplo, inteiro(\"12a\") não é um inteiro.\n\nPara ler do teclado com nova tentativa automática, use leia.inteiro() ou leia.real().";

    "E3004", "expoente negativo em potência de inteiros",
    "2 ** -1 é 0.5, que não é inteiro. Use um real na base: 2.0 ** -1.";

    "E3005", "variável sem valor",
    "A variável foi declarada sem valor inicial e lida antes de receber um. Dê um valor na declaração (var x = 0) ou atribua antes de usar.";

    "E3006", "passo zero",
    "Um laço `para` com passo 0 nunca terminaria. Use um passo positivo para contar para cima ou negativo para contar para baixo.";

    "E3007", "índice fora dos limites",
    "Vetores e textos começam no índice 0 e vão até tamanho - 1. Um vetor de 3 elementos tem os índices 0, 1 e 2.\n\nErrado:\n    para i de 0 até v.tamanho() { escreva(v[i]) }\n\nCerto:\n    para i de 0 até v.tamanho() - 1 { escreva(v[i]) }\n    para cada x em v { escreva(x) }";

    "E3008", "chave inexistente",
    "O dicionário não tem esta chave. Teste antes com `contém` ou use obter(chave, padrão).\n\n    se d.contém(\"ana\") { escreva(d[\"ana\"]) }\n    escreva(d.obter(\"ana\", 0))";

    "E3009", "coleção vazia",
    "A operação precisa de pelo menos um elemento (por exemplo, remover o último, achar o máximo). Teste com vazio() antes.";

    "E3010", "valor nulo",
    "O operador ! (desembrulhar) foi aplicado a um opcional que estava nulo. Use ?? para dar um valor padrão:\n\n    escreva(x ?? 0)";

    "E3011", "tipo errado durante a execução",
    "Um valor do tipo `qualquer` (ou de um parâmetro sem tipo declarado) chegou com um tipo que a operação não aceita. Declarar os tipos dos parâmetros faz o verificador achar este erro antes de rodar.";

    "E3012", "operação matemática inválida",
    "A operação não tem resultado para esses valores, como raiz de número negativo ou sorteio entre um mínimo maior que o máximo. A mensagem diz qual valor causou o problema.";

    "E3020", "estouro de pilha",
    "Chamadas demais, uma dentro da outra, quase sempre por recursão sem caso base (ou com caso base que nunca é alcançado). Confira se a função para em algum momento e se cada chamada se aproxima do caso base.\n\n    função fatorial(n: inteiro): inteiro {\n        se n <= 1 { retorna 1 }          // caso base\n        retorna n * fatorial(n - 1)      // aproxima do caso base\n    }";

    "E3021", "limite de passos atingido",
    "O programa executou mais instruções do que o limite configurado (usado pelo corretor e pelo editor web). Provavelmente há um laço que nunca termina: confira se a condição muda dentro do laço.";

    "E3030", "a entrada acabou",
    "O programa pediu mais dados com leia() do que foram digitados ou fornecidos no arquivo de entrada.";

    "E3040", "asserção falhou",
    "Uma `asserção` encontrou a condição falsa. Asserções documentam o que o programador tem certeza de que é verdade; quando falham, há um defeito antes deste ponto.";

    "E3099", "erro interno do Gandr",
    "Isto é um defeito do Gandr, não do seu programa. Por favor, relate em github.com/gabrielandre-math/gandr com o código que causou o erro.";

    "W0101", "variável nunca usada",
    "A variável recebe valor mas nunca é lida. Pode ser um resto de código ou um erro de digitação em outro lugar. Se for proposital, comece o nome com _.";

    "W0102", "nome esconde outro",
    "Uma variável num bloco interno tem o mesmo nome de outra de fora. Dentro do bloco, o nome se refere só à de dentro, o que costuma confundir.";

    "W0103", "o laço não executa nenhuma vez",
    "No `para i de A até B`, o passo padrão é 1. Se A é maior que B, o laço não executa. Para contar para baixo, escreva o passo:\n\n    para i de 10 até 1 passo -1 { escreva(i) }";

    "W0104", "código inalcançável",
    "As instruções depois de `retorna`, `sustar` ou `continua` no mesmo bloco nunca executam.";

    "D0001", "comparação exata de reais",
    "Reais são aproximados: 0.1 + 0.2 == 0.3 dá falso. Compare com uma tolerância:\n\n    se absoluto(a - b) < 0.000001 { ... }";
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
}
