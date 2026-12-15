//! Assinaturas da biblioteca padrão da fase 1.
//!
//! As assinaturas são escritas na própria sintaxe do Gandr e lidas pelo parser
//! da linguagem, então o que está aqui é exatamente o que o aluno escreveria.
//! As letras maiúsculas sozinhas (T, U, K, V) são tipos genéricos. Um parâmetro
//! com `= nulo` é opcional. A implementação de cada função fica no crate
//! `gandr_padrao`; um teste garante que nenhuma assinatura ficou sem
//! implementação.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Receptor {
    Texto,
    Caractere,
    Inteiro,
    Real,
    Vetor,
    Dicionario,
    Tupla,
    Intervalo,
    Conjunto,
}

impl Receptor {
    pub fn nome(self) -> &'static str {
        match self {
            Receptor::Texto => "texto",
            Receptor::Caractere => "caractere",
            Receptor::Inteiro => "inteiro",
            Receptor::Real => "real",
            Receptor::Vetor => "vetor",
            Receptor::Dicionario => "dicionário",
            Receptor::Tupla => "tupla",
            Receptor::Intervalo => "intervalo",
            Receptor::Conjunto => "conjunto",
        }
    }
}

pub struct DefNativa {
    /// Nome canônico, com acentos. Funções de um espaço de nomes usam ponto: `leia.inteiro`.
    pub nome: &'static str,
    /// `(parâmetros): retorno` para funções, ou `: tipo` para constantes.
    pub assinatura: &'static str,
    /// Posição do parâmetro que recebe vários argumentos, se houver.
    pub variadico: Option<usize>,
    pub descricao: &'static str,
}

pub struct DefMetodo {
    pub receptor: Receptor,
    pub nome: &'static str,
    pub assinatura: &'static str,
    pub variadico: Option<usize>,
    pub descricao: &'static str,
}

macro_rules! nativas {
    ($( $nome:literal $(, variadico $v:literal)? => $assin:literal, $desc:literal; )*) => {
        pub static NATIVAS: &[DefNativa] = &[
            $( DefNativa { nome: $nome, assinatura: $assin, variadico: nativas!(@v $($v)?), descricao: $desc }, )*
        ];
    };
    (@v) => { None };
    (@v $v:literal) => { Some($v) };
}

macro_rules! metodos {
    ($( $rec:ident . $nome:literal $(, variadico $v:literal)? => $assin:literal, $desc:literal; )*) => {
        pub static METODOS: &[DefMetodo] = &[
            $( DefMetodo { receptor: Receptor::$rec, nome: $nome, assinatura: $assin, variadico: nativas!(@v $($v)?), descricao: $desc }, )*
        ];
    };
}

/// Espaços de nomes embutidos (`leia.inteiro`, `inteiro.máximo`...).
pub static ESPACOS: &[&str] = &[
    "leia",
    "inteiro",
    "real",
    "aleatório",
    "texto",
    "matemática",
    "tempo",
    "arquivos",
    "sistema",
    "formatos",
    // módulo `testes` (seção 13): `teste.pular`, `afirmar.igual`...
    "testes",
    "teste",
    "afirmar",
];

/// Espaços que só existem depois de `importar` (os outros estão sempre disponíveis).
pub static MODULOS_PADRAO: &[&str] = &[
    "matemática",
    "tempo",
    "arquivos",
    "sistema",
    "formatos",
    "aleatório",
    "testes",
];

nativas! {
    "escreva", variadico 0 => "(valores: qualquer, separador: texto = nulo, fim: texto = nulo): vazio",
        "Mostra os valores separados por espaço e quebra a linha. `fim:` troca a quebra de linha e `separador:` troca o espaço.";
    "leia" => "(mensagem: texto = nulo): texto",
        "Lê uma linha digitada. Se receber uma mensagem, mostra antes de ler.";
    "leia.inteiro" => "(mensagem: texto = nulo): inteiro",
        "Lê um inteiro. Se a pessoa digitar outra coisa, explica e pergunta de novo.";
    "leia.real" => "(mensagem: texto = nulo): real",
        "Lê um real (aceita vírgula ou ponto). Se a pessoa digitar outra coisa, explica e pergunta de novo.";
    "leia.inteiros" => "(mensagem: texto = nulo): inteiro[]",
        "Lê vários inteiros numa linha, separados por espaço.";
    "leia.reais" => "(mensagem: texto = nulo): real[]",
        "Lê vários reais numa linha, separados por espaço.";
    "tamanho" => "(valor: qualquer): inteiro",
        "Quantidade de elementos de um texto, vetor, dicionário, tupla ou intervalo.";
    "texto" => "(valor: qualquer): texto",
        "Representação em texto de qualquer valor, em português: verdadeiro, [1, 2], {\"a\": 1}.";
    "inteiro" => "(valor: qualquer): inteiro",
        "Converte para inteiro: de real, trunca; de texto, falha com E3003 se não for um número; de caractere, devolve o código Unicode.";
    "inteiro.de" => "(valor: texto): inteiro?",
        "Converte um texto em inteiro, ou devolve nulo se o texto não for um número.";
    "inteiro.máximo" => ": inteiro", "Maior inteiro representável: 9223372036854775807.";
    "inteiro.mínimo" => ": inteiro", "Menor inteiro representável: -9223372036854775808.";
    "real" => "(valor: qualquer): real",
        "Converte para real: de inteiro, sem perda até 2^53; de texto, aceita vírgula ou ponto.";
    "real.de" => "(valor: texto): real?",
        "Converte um texto em real, ou devolve nulo se o texto não for um número.";
    "caractere" => "(código: inteiro): caractere",
        "Caractere com o código Unicode dado: caractere(65) é `A`.";
    "formatar" => "(valor: real, casas: inteiro = nulo, largura: inteiro = nulo): texto",
        "Número em texto no formato brasileiro, com vírgula: formatar(3.14159, casas: 2) dá \"3,14\".";
    "máximo", variadico 0 => "(valores: T): T",
        "Maior entre os valores, ou maior elemento de um vetor.";
    "mínimo", variadico 0 => "(valores: T): T",
        "Menor entre os valores, ou menor elemento de um vetor.";
    "somar" => "(valores: T[]): T", "Soma dos elementos de um vetor de números.";
    "absoluto" => "(x: T): T", "Valor absoluto de um número.";
    "arredondar" => "(x: real, casas: inteiro = nulo): real",
        "Arredonda para o número de casas pedido (0 se omitido). Metade vai para longe do zero: 2.5 vira 3.";
    "raiz" => "(x: real): real", "Raiz quadrada. Falha com E3003 para números negativos.";
    "potência" => "(base: real, expoente: real): real", "base elevada ao expoente, como real.";
    "vetor" => "(tamanho: inteiro, valor: T): T[]", "Vetor com `tamanho` cópias de `valor`: vetor(3, 0) dá [0, 0, 0].";
    "intervalo" => "(início: inteiro, fim: inteiro): intervalo", "O mesmo que início..fim (sem incluir o fim).";
    "ordenado" => "(valores: T[]): T[]", "Cópia ordenada do vetor, sem alterar o original.";
    "mapear" => "(valores: T[], f: função(T): U): U[]", "Vetor com f aplicada a cada elemento.";
    "filtrar" => "(valores: T[], f: função(T): lógico): T[]", "Elementos para os quais f devolve verdadeiro.";
    "reduzir" => "(valores: T[], f: função(U, T): U, inicial: U): U",
        "Combina os elementos da esquerda para a direita, começando por `inicial`.";
    "algum" => "(valores: T[], f: função(T): lógico): lógico", "Verdadeiro se f vale para algum elemento.";
    "todos" => "(valores: T[], f: função(T): lógico): lógico", "Verdadeiro se f vale para todos os elementos.";
    "enumerar" => "(valores: T[]): (inteiro, T)[]", "Pares (posição, elemento).";
    "zipar" => "(a: T[], b: U[]): (T, U)[]", "Pares formados pelos elementos de mesma posição.";
    "clonar" => "(valor: T): T", "Cópia profunda: vetores e dicionários dentro dele também são copiados.";
    "mesmo" => "(a: qualquer, b: qualquer): lógico", "Verdadeiro se a e b são o mesmo objeto na memória (não apenas iguais).";
    "refletir" => "(valor: qualquer): qualquer", "Descrição da classe de um objeto (ou da própria classe): nome, campos, métodos e decoradores, num registro Reflexão.";
    "aleatório.inteiro" => "(mínimo: inteiro, máximo: inteiro): inteiro", "Inteiro sorteado entre mínimo e máximo, incluindo os dois.";
    "aleatório.real" => "(): real", "Real sorteado entre 0 (incluído) e 1 (excluído).";
    "aleatório.escolher" => "(valores: T[]): T", "Elemento sorteado do vetor.";
    "aleatório.semente" => "(semente: inteiro): vazio",
        "Fixa a semente do sorteio, para que o programa sorteie sempre a mesma sequência (útil na correção automática).";
    "aleatório.embaralhar" => "(valores: T[]): vazio", "Embaralha o próprio vetor (Fisher-Yates).";
    "conjunto" => "(valores: T[]): conjunto<T>", "Conjunto com os elementos do vetor, sem repetições.";

    "matemática.pi" => ": real", "A razão entre o perímetro e o diâmetro de um círculo: 3.141592653589793.";
    "matemática.e" => ": real", "A base dos logaritmos naturais: 2.718281828459045.";
    "matemática.infinito" => ": real", "Um real maior que qualquer outro.";
    "matemática.raiz" => "(x: real): real", "Raiz quadrada. Falha com E3003 para números negativos.";
    "matemática.potência" => "(base: real, expoente: real): real", "base elevada ao expoente.";
    "matemática.seno" => "(x: real): real", "Seno de x (x em radianos).";
    "matemática.cosseno" => "(x: real): real", "Cosseno de x (x em radianos).";
    "matemática.tangente" => "(x: real): real", "Tangente de x (x em radianos).";
    "matemática.arcoSeno" => "(x: real): real", "Ângulo (em radianos) cujo seno é x.";
    "matemática.arcoCosseno" => "(x: real): real", "Ângulo (em radianos) cujo cosseno é x.";
    "matemática.arcoTangente" => "(x: real): real", "Ângulo (em radianos) cuja tangente é x.";
    "matemática.arcoTangente2" => "(y: real, x: real): real", "Ângulo (em radianos) do ponto (x, y), considerando o quadrante.";
    "matemática.log" => "(x: real): real", "Logaritmo natural (base e).";
    "matemática.log10" => "(x: real): real", "Logaritmo na base 10.";
    "matemática.log2" => "(x: real): real", "Logaritmo na base 2.";
    "matemática.exp" => "(x: real): real", "e elevado a x.";
    "matemática.piso" => "(x: real): inteiro", "Maior inteiro menor ou igual a x.";
    "matemática.teto" => "(x: real): inteiro", "Menor inteiro maior ou igual a x.";
    "matemática.arredondar" => "(x: real, casas: inteiro = nulo): real", "Arredonda para o número de casas (0 se omitido).";
    "matemática.absoluto" => "(x: real): real", "Valor absoluto.";
    "matemática.radianos" => "(graus: real): real", "Converte graus em radianos.";
    "matemática.graus" => "(radianos: real): real", "Converte radianos em graus.";
    "matemática.mdc" => "(a: inteiro, b: inteiro): inteiro", "Máximo divisor comum.";
    "matemática.mmc" => "(a: inteiro, b: inteiro): inteiro", "Mínimo múltiplo comum.";
    "matemática.fatorial" => "(n: inteiro): inteiro", "n! (falha com E3001 se não couber num inteiro).";

    "tempo.agora" => "(): real", "Segundos desde 1/1/1970, com fração.";
    "tempo.milissegundos" => "(): inteiro", "Milissegundos desde que o programa começou (para medir duração).";
    "tempo.dormir" => "(milissegundos: inteiro): vazio", "Espera o tempo pedido antes de continuar.";
    "tempo.data" => "(): texto", "A data de hoje no formato dd/mm/aaaa (horário UTC).";
    "tempo.hora" => "(): texto", "A hora atual no formato hh:mm:ss (horário UTC).";

    "arquivos.ler" => "(caminho: texto): texto", "Todo o conteúdo do arquivo. Falha com ErroDeArquivo se não conseguir ler.";
    "arquivos.linhas" => "(caminho: texto): texto[]", "As linhas do arquivo.";
    "arquivos.escrever" => "(caminho: texto, conteúdo: texto): vazio", "Escreve o conteúdo no arquivo, substituindo o que havia.";
    "arquivos.acrescentar" => "(caminho: texto, conteúdo: texto): vazio", "Acrescenta o conteúdo ao fim do arquivo.";
    "arquivos.existe" => "(caminho: texto): lógico", "Verdadeiro se o arquivo existe.";
    "arquivos.remover" => "(caminho: texto): vazio", "Apaga o arquivo.";

    "sistema.argumentos" => "(): texto[]", "Os argumentos passados ao programa na linha de comando.";
    "sistema.sair" => "(código: inteiro = nulo): vazio", "Termina o programa com o código de saída (0 se omitido).";
    "sistema.variável" => "(nome: texto): texto?", "Valor de uma variável de ambiente, ou nulo.";
    "sistema.plataforma" => "(): texto", "O sistema operacional: linux, macos ou windows.";

    "formatos.json" => "(valor: qualquer): texto", "O valor em JSON (vetores, dicionários, registros e objetos viram listas e objetos JSON).";
    "formatos.moeda" => "(valor: real): texto", "O valor em reais: formatos.moeda(1234.5) dá \"R$ 1.234,50\".";
    "formatos.porcentagem" => "(valor: real, casas: inteiro = nulo): texto", "A fração como porcentagem: formatos.porcentagem(0.256) dá \"25,6%\".";
    "formatos.milhares" => "(valor: inteiro): texto", "O número com ponto separando os milhares: 1.234.567.";

    "regex" => "(fonte: texto, opções: texto = nulo): Regex",
        "Um regex com o padrão escrito em fonte e as opções (i: ignora maiúsculas e minúsculas, m: ^ e $ em cada linha, s: o ponto pega a quebra de linha). regex(\"a+\", \"i\") é o mesmo que o literal r/a+/i.";

    "inteiroGrande" => "(valor: qualquer): inteiroGrande",
        "Converte para inteiroGrande, o inteiro sem limite de tamanho: de inteiro, sem perda; de real e decimal, trunca; de texto, lê os dígitos. O literal 10g já é um inteiroGrande.";
    "longo" => "(valor: qualquer): inteiroGrande",
        "O mesmo que inteiroGrande(valor), com o nome usado na outra linguagem.";
    "decimal" => "(valor: qualquer): decimal",
        "Converte para decimal, o número exato de até 28 dígitos (bom para dinheiro): decimal(\"19.90\"), decimal(5), decimal(0.1). De real, usa o texto mais curto do número, então decimal(0.1) é exatamente 0.1.";

    // Recursos de ensino (seções 12.2, 12.3 e 12.6 da especificação).
    "medir" => "(bloco: função(): T): Medição",
        "Roda o bloco e conta o que ele fez: comparações, trocas, atribuições, acessos, chamadas, alocações, passos e tempo (ms). A forma `medir { ... }` é o mesmo que medir(função() { ... }).";
    "complexidade" => "(f: função(inteiro): T, tamanhos: inteiro[] = nulo): texto",
        "Roda f(n) para cada tamanho (10, 100 e 1000 se omitidos), conta as operações e devolve a ordem de crescimento estimada: O(1), O(log n), O(n), O(n log n), O(n²), O(n³) ou O(2ⁿ).";
    "contarOperações" => "(tamanhos: inteiro[], bloco: função(inteiro): T, tamanho: função(inteiro): inteiro = nulo): vazio",
        "Roda o bloco para cada tamanho e escreve a tabela n x operações, um gráfico de barras e a ordem de crescimento estimada. É o que a instrução `contar operações(n) para n em [...] { ... }` faz.";
    "memória" => "(): vazio",
        "Escreve o estado atual da memória: a pilha de chamadas com as variáveis de cada função, as globais e os objetos do montão.";
    "pausar" => "(): vazio",
        "Ponto de parada: no depurador e no editor a execução para aqui; no terminal, mostra a memória e espera Enter; sem terminal, não faz nada.";
    "ajuda" => "(assunto: qualquer = nulo): vazio",
        "Explica uma palavra-chave, tipo, função, método (\"vetor.ordenar\"), módulo ou classe: ajuda(\"para\"), ajuda(escreva), ajuda(MinhaClasse).";

    // ----- módulo `testes` (seção 13) -----
    "testes.teste" => "(nome: texto, corpo: função(): vazio): vazio",
        "Declara um teste: roda `corpo` e marca o teste como aprovado, ou como falho se uma afirmação falhar ou acontecer um erro. Uma falha não para o programa: o próximo teste roda.";
    "testes.grupo" => "(nome: texto, corpo: função(): vazio): vazio",
        "Reúne testes (e outros grupos) sob um nome. Os ganchos declarados dentro do grupo valem só para os testes dele.";
    "testes.afirmar" => ": qualquer", "As afirmações usadas dentro dos testes: `afirmar.igual(obtido, esperado)`, `afirmar.verdadeiro(x)`...";
    "testes.antesDeTodos" => "(gancho: função(): vazio): vazio", "Roda o gancho uma vez, antes do primeiro teste do grupo.";
    "testes.depoisDeTodos" => "(gancho: função(): vazio): vazio", "Roda o gancho uma vez, depois do último teste do grupo.";
    "testes.antesDeCada" => "(gancho: função(): vazio): vazio", "Roda o gancho antes de cada teste do grupo (e dos grupos de dentro).";
    "testes.depoisDeCada" => "(gancho: função(): vazio): vazio", "Roda o gancho depois de cada teste do grupo, mesmo quando o teste falha.";
    "testes.pularTeste" => "(nome: texto, corpo: função(): vazio): vazio", "O mesmo que `teste.pular`: o teste aparece como pulado e não roda.";
    "testes.apenasTeste" => "(nome: texto, corpo: função(): vazio): vazio", "O mesmo que `teste.apenas`: só os testes marcados assim rodam.";
    "testes.testeParametrizado" => "(nome: texto, casos: qualquer[], corpo: qualquer): vazio", "O mesmo que `teste.parametrizado`: um teste para cada caso.";
    "testes.resumo" => "(): inteiro", "Escreve o resumo dos testes que já rodaram (\"3 testes, 2 passaram, 1 falhou\") e devolve quantos falharam.";
    "teste.pular" => "(nome: texto, corpo: função(): vazio): vazio", "Declara um teste que não roda agora: ele aparece como pulado no resultado.";
    "teste.apenas" => "(nome: texto, corpo: função(): vazio): vazio", "Declara um teste em foco: quando existe algum, só os testes marcados com `teste.apenas` rodam.";
    "teste.parametrizado" => "(nome: texto, casos: qualquer[], corpo: qualquer): vazio",
        "Um teste para cada caso do vetor. Cada caso (uma tupla ou um valor) vira os argumentos de `corpo`: teste.parametrizado(\"soma\", [(1, 2, 3)], função(a, b, c) { ... }).";
    "afirmar.igual" => "(obtido: qualquer, esperado: qualquer, mensagem: texto = nulo): vazio",
        "Falha se os valores forem diferentes. Vetores, dicionários e objetos são comparados por dentro, e a falha diz onde está a diferença.";
    "afirmar.diferente" => "(obtido: qualquer, esperado: qualquer, mensagem: texto = nulo): vazio", "Falha se os valores forem iguais.";
    "afirmar.verdadeiro" => "(valor: lógico, mensagem: texto = nulo): vazio", "Falha se o valor não for verdadeiro.";
    "afirmar.falso" => "(valor: lógico, mensagem: texto = nulo): vazio", "Falha se o valor não for falso.";
    "afirmar.nulo" => "(valor: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor não for nulo.";
    "afirmar.nãoNulo" => "(valor: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor for nulo.";
    "afirmar.aproximado" => "(obtido: real, esperado: real, tolerância: real = nulo, mensagem: texto = nulo): vazio",
        "Falha se a distância entre os números passar da tolerância (0.000001 se omitida). Use para reais, que são aproximados.";
    "afirmar.contém" => "(coleção: qualquer, item: qualquer, mensagem: texto = nulo): vazio",
        "Falha se o texto não contiver o pedaço, ou se o vetor, conjunto ou dicionário (pelas chaves) não contiver o item.";
    "afirmar.tipo" => "(valor: qualquer, tipo: qualquer, mensagem: texto = nulo): vazio",
        "Falha se o valor não for do tipo: um nome como \"inteiro\" ou \"vetor\", ou uma classe (vale também para as filhas).";
    "afirmar.maiorQue" => "(valor: qualquer, limite: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor não for maior que o limite.";
    "afirmar.menorQue" => "(valor: qualquer, limite: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor não for menor que o limite.";
    "afirmar.lança" => "(ação: qualquer, erro: qualquer = nulo, mensagem: texto = nulo): qualquer",
        "Roda a função e falha se ela terminar sem erro, ou com um erro de outra classe que não a pedida. Devolve o erro lançado.";
    "afirmar.erro" => "(mensagem: texto = nulo): vazio", "Marca o teste como falho, com a mensagem.";
    "afirmar.saída" => "(programa: texto, entrada: texto, esperado: texto, mensagem: texto = nulo): vazio",
        "Roda outro programa com a entrada dada e falha se ele não escrever exatamente o esperado (funciona em `gandr testar`).";

}

metodos! {
    Texto."tamanho" => "(): inteiro", "Quantidade de caracteres (acentos combinados contam junto com a letra).";
    Texto."vazio" => "(): lógico", "Verdadeiro se o texto não tem caracteres.";
    Texto."maiúsculo" => "(): texto", "O texto em letras maiúsculas.";
    Texto."minúsculo" => "(): texto", "O texto em letras minúsculas.";
    Texto."aparar" => "(): texto", "O texto sem espaços no começo e no fim.";
    Texto."dividir" => "(separador: texto = nulo): texto[]", "Partes do texto. Sem separador, divide nos espaços.";
    Texto."inclui" => "(parte: texto): lógico", "Verdadeiro se o texto contém a parte.";
    Texto."contém" => "(parte: texto): lógico", "Verdadeiro se o texto contém a parte.";
    Texto."começaCom" => "(prefixo: texto): lógico", "Verdadeiro se o texto começa com o prefixo.";
    Texto."terminaCom" => "(sufixo: texto): lógico", "Verdadeiro se o texto termina com o sufixo.";
    Texto."substituir" => "(antigo: texto, novo_texto: texto): texto", "Troca todas as ocorrências de `antigo` por `novo_texto`.";
    Texto."fatiar" => "(início: inteiro, fim: inteiro = nulo): texto", "Pedaço do texto do início até antes do fim. Posições negativas contam do fim.";
    Texto."caracteres" => "(): caractere[]", "Vetor com os caracteres do texto.";
    Texto."repetir" => "(vezes: inteiro): texto", "O texto repetido.";
    Texto."inverter" => "(): texto", "O texto de trás para frente.";
    Texto."encontrar" => "(parte: texto): inteiro?", "Posição da primeira ocorrência, ou nulo.";
    Texto."contar" => "(parte: texto): inteiro", "Quantas vezes a parte aparece, sem sobreposição.";
    Texto."linhas" => "(): texto[]", "Vetor com as linhas do texto.";
    Texto."éNúmero" => "(): lógico", "Verdadeiro se o texto é um número inteiro ou real.";
    Texto."semAcentos" => "(): texto", "O texto com as letras acentuadas trocadas pelas sem acento.";

    Caractere."éLetra" => "(): lógico", "Verdadeiro para letras, com ou sem acento.";
    Caractere."éDígito" => "(): lógico", "Verdadeiro para 0 a 9.";
    Caractere."éEspaço" => "(): lógico", "Verdadeiro para espaço, tabulação e quebra de linha.";
    Caractere."maiúsculo" => "(): caractere", "A letra maiúscula correspondente.";
    Caractere."minúsculo" => "(): caractere", "A letra minúscula correspondente.";
    Caractere."código" => "(): inteiro", "Código Unicode do caractere.";

    Inteiro."comparar" => "(outro: inteiro): inteiro", "Negativo se for menor que o outro, zero se igual, positivo se maior.";
    Real."comparar" => "(outro: real): inteiro", "Negativo se for menor que o outro, zero se igual, positivo se maior.";
    Texto."comparar" => "(outro: texto): inteiro", "Ordem alfabética: negativo se vem antes do outro, zero se igual, positivo se vem depois.";
    Caractere."comparar" => "(outro: caractere): inteiro", "Negativo se vem antes do outro, zero se igual, positivo se vem depois.";
    Inteiro."éPar" => "(): lógico", "Verdadeiro se o número é par.";
    Inteiro."éÍmpar" => "(): lógico", "Verdadeiro se o número é ímpar.";
    Inteiro."éPrimo" => "(): lógico", "Verdadeiro se o número é primo.";
    Inteiro."absoluto" => "(): inteiro", "Valor absoluto.";
    Inteiro."paraBinário" => "(): texto", "Representação em base 2.";
    Inteiro."paraHexadecimal" => "(): texto", "Representação em base 16.";

    Real."arredondar" => "(casas: inteiro = nulo): real", "Arredonda para o número de casas (0 se omitido).";
    Real."arredondarParaBaixo" => "(): inteiro", "Maior inteiro menor ou igual ao número.";
    Real."arredondarParaCima" => "(): inteiro", "Menor inteiro maior ou igual ao número.";
    Real."truncar" => "(): inteiro", "Parte inteira, descartando a fração.";
    Real."absoluto" => "(): real", "Valor absoluto.";
    Real."formatar" => "(casas: inteiro = nulo): texto", "O número em texto com vírgula decimal.";

    Vetor."tamanho" => "(): inteiro", "Quantidade de elementos.";
    Vetor."vazio" => "(): lógico", "Verdadeiro se o vetor não tem elementos.";
    Vetor."adicionar", variadico 0 => "(itens: T): vazio", "Acrescenta um ou mais elementos ao final.";
    Vetor."inserir" => "(posição: inteiro, item: T): vazio", "Insere o elemento na posição, empurrando os seguintes.";
    Vetor."remover" => "(posição: inteiro): T", "Tira o elemento da posição e o devolve.";
    Vetor."removerÚltimo" => "(): T", "Tira o último elemento e o devolve.";
    Vetor."removerPrimeiro" => "(): T", "Tira o primeiro elemento e o devolve.";
    Vetor."inclui" => "(item: T): lógico", "Verdadeiro se o vetor tem o elemento.";
    Vetor."contém" => "(item: T): lógico", "Verdadeiro se o vetor tem o elemento.";
    Vetor."índice" => "(item: T): inteiro?", "Posição da primeira ocorrência, ou nulo.";
    Vetor."contar" => "(item: T): inteiro", "Quantas vezes o elemento aparece.";
    Vetor."inverter" => "(): T[]", "Cópia do vetor de trás para frente.";
    Vetor."ordenar" => "(comparador: função(T, T): inteiro = nulo): vazio",
        "Ordena o próprio vetor (merge sort, estável, O(n log n)). O comparador devolve negativo, zero ou positivo.";
    Vetor."juntar" => "(separador: texto = nulo): texto", "Os elementos em texto, unidos pelo separador.";
    Vetor."primeiro" => "(): T", "O primeiro elemento.";
    Vetor."último" => "(): T", "O último elemento.";
    Vetor."copiar" => "(): T[]", "Cópia rasa do vetor.";
    Vetor."limpar" => "(): vazio", "Remove todos os elementos.";
    Vetor."fatiar" => "(início: inteiro, fim: inteiro = nulo): T[]", "Pedaço do vetor do início até antes do fim.";
    Vetor."mapear" => "(f: função(T): U): U[]", "Vetor com f aplicada a cada elemento.";
    Vetor."filtrar" => "(f: função(T): lógico): T[]", "Elementos para os quais f devolve verdadeiro.";
    Vetor."reduzir" => "(f: função(U, T): U, inicial: U): U", "Combina os elementos da esquerda para a direita.";
    Vetor."somar" => "(): T", "Soma dos elementos.";
    Vetor."máximo" => "(): T", "Maior elemento.";
    Vetor."mínimo" => "(): T", "Menor elemento.";
    Vetor."média" => "(): real", "Média aritmética dos elementos.";
    Vetor."enumerar" => "(): (inteiro, T)[]", "Pares (posição, elemento).";
    Vetor."algum" => "(f: função(T): lógico): lógico", "Verdadeiro se f vale para algum elemento.";
    Vetor."todos" => "(f: função(T): lógico): lógico", "Verdadeiro se f vale para todos os elementos.";

    Dicionario."tamanho" => "(): inteiro", "Quantidade de pares.";
    Dicionario."vazio" => "(): lógico", "Verdadeiro se o dicionário não tem pares.";
    Dicionario."chaves" => "(): K[]", "As chaves, na ordem em que foram inseridas.";
    Dicionario."valores" => "(): V[]", "Os valores, na ordem em que foram inseridos.";
    Dicionario."itens" => "(): (K, V)[]", "Os pares (chave, valor), na ordem em que foram inseridos.";
    Dicionario."contém" => "(chave: K): lógico", "Verdadeiro se a chave existe.";
    Dicionario."obter" => "(chave: K, se_ausente: V): V", "O valor da chave, ou `se_ausente` se ela não existir.";
    Dicionario."remover" => "(chave: K): lógico", "Remove a chave e diz se ela existia.";
    Dicionario."limpar" => "(): vazio", "Remove todos os pares.";

    Tupla."tamanho" => "(): inteiro", "Quantidade de elementos.";

    Intervalo."paraVetor" => "(): inteiro[]", "Vetor com os números do intervalo.";
    Intervalo."tamanho" => "(): inteiro", "Quantidade de números do intervalo.";

    Conjunto."tamanho" => "(): inteiro", "Quantidade de elementos.";
    Conjunto."vazio" => "(): lógico", "Verdadeiro se o conjunto não tem elementos.";
    Conjunto."adicionar" => "(item: T): vazio", "Acrescenta o elemento (se já existir, nada muda).";
    Conjunto."remover" => "(item: T): lógico", "Tira o elemento e diz se ele estava no conjunto.";
    Conjunto."contém" => "(item: T): lógico", "Verdadeiro se o elemento está no conjunto.";
    Conjunto."união" => "(outro: conjunto<T>): conjunto<T>", "Elementos que estão em um ou no outro.";
    Conjunto."interseção" => "(outro: conjunto<T>): conjunto<T>", "Elementos que estão nos dois.";
    Conjunto."diferença" => "(outro: conjunto<T>): conjunto<T>", "Elementos deste que não estão no outro.";
    Conjunto."diferençaSimétrica" => "(outro: conjunto<T>): conjunto<T>", "Elementos que estão em só um dos dois.";
    Conjunto."éSubconjunto" => "(outro: conjunto<T>): lógico", "Verdadeiro se todos os elementos estão no outro.";
    Conjunto."paraVetor" => "(): T[]", "Vetor com os elementos, na ordem em que entraram.";
    Conjunto."limpar" => "(): vazio", "Remove todos os elementos.";

    Vetor."trocar" => "(i: inteiro, j: inteiro): vazio",
        "Troca os elementos das posições i e j. Conta como uma troca em `medir` (e como 4 acessos e 2 atribuições).";
}

/// Procura uma função nativa pelo nome, ignorando acentos.
pub fn nativa_por_nome(nome: &str) -> Option<usize> {
    let alvo = gandr_diagnosticos::sem_acentos(nome);
    NATIVAS
        .iter()
        .position(|n| gandr_diagnosticos::sem_acentos(n.nome) == alvo)
}

/// Procura um método de um receptor pelo nome, ignorando acentos.
pub fn metodo_por_nome(receptor: Receptor, nome: &str) -> Option<usize> {
    let alvo = gandr_diagnosticos::sem_acentos(nome);
    METODOS
        .iter()
        .position(|m| m.receptor == receptor && gandr_diagnosticos::sem_acentos(m.nome) == alvo)
}

pub fn metodos_de(receptor: Receptor) -> impl Iterator<Item = &'static DefMetodo> {
    METODOS.iter().filter(move |m| m.receptor == receptor)
}
