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
    // Valores opacos da biblioteca padrão (`gandr_vm::ValorNativo`).
    Regex,
    Correspondencia,
    Arquivo,
    Data,
    Duracao,
    Cronometro,
    Fracao,
    // Módulos dados, imagens e gráfico.
    Tabela,
    Serie,
    Agrupamento,
    Imagem,
    Cor,
    Tartaruga,
    Tela,
    Figura,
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
            Receptor::Regex => "regex",
            Receptor::Correspondencia => "correspondência",
            Receptor::Arquivo => "arquivo",
            Receptor::Data => "data",
            Receptor::Duracao => "duração",
            Receptor::Cronometro => "cronômetro",
            Receptor::Fracao => "fração",
            Receptor::Tabela => "tabela",
            Receptor::Serie => "série",
            Receptor::Agrupamento => "agrupamento",
            Receptor::Imagem => "imagem",
            Receptor::Cor => "cor",
            Receptor::Tartaruga => "tartaruga",
            Receptor::Tela => "tela",
            Receptor::Figura => "figura",
        }
    }

    /// Todos os receptores, na ordem dos códigos usados pela máquina virtual.
    pub const TODOS: [Receptor; 24] = [
        Receptor::Texto,
        Receptor::Caractere,
        Receptor::Inteiro,
        Receptor::Real,
        Receptor::Vetor,
        Receptor::Dicionario,
        Receptor::Tupla,
        Receptor::Intervalo,
        Receptor::Conjunto,
        Receptor::Regex,
        Receptor::Correspondencia,
        Receptor::Arquivo,
        Receptor::Data,
        Receptor::Duracao,
        Receptor::Cronometro,
        Receptor::Fracao,
        Receptor::Tabela,
        Receptor::Serie,
        Receptor::Agrupamento,
        Receptor::Imagem,
        Receptor::Cor,
        Receptor::Tartaruga,
        Receptor::Tela,
        Receptor::Figura,
    ];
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
    "dados",
    "imagens",
    "gráfico",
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
    "dados",
    "imagens",
    "gráfico",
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
        "Quantidade de elementos de um texto, vetor, dicionário, conjunto, tupla ou intervalo. Num texto, conta grafemas (o que a pessoa vê como uma letra): tamanho(\"👍🏽\") é 1.";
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
        "Maior entre os valores, ou maior elemento de um vetor. Com `chave:`, compara pelo resultado da função: máximo(nomes, chave: n => n.tamanho()).";
    "mínimo", variadico 0 => "(valores: T): T",
        "Menor entre os valores, ou menor elemento de um vetor. Com `chave:`, compara pelo resultado da função: mínimo(nomes, chave: n => n.tamanho()).";
    "somar" => "(valores: T[]): T", "Soma dos elementos de um vetor de números.";
    "absoluto" => "(x: T): T", "Valor absoluto de um número.";
    "arredondar" => "(x: real, casas: inteiro = nulo): real",
        "Arredonda para o número de casas pedido (0 se omitido). Metade vai para longe do zero: 2.5 vira 3.";
    "raiz" => "(x: real): real", "Raiz quadrada. Falha com E3003 para números negativos.";
    "potência" => "(base: real, expoente: real): real", "base elevada ao expoente, como real.";
    "vetor" => "(tamanho: inteiro, valor: T): T[]", "Vetor com `tamanho` cópias de `valor`: vetor(3, 0) dá [0, 0, 0].";
    "intervalo" => "(início: inteiro, fim: inteiro): intervalo", "O mesmo que início..fim (sem incluir o fim).";
    "ordenado" => "(valores: T[], chave: função(T): U = nulo): T[]",
        "Cópia ordenada do vetor, sem alterar o original. Com `chave:`, ordena pelo resultado da função (estável).";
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
    "lógico" => "(valor: qualquer): lógico",
        "Converte para lógico: de inteiro, zero é falso; de texto, aceita \"verdadeiro\", \"falso\", \"sim\" e \"não\".";
    "tupla" => "(valores: T[] = nulo): qualquer", "Tupla com os elementos do vetor: tupla([1, 2]) dá (1, 2).";
    "dicionário" => "(pares: (K, V)[] = nulo): dicionário<K, V>",
        "Dicionário com os pares (chave, valor) do vetor, ou vazio: dicionário([(\"a\", 1)]).";
    "ordenar" => "(valores: T[], comparador: função(T, T): inteiro = nulo): T[]",
        "Ordena o próprio vetor (merge sort, estável) e o devolve. O comparador devolve negativo, zero ou positivo.";
    "encontrar" => "(valores: T[], f: função(T): lógico): T?", "O primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    "encontrarÍndice" => "(valores: T[], f: função(T): lógico): inteiro?", "A posição do primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    "encontrarÚltimo" => "(valores: T[], f: função(T): lógico): T?", "O último elemento para o qual f devolve verdadeiro, ou nulo.";
    "encontrarÚltimoÍndice" => "(valores: T[], f: função(T): lógico): inteiro?", "A posição do último elemento para o qual f devolve verdadeiro, ou nulo.";
    "paraCada" => "(valores: T[], f: função(T): U): vazio", "Chama f com cada elemento, em ordem.";
    "inverter" => "(valores: T): T", "Cópia de trás para frente de um vetor, texto (por grafemas) ou tupla.";
    "filtrarPor" => "(valores: T[], f: função(T): lógico): T[]", "O mesmo que filtrar (nome da outra linguagem).";
    "incluído" => "(valores: T[], item: T): lógico", "Verdadeiro se o vetor tem o elemento (nome da outra linguagem).";
    "primeiroEmCondição" => "(valores: T[], f: função(T): lógico): T?", "O mesmo que encontrar (nome da outra linguagem).";
    "todosEmCondição" => "(valores: T[], f: função(T): lógico): lógico", "O mesmo que todos (nome da outra linguagem).";
    "aleatórioEntre" => "(mínimo: inteiro, máximo: inteiro): inteiro",
        "Inteiro sorteado entre mínimo e máximo, incluindo os dois (nome da outra linguagem para aleatório.inteiro).";
    "longo" => "(valor: qualquer): inteiro", "O mesmo que inteiro (nome da outra linguagem).";
    "número" => "(valor: qualquer): real", "O mesmo que real (nome da outra linguagem).";
    "regex" => "(expressão: texto, opções: texto = nulo): qualquer",
        "Expressão regular. Opções: i (ignora maiúsculas), m (^ e $ em cada linha), s (o ponto pega quebra de linha). Aceita classes [a-z], \\d \\w \\s \\b, quantificadores gulosos e preguiçosos (*?), grupos (...), grupos nomeados (?<nome>...) e alternativas a|b. regex(\"a+\", \"i\") é o mesmo valor que o literal r/a+/i.";
    "aleatório.amostra" => "(valores: T[], quantidade: inteiro): T[]", "Sorteia `quantidade` elementos diferentes do vetor (sem repetir posições).";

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
    "matemática.combinação" => "(n: inteiro, k: inteiro): inteiro", "Quantas escolhas de k entre n, sem importar a ordem: C(n, k).";
    "matemática.arranjo" => "(n: inteiro, k: inteiro): inteiro", "Quantas filas de k entre n, importando a ordem: A(n, k).";
    "matemática.permutação" => "(n: inteiro): inteiro", "Quantas ordens possíveis para n elementos: n!.";
    "matemática.combinações" => "(valores: T[], k: inteiro): T[][]", "Todas as combinações de k elementos do vetor, em ordem.";
    "matemática.permutações" => "(valores: T[]): T[][]", "Todas as ordens dos elementos do vetor (até 9 elementos).";
    "matemática.fibonacci" => "(n: inteiro): inteiro", "O n-ésimo número de Fibonacci (fibonacci(0) é 0, fibonacci(1) é 1).";
    "matemática.éPrimo" => "(n: inteiro): lógico", "Verdadeiro se n é primo.";
    "matemática.primos" => "(limite: inteiro): inteiro[]", "Os primos até o número, pelo crivo de Eratóstenes.";
    "matemática.bhaskara" => "(a: real, b: real, c: real): real[]", "As raízes reais de ax² + bx + c = 0, em ordem crescente (vazio se não houver).";
    "matemática.hipotenusa" => "(a: real, b: real): real", "A hipotenusa do triângulo retângulo de catetos a e b.";
    "matemática.distância" => "(p: T[], q: U[]): real", "Distância entre dois pontos dados por coordenadas: distância([0, 0], [3, 4]) dá 5.";
    "matemática.pontoMédio" => "(p: T[], q: U[]): real[]", "O ponto no meio do segmento pq.";
    "matemática.inclinação" => "(p: T[], q: U[]): real", "A inclinação (coeficiente angular) da reta que passa por p e q.";
    "matemática.áreaPolígono" => "(vértices: T[][]): real", "Área do polígono pelos vértices em ordem (fórmula do cadarço).";
    "matemática.produtoEscalar" => "(u: T[], v: U[]): real", "Produto escalar de dois vetores.";
    "matemática.produtoVetorial" => "(u: T[], v: U[]): real[]", "Produto vetorial de dois vetores de 3 coordenadas.";
    "matemática.norma" => "(v: T[]): real", "O comprimento do vetor.";
    "matemática.normalizar" => "(v: T[]): real[]", "O vetor com a mesma direção e comprimento 1.";
    "matemática.somarVetores" => "(u: T[], v: U[]): real[]", "Soma coordenada a coordenada.";
    "matemática.subtrairVetores" => "(u: T[], v: U[]): real[]", "Diferença coordenada a coordenada.";
    "matemática.multiplicarVetor" => "(v: T[], k: real): real[]", "O vetor multiplicado pelo número k.";
    "matemática.ânguloEntre" => "(u: T[], v: U[]): real", "O ângulo entre dois vetores, em radianos.";
    "matemática.identidade" => "(n: inteiro): real[][]", "A matriz identidade n x n.";
    "matemática.transposta" => "(m: T[][]): real[][]", "A matriz com linhas e colunas trocadas.";
    "matemática.somarMatrizes" => "(a: T[][], b: U[][]): real[][]", "Soma de duas matrizes do mesmo tamanho.";
    "matemática.multiplicarMatrizes" => "(a: T[][], b: U[][]): real[][]", "Produto de matrizes (colunas de a = linhas de b).";
    "matemática.determinante" => "(m: T[][]): real", "Determinante de uma matriz quadrada (eliminação de Gauss).";
    "matemática.inversa" => "(m: T[][]): real[][]", "A matriz inversa (falha se o determinante for zero).";
    "matemática.fração" => "(numerador: qualquer, denominador: inteiro = nulo): qualquer",
        "Fração exata, sempre simplificada: fração(6, 8) é 3/4. Também aceita um real (fração(0.75)) ou um texto (fração(\"3/4\")).";

    "tempo.agora" => "(): real", "Segundos desde 1/1/1970, com fração.";
    "tempo.milissegundos" => "(): inteiro", "Milissegundos desde que o programa começou (para medir duração).";
    "tempo.dormir" => "(milissegundos: inteiro): vazio", "Espera o tempo pedido antes de continuar.";
    "tempo.data" => "(): texto", "A data de hoje no formato dd/mm/aaaa (horário UTC).";
    "tempo.hora" => "(): texto", "A hora atual no formato hh:mm:ss (horário UTC).";
    "tempo.dataHora" => "(fuso: qualquer = nulo): qualquer",
        "A data e a hora de agora, no fuso pedido (Brasília, UTC-3, se omitido). O fuso pode ser horas (-4), um texto (\"UTC+1\") ou uma capital (\"Manaus\").";
    "tempo.criarData" => "(ano: inteiro, mês: inteiro, dia: inteiro, hora: inteiro = nulo, minuto: inteiro = nulo, segundo: inteiro = nulo, fuso: qualquer = nulo): qualquer",
        "Uma data do calendário (horário de Brasília se o fuso for omitido). Falha com E3012 para datas que não existem, como 30/02.";
    "tempo.lerData" => "(texto_data: texto, fuso: qualquer = nulo): qualquer",
        "Lê uma data escrita como \"15/12/2026\", \"15/12/2026 14:30\" ou \"2026-12-15T14:30:00-03:00\".";
    "tempo.duração" => "(dias: real = nulo, horas: real = nulo, minutos: real = nulo, segundos: real = nulo, milissegundos: real = nulo): qualquer",
        "Uma duração: tempo.duração(horas: 1, minutos: 30). Some a uma data com data.somar(d).";
    "tempo.cronômetro" => "(): qualquer", "Um cronômetro já rodando; use parar(), continuar(), zerar() e decorrido().";
    "tempo.fusos" => "(): texto[]", "Os nomes de fuso horário conhecidos (capitais brasileiras e UTC).";
    "tempo.nomeDoMês" => "(mês: inteiro): texto", "O nome do mês em português: 1 é janeiro.";
    "tempo.nomeDoDia" => "(dia: inteiro): texto", "O nome do dia da semana: 0 é domingo, 6 é sábado.";
    "tempo.meses" => "(): texto[]", "Os nomes dos meses, de janeiro a dezembro.";
    "tempo.diasDaSemana" => "(): texto[]", "Os nomes dos dias da semana, de domingo a sábado.";
    "tempo.éBissexto" => "(ano: inteiro): lógico", "Verdadeiro se o ano tem 29 de fevereiro.";
    "tempo.diasNoMês" => "(ano: inteiro, mês: inteiro): inteiro", "Quantos dias tem o mês naquele ano.";

    "arquivos.ler" => "(caminho: texto): texto", "Todo o conteúdo do arquivo. Falha com ErroDeArquivo se não conseguir ler.";
    "arquivos.linhas" => "(caminho: texto): texto[]", "As linhas do arquivo.";
    "arquivos.escrever" => "(caminho: texto, conteúdo: texto): vazio", "Escreve o conteúdo no arquivo, substituindo o que havia.";
    "arquivos.acrescentar" => "(caminho: texto, conteúdo: texto): vazio", "Acrescenta o conteúdo ao fim do arquivo.";
    "arquivos.existe" => "(caminho: texto): lógico", "Verdadeiro se o arquivo existe.";
    "arquivos.remover" => "(caminho: texto): vazio", "Apaga o arquivo.";
    "arquivos.apagar" => "(caminho: texto): vazio", "Apaga o arquivo ou a pasta vazia.";
    "arquivos.listar" => "(pasta: texto = nulo): texto[]", "Os nomes dentro da pasta (a atual se omitida), em ordem alfabética.";
    "arquivos.abrir" => "(caminho: texto, modo: texto = nulo): qualquer",
        "Abre o arquivo para ler (\"l\", o padrão), escrever do zero (\"e\") ou acrescentar (\"a\"). Use com `tendo arquivos.abrir(c) como arq { ... }` para fechar sozinho.";
    "arquivos.caminho", variadico 0 => "(partes: qualquer): texto", "Junta as partes de um caminho com a barra do sistema: arquivos.caminho(\"dados\", \"notas.csv\").";
    "arquivos.nome" => "(caminho: texto): texto", "O nome do arquivo, sem as pastas: \"notas.csv\".";
    "arquivos.extensão" => "(caminho: texto): texto", "A extensão, sem o ponto: \"csv\" (vazio se não houver).";
    "arquivos.semExtensão" => "(caminho: texto): texto", "O nome do arquivo sem a extensão: \"notas\".";
    "arquivos.pasta" => "(caminho: texto): texto", "A pasta onde o arquivo está.";
    "arquivos.absoluto" => "(caminho: texto): texto", "O caminho completo, a partir da raiz.";
    "arquivos.éPasta" => "(caminho: texto): lógico", "Verdadeiro se o caminho é uma pasta.";
    "arquivos.éArquivo" => "(caminho: texto): lógico", "Verdadeiro se o caminho é um arquivo comum.";
    "arquivos.criarPasta" => "(caminho: texto): vazio", "Cria a pasta (e as que faltarem no caminho).";
    "arquivos.tamanho" => "(caminho: texto): inteiro", "Tamanho do arquivo em bytes.";
    "arquivos.copiar" => "(origem: texto, destino: texto): vazio", "Copia o arquivo.";
    "arquivos.mover" => "(origem: texto, destino: texto): vazio", "Move ou renomeia o arquivo.";
    "arquivos.pastaAtual" => "(): texto", "A pasta de onde o programa foi executado.";

    "sistema.argumentos" => "(): texto[]", "Os argumentos passados ao programa na linha de comando.";
    "sistema.sair" => "(código: inteiro = nulo): vazio", "Termina o programa com o código de saída (0 se omitido).";
    "sistema.variável" => "(nome: texto): texto?", "Valor de uma variável de ambiente, ou nulo.";
    "sistema.plataforma" => "(): texto", "O sistema operacional: linux, macos ou windows.";
    "sistema.executar" => "(comando: texto, argumentos: texto[] = nulo): dicionário<texto, qualquer>",
        "Roda outro programa e espera ele terminar. Devolve {\"código\": ..., \"saída\": ..., \"erro\": ...}. Falha com E3073 se o programa não existir.";
    "sistema.escreverErro", variadico 0 => "(valores: qualquer): vazio", "Escreve na saída de erro (stderr), não na saída normal.";
    "sistema.arquitetura" => "(): texto", "A arquitetura do processador: x86_64, aarch64...";
    "sistema.argumentosNomeados" => "(): dicionário<texto, texto>",
        "Os argumentos no formato --nome=valor, --nome valor ou --opção (que vale \"verdadeiro\").";
    "sistema.argumento" => "(nome: texto, se_ausente: texto = nulo): texto?", "O valor do argumento --nome, ou `se_ausente` (nulo se omitido).";
    "sistema.variáveis" => "(): dicionário<texto, texto>", "Todas as variáveis de ambiente, em ordem alfabética.";

    "formatos.json" => "(valor: qualquer, recuo: inteiro = nulo): texto", "O valor em JSON (vetores, dicionários, registros e objetos viram listas e objetos JSON). Com `recuo`, uma entrada por linha.";
    "formatos.moeda" => "(valor: real): texto", "O valor em reais: formatos.moeda(1234.5) dá \"R$ 1.234,50\".";
    "formatos.porcentagem" => "(valor: real, casas: inteiro = nulo): texto", "A fração como porcentagem: formatos.porcentagem(0.256) dá \"25,6%\".";
    "formatos.milhares" => "(valor: inteiro): texto", "O número com ponto separando os milhares: 1.234.567.";
    "formatos.lerJson" => "(texto_json: texto): qualquer",
        "Lê JSON: objetos viram dicionários, listas viram vetores. Falha com E3072 (e a linha) se o texto estiver mal formatado.";
    "formatos.csv" => "(linhas: qualquer, separador: texto = nulo): texto",
        "Texto CSV a partir de um vetor de vetores, ou de dicionários (as chaves viram o cabeçalho). Células com vírgula ou aspas ficam entre aspas.";
    "formatos.lerCsv" => "(texto_csv: texto, separador: texto = nulo, cabeçalho: lógico = nulo, números: lógico = nulo): qualquer",
        "Lê CSV: um vetor de linhas (vetores de textos). Com `cabeçalho: verdadeiro`, cada linha vira um dicionário; com `números: verdadeiro`, células numéricas viram números.";
    "formatos.yaml" => "(valor: qualquer): texto", "O valor em YAML.";
    "formatos.lerYaml" => "(texto_yaml: texto): qualquer",
        "Lê YAML simples: dicionários e listas por recuo, valores em linha [a, b] e {a: 1}, textos com ou sem aspas, comentários #.";
    "formatos.toml" => "(valor: qualquer): texto", "O dicionário em TOML (dicionários dentro viram [tabelas]).";
    "formatos.lerToml" => "(texto_toml: texto): qualquer", "Lê TOML: chaves, [tabelas], [[listas de tabelas]], textos, números, lógicos, listas e tabelas em linha.";

    // ----- dados: tabela de dados no estilo pandas -----
    "dados.tabela" => "(origem: qualquer = nulo, colunas: texto[] = nulo): qualquer",
        "Tabela de dados com colunas tipadas. A origem é um dicionário de colunas ({\"nome\": [\"Ana\", \"Bia\"], \"nota\": [8.5, 7]}), um vetor de registros (dicionários, registros ou objetos) ou um vetor de linhas (vetores) com `colunas`. Sem origem, uma tabela vazia.";
    "dados.série" => "(valores: qualquer, nome: texto = nulo): qualquer",
        "Uma série: uma coluna solta, com nome e tipo, e as estatísticas soma, média, mediana, mínimo, máximo e desvioPadrão.";
    "dados.lerCsv" => "(caminho: texto, separador: texto = nulo): qualquer",
        "Lê um arquivo CSV com cabeçalho e devolve a tabela. Números viram inteiros ou reais, verdadeiro e falso viram lógicos e células vazias ficam ausentes (nulo).";
    "dados.deCsv" => "(texto_csv: texto, separador: texto = nulo): qualquer",
        "Como dados.lerCsv, a partir do texto CSV.";
    "dados.lerJson" => "(caminho: texto): qualquer",
        "Lê um arquivo JSON com uma lista de objetos (uma linha cada) ou um objeto de colunas e devolve a tabela.";
    "dados.deJson" => "(texto_json: texto): qualquer",
        "Como dados.lerJson, a partir do texto JSON.";
    "dados.concatenar" => "(tabelas: qualquer[]): qualquer",
        "Uma tabela com as linhas de todas, uma embaixo da outra. Colunas que faltam numa delas ficam ausentes.";

    // ----- imagens: pixels, Netpbm e PNG -----
    "imagens.Imagem" => "(largura: inteiro, altura: inteiro, cor: qualquer = nulo): qualquer",
        "Imagem nova, toda da cor dada (preto se omitida). A cor é um nome (\"azul\"), um texto \"#rrggbb\", uma tupla (r, g, b) ou (r, g, b, a), um inteiro de 0 a 255 (cinza) ou uma cor de imagens.cor.";
    "imagens.ler" => "(caminho: texto): qualquer",
        "Lê uma imagem PNG ou Netpbm (PBM, PGM, PPM, em texto ou binário), reconhecida pelo conteúdo. Arquivo inválido dá E3086.";
    "imagens.deTexto" => "(texto_netpbm: texto): qualquer",
        "A imagem descrita num texto Netpbm (P1, P2 ou P3): imagens.deTexto(\"P1 2 1 1 0\") é uma imagem 2x1 preta e branca.";
    "imagens.deMatriz" => "(matriz: qualquer[]): qualquer",
        "Imagem a partir de uma matriz (vetor de linhas). Cada elemento é um tom de cinza (0 a 255) ou uma cor.";
    "imagens.cor" => "(r: qualquer, g: inteiro = nulo, b: inteiro = nulo, a: inteiro = nulo): qualquer",
        "Uma cor: imagens.cor(255, 128, 0), imagens.cor(255, 0, 0, 128) com transparência, imagens.cor(\"laranja\") ou imagens.cor(\"#ff8000\").";
    "imagens.cores" => "(): texto[]", "Os nomes de cores conhecidos (preto, branco, vermelho, verde, azul, amarelo, laranja, roxo...).";
    "imagens.núcleo" => "(nome: texto): real[][]",
        "Um núcleo de convolução pronto: \"desfoque\", \"gaussiano\", \"nitidez\", \"bordas\", \"sobelX\", \"sobelY\" ou \"relevo\".";

    // ----- gráfico: tartaruga, desenho 2D e gráficos de dados -----
    "gráfico.Tartaruga" => "(largura: inteiro = nulo, altura: inteiro = nulo): qualquer",
        "Uma tartaruga no meio de uma tela (400 x 400 se omitida), virada para a direita e com a caneta abaixada. Ela anda com frente(passos), vira com esquerda(graus) e direita(graus) e desenha por onde passa.";
    "gráfico.Tela" => "(largura: inteiro = nulo, altura: inteiro = nulo, fundo: qualquer = nulo): qualquer",
        "Uma tela de desenho (400 x 300 se omitida) com origem no canto de cima à esquerda e y crescendo para baixo: linha, retângulo, círculo, elipse, polígono e texto.";
    "gráfico.barras" => "(rótulos: qualquer, valores: qualquer = nulo): qualquer",
        "Gráfico de barras: gráfico.barras([\"jan\", \"fev\"], [10, 12]) ou gráfico.barras({\"jan\": 10, \"fev\": 12}). Mais séries com série(nome, valores).";
    "gráfico.linhas" => "(x: qualquer, y: qualquer = nulo): qualquer",
        "Gráfico de linhas: gráfico.linhas([1, 2, 3], [2, 4, 3]), ou só os valores (x vira 0, 1, 2...). Mais séries com série(nome, y).";
    "gráfico.dispersão" => "(x: qualquer, y: qualquer): qualquer",
        "Gráfico de dispersão (pontos soltos) dos pares (x, y). Mais séries com série(nome, x, y).";
    "gráfico.pizza" => "(rótulos: qualquer, valores: qualquer = nulo): qualquer",
        "Gráfico de pizza: cada fatia é proporcional ao valor, com a porcentagem na legenda.";
    "gráfico.histograma" => "(valores: qualquer, faixas: inteiro = nulo): qualquer",
        "Histograma: conta quantos valores caem em cada faixa (10 se omitido) de mesma largura.";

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
    "coletarCiclos" => "(): inteiro",
        "Roda agora o coletor de ciclos e devolve quantos valores ele liberou: vetores, objetos e dicionários que só seguravam uns aos outros (a.outro = b, b.outro = a) e que nenhuma variável alcança mais. O coletor também roda sozinho de tempos em tempos.";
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
    Texto."tamanho" => "(): inteiro", "Quantidade de grafemas, o que a pessoa vê como uma letra: \"é\" com acento combinado, \"👍🏽\" e \"🇧🇷\" contam 1.";
    Texto."vazio" => "(): lógico", "Verdadeiro se o texto não tem caracteres.";
    Texto."maiúsculo" => "(): texto", "O texto em letras maiúsculas.";
    Texto."minúsculo" => "(): texto", "O texto em letras minúsculas.";
    Texto."aparar" => "(): texto", "O texto sem espaços no começo e no fim.";
    Texto."dividir" => "(separador: qualquer = nulo): texto[]", "Partes do texto. Sem separador, divide nos espaços; com separador vazio, em grafemas; com uma regex, onde ela corresponder.";
    Texto."inclui" => "(parte: texto): lógico", "Verdadeiro se o texto contém a parte.";
    Texto."contém" => "(parte: texto): lógico", "Verdadeiro se o texto contém a parte.";
    Texto."começaCom" => "(prefixo: texto): lógico", "Verdadeiro se o texto começa com o prefixo.";
    Texto."terminaCom" => "(sufixo: texto): lógico", "Verdadeiro se o texto termina com o sufixo.";
    Texto."substituir" => "(antigo: texto, novo_texto: texto): texto", "Troca todas as ocorrências de `antigo` por `novo_texto`.";
    Texto."fatiar" => "(início: inteiro, fim: inteiro = nulo): texto", "Pedaço do texto do início até antes do fim, contando grafemas. Posições negativas contam do fim.";
    Texto."caracteres" => "(): caractere[]", "Vetor com os grafemas do texto (um emoji composto é um elemento só).";
    Texto."repetir" => "(vezes: inteiro): texto", "O texto repetido.";
    Texto."inverter" => "(): texto", "O texto de trás para frente, por grafemas (os acentos e emojis compostos continuam inteiros).";
    Texto."encontrar" => "(parte: texto): inteiro?", "Posição (em grafemas) da primeira ocorrência, ou nulo.";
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
    Vetor."adicionar", variadico 0 => "(itens: T): T[]", "Acrescenta um ou mais elementos ao final e devolve o próprio vetor, para encadear: v.adicionar(1).adicionar(2).";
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
    Dicionario."obter" => "(chave: K, se_ausente: V = nulo): V?", "O valor da chave, ou `se_ausente` se ela não existir (nulo se omitido; com `se_ausente`, o resultado não é opcional).";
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

    Texto."apararInício" => "(): texto", "O texto sem espaços no começo.";
    Texto."apararFim" => "(): texto", "O texto sem espaços no fim.";
    Texto."concatenar", variadico 0 => "(partes: qualquer): texto", "O texto seguido das partes (convertidas em texto).";
    Texto."encontrarÚltimo" => "(parte: texto): inteiro?", "Posição (em grafemas) da última ocorrência, ou nulo.";
    Texto."subtexto" => "(início: inteiro, fim: inteiro = nulo): texto", "O mesmo que fatiar (nome da outra linguagem).";
    Texto."tudoMaiúsculo" => "(): texto", "O mesmo que maiúsculo (nome da outra linguagem).";
    Texto."tudoMinúsculo" => "(): texto", "O mesmo que minúsculo (nome da outra linguagem).";
    Texto."partição" => "(separador: texto): (texto, texto, texto)", "Tupla (antes, separador, depois) na primeira ocorrência; sem ela, (texto, \"\", \"\").";
    Texto."substituirTodos" => "(expressão: qualquer, novo_texto: qualquer): texto",
        "Troca todas as ocorrências. A expressão é um texto ou uma regex; o novo texto aceita $1 e $<nome> com regex, ou uma função que recebe o trecho encontrado.";
    Texto."centralizar" => "(largura: inteiro, preenchimento: texto = nulo): texto", "O texto no meio de uma faixa da largura dada.";
    Texto."preencherEsquerda" => "(largura: inteiro, preenchimento: texto = nulo): texto", "Completa à esquerda até a largura: \"7\".preencherEsquerda(3, \"0\") dá \"007\".";
    Texto."preencherDireita" => "(largura: inteiro, preenchimento: texto = nulo): texto", "Completa à direita até a largura.";
    Texto."éLetra" => "(): lógico", "Verdadeiro se o texto não está vazio e só tem letras.";
    Texto."éDígito" => "(): lógico", "Verdadeiro se o texto não está vazio e só tem dígitos de 0 a 9.";
    Texto."éEspaço" => "(): lógico", "Verdadeiro se o texto não está vazio e só tem espaços.";
    Texto."bytes" => "(): inteiro[]", "Os bytes do texto em UTF-8.";
    Texto."escalares" => "(): caractere[]", "Os escalares Unicode do texto, um por um (um acento combinado é separado da letra).";
    Texto."grafemas" => "(): texto[]", "Os grafemas do texto como textos.";
    Texto."corresponde" => "(expressão: qualquer): lógico", "Verdadeiro se o texto inteiro corresponde ao padrão (texto da regex ou regex).";
    Texto."buscar" => "(expressão: qualquer): qualquer", "A primeira correspondência do padrão (com início, fim e grupos), ou nulo.";
    Texto."buscarTodos" => "(expressão: qualquer): texto[]", "Todos os trechos que correspondem ao padrão.";
    Texto."formatar", variadico 0 => "(valores: qualquer): texto",
        "Preenche o modelo: {} pega o próximo valor, {0} pela posição, {:.2} fixa as casas, {:>8} alinha numa largura.";

    Inteiro."arredondar" => "(casas: inteiro = nulo): inteiro", "O próprio número; com casas negativas, arredonda para dezenas (-1), centenas (-2)...";
    Inteiro."arredondarParaBaixo" => "(): inteiro", "O próprio número (já é inteiro).";
    Inteiro."arredondarParaCima" => "(): inteiro", "O próprio número (já é inteiro).";
    Inteiro."truncar" => "(): inteiro", "O próprio número (já é inteiro).";
    Inteiro."formatar" => "(casas: inteiro = nulo): texto", "O número em texto; com casas, no formato brasileiro com vírgula.";
    Inteiro."raiz" => "(): real", "Raiz quadrada.";
    Inteiro."potência" => "(expoente: inteiro): inteiro", "O número elevado ao expoente (falha se não couber num inteiro).";
    Inteiro."mdc" => "(outro: inteiro): inteiro", "Máximo divisor comum.";
    Inteiro."mmc" => "(outro: inteiro): inteiro", "Mínimo múltiplo comum.";
    Inteiro."éFinito" => "(): lógico", "Sempre verdadeiro para inteiros.";
    Inteiro."éNaN" => "(): lógico", "Sempre falso para inteiros.";
    Inteiro."limitar" => "(mínimo: inteiro, máximo: inteiro): inteiro", "O número trazido para dentro da faixa: 15.limitar(0, 10) dá 10.";
    Real."raiz" => "(): real", "Raiz quadrada.";
    Real."potência" => "(expoente: real): real", "O número elevado ao expoente.";
    Real."éFinito" => "(): lógico", "Falso para infinito e NaN.";
    Real."éNaN" => "(): lógico", "Verdadeiro se o valor não é um número (NaN).";
    Real."limitar" => "(mínimo: real, máximo: real): real", "O número trazido para dentro da faixa.";
    Real."paraBinário" => "(): texto", "Representação em base 2, com a parte fracionária: 2.5 dá \"10.1\".";
    Real."paraHexadecimal" => "(): texto", "Representação em base 16, com a parte fracionária.";

    Vetor."empilhar", variadico 0 => "(itens: T): T[]", "O mesmo que adicionar (nome da outra linguagem).";
    Vetor."concatenar", variadico 0 => "(outros: T[]): T[]", "Novo vetor com este seguido dos outros.";
    Vetor."encaixar", variadico 2 => "(início: inteiro, quantidade: inteiro, novos: T): T[]",
        "Remove `quantidade` elementos a partir de `início`, põe os novos no lugar e devolve os removidos.";
    Vetor."filtrarPor" => "(f: função(T): lógico): T[]", "O mesmo que filtrar (nome da outra linguagem).";
    Vetor."paraTupla" => "(): qualquer", "Tupla com os elementos do vetor.";
    Vetor."ordenarPor" => "(chave: função(T): U): vazio",
        "Ordena o próprio vetor pelo resultado da função (estável): pessoas.ordenarPor(p => p.idade).";
    Vetor."embaralhar" => "(semente: inteiro = nulo): vazio", "Embaralha o próprio vetor; com semente, sempre do mesmo jeito.";
    Vetor."buscaBinária" => "(item: T): inteiro?", "Posição do elemento num vetor já ordenado, em O(log n), ou nulo.";
    Vetor."únicos" => "(): T[]", "Os elementos sem repetição, na ordem em que aparecem.";
    Vetor."agrupar" => "(chave: função(T): K): dicionário<K, T[]>", "Dicionário da chave para os elementos que a têm.";
    Vetor."janelas" => "(tamanho: inteiro): T[][]", "Todos os trechos seguidos de `tamanho` elementos: [1, 2, 3].janelas(2) dá [[1, 2], [2, 3]].";
    Vetor."pedaços" => "(tamanho: inteiro): T[][]", "O vetor cortado em pedaços de `tamanho` (o último pode ser menor).";
    Vetor."zipar" => "(outro: U[]): (T, U)[]", "Pares formados pelos elementos de mesma posição.";
    Vetor."encontrar" => "(f: função(T): lógico): T?", "O primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."encontrarÍndice" => "(f: função(T): lógico): inteiro?", "A posição do primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."encontrarÚltimo" => "(f: função(T): lógico): T?", "O último elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."encontrarÚltimoÍndice" => "(f: função(T): lógico): inteiro?", "A posição do último elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."paraCada" => "(f: função(T): U): vazio", "Chama f com cada elemento, em ordem.";

    Dicionario."mesclar" => "(outro: dicionário<K, V>): dicionário<K, V>", "Novo dicionário com os pares dos dois (os do outro vencem).";
    Dicionario."concatenar" => "(outro: dicionário<K, V>): dicionário<K, V>", "O mesmo que mesclar (nome da outra linguagem).";
    Dicionario."definirSeAusente" => "(chave: K, valor: V): V", "Guarda o valor se a chave não existir e devolve o valor que ficou.";
    Dicionario."contar" => "(valor: V): inteiro", "Quantas chaves têm esse valor.";

    Tupla."paraVetor" => "(): qualquer[]", "Vetor com os elementos da tupla.";
    Tupla."paraTexto" => "(): texto", "A tupla em texto: (1, \"a\").";

    // ----- dados: tabela -----
    Tabela."formato" => "(): (inteiro, inteiro)", "Quantas linhas e quantas colunas: (3, 2).";
    Tabela."forma" => "(): (inteiro, inteiro)", "O mesmo que formato() (nome da outra linguagem).";
    Tabela."tamanho" => "(): inteiro", "Quantas linhas a tabela tem.";
    Tabela."colunas" => "(): texto[]", "Os nomes das colunas, na ordem.";
    Tabela."tipos" => "(): dicionário<texto, texto>", "O tipo de cada coluna: inteiro, real, texto, lógico ou qualquer (misturada).";
    Tabela."info" => "(): texto", "Resumo da tabela: linhas, colunas, tipo de cada coluna e quantos valores não ausentes ela tem.";
    Tabela."cabeça" => "(n: inteiro = nulo): qualquer", "As n primeiras linhas (5 se omitido), numa tabela nova.";
    Tabela."cauda" => "(n: inteiro = nulo): qualquer", "As n últimas linhas (5 se omitido), numa tabela nova.";
    Tabela."coluna" => "(nome: texto): qualquer", "A coluna como série. O mesmo que tabela[\"nome\"].";
    Tabela."obter" => "(nome: texto): qualquer", "O mesmo que coluna(nome) (nome da outra linguagem).";
    Tabela."linha" => "(posição: inteiro): dicionário<texto, qualquer>", "A linha como dicionário coluna: valor. O mesmo que tabela[posição].";
    Tabela."obterLinha" => "(posição: inteiro): dicionário<texto, qualquer>", "O mesmo que linha(posição) (nome da outra linguagem).";
    Tabela."registros" => "(): dicionário<texto, qualquer>[]", "Todas as linhas, cada uma como dicionário.";
    Tabela."paraDicionário" => "(): dicionário<texto, qualquer[]>", "Um dicionário de colunas: nome da coluna para o vetor de valores.";
    Tabela."selecionar" => "(colunas: qualquer): qualquer", "Tabela só com as colunas pedidas (um nome ou um vetor de nomes), na ordem pedida.";
    Tabela."fatiar" => "(início: inteiro, fim: inteiro = nulo): qualquer", "As linhas de início até fim (sem incluir o fim), numa tabela nova.";
    Tabela."filtrar" => "(condição: qualquer): qualquer", "As linhas para as quais a função devolve verdadeiro. A função recebe a linha como dicionário: t.filtrar(l => l[\"nota\"] >= 7).";
    Tabela."ordenar" => "(colunas: qualquer, decrescente: qualquer = nulo): qualquer", "Tabela ordenada por uma coluna ou por várias (vetor de nomes), em ordem estável. `decrescente` é um lógico ou um vetor de lógicos, um por coluna. Ausentes vão para o fim.";
    Tabela."agrupar" => "(colunas: qualquer): qualquer", "Agrupa as linhas pelo valor de uma coluna (ou de várias). Depois use soma(), média(), contagem(), mínimo(), máximo(), mediana() ou agregar(regras).";
    Tabela."juntar" => "(outra: qualquer, chave: qualquer, como: texto = nulo): qualquer", "Junta duas tabelas pelas linhas com o mesmo valor na coluna chave (ou colunas). `como` é \"interna\" (padrão, só as linhas que casam), \"esquerda\" (todas as linhas desta, com ausentes onde a outra não tem par), \"direita\" ou \"externa\" (todas as linhas das duas). Colunas repetidas ganham _x e _y.";
    Tabela."novaColuna" => "(nome: texto, valores: qualquer): qualquer", "Tabela nova com mais uma coluna (ou a coluna trocada). Os valores são um vetor, uma série, um valor só (repetido) ou uma função que recebe a linha: t.novaColuna(\"dobro\", l => l[\"nota\"] * 2).";
    Tabela."removerColunas" => "(colunas: qualquer): qualquer", "Tabela nova sem as colunas pedidas.";
    Tabela."renomear" => "(nomes: dicionário<texto, texto>): qualquer", "Tabela nova com as colunas renomeadas: t.renomear({\"nota\": \"média\"}).";
    Tabela."contarAusentes" => "(): dicionário<texto, inteiro>", "Quantos valores ausentes (nulo) há em cada coluna.";
    Tabela."removerAusentes" => "(colunas: qualquer = nulo): qualquer", "Tabela sem as linhas que têm algum valor ausente (só nas colunas pedidas, se dadas).";
    Tabela."preencherAusentes" => "(valor: qualquer): qualquer", "Tabela com os ausentes trocados pelo valor, ou por coluna com um dicionário: {\"nota\": 0, \"nome\": \"?\"}.";
    Tabela."descrever" => "(): qualquer", "Estatísticas de cada coluna numérica numa tabela: contagem, média, desvio padrão, mínimo, quartis (25%, 50%, 75%) e máximo.";
    Tabela."dinâmica" => "(índice: texto, colunas: texto, valores: texto, agregação: texto = nulo): qualquer", "Tabela dinâmica: uma linha por valor de `índice`, uma coluna por valor de `colunas`, e nas células a agregação (\"soma\" se omitida; também média, contagem, mínimo, máximo, mediana) da coluna `valores`.";
    Tabela."amostra" => "(n: inteiro): qualquer", "n linhas sorteadas, sem repetição (respeita aleatório.semente).";
    Tabela."copiar" => "(): qualquer", "Uma cópia da tabela.";
    Tabela."paraTexto" => "(): texto", "A tabela inteira em texto, com as colunas alinhadas.";
    Tabela."mostrar" => "(): vazio", "Escreve a tabela inteira com as colunas alinhadas (escreva mostra só o começo e o fim de tabelas grandes).";
    Tabela."paraCsv" => "(separador: texto = nulo): texto", "A tabela em CSV, com cabeçalho.";
    Tabela."salvarCsv" => "(caminho: texto, separador: texto = nulo): vazio", "Grava a tabela num arquivo CSV.";
    Tabela."paraJson" => "(): texto", "A tabela em JSON: uma lista de objetos, um por linha.";
    Tabela."salvarJson" => "(caminho: texto): vazio", "Grava a tabela num arquivo JSON.";

    // ----- dados: série -----
    Serie."nome" => "(): texto", "O nome da série (o da coluna).";
    Serie."tipo" => "(): texto", "O tipo dos valores: inteiro, real, texto, lógico ou qualquer.";
    Serie."tamanho" => "(): inteiro", "Quantos valores a série tem (contando os ausentes).";
    Serie."valores" => "(): qualquer[]", "Os valores num vetor.";
    Serie."paraVetor" => "(): qualquer[]", "Os valores num vetor.";
    Serie."obter" => "(posição: inteiro): qualquer", "O valor na posição. O mesmo que série[posição].";
    Serie."contagem" => "(): inteiro", "Quantos valores não ausentes.";
    Serie."soma" => "(): real", "A soma dos valores (ausentes ficam de fora). Inteira se todos forem inteiros.";
    Serie."média" => "(): real", "A média dos valores não ausentes.";
    Serie."mediana" => "(): real", "O valor do meio dos valores ordenados (a média dos dois do meio, se forem pares).";
    Serie."mínimo" => "(): qualquer", "O menor valor.";
    Serie."máximo" => "(): qualquer", "O maior valor.";
    Serie."variância" => "(): real", "A variância amostral (divide por n - 1).";
    Serie."desvioPadrão" => "(): real", "O desvio padrão amostral (raiz da variância).";
    Serie."quantil" => "(q: real): real", "O quantil q, entre 0 e 1, com interpolação linear: quantil(0.5) é a mediana.";
    Serie."únicos" => "(): qualquer[]", "Os valores sem repetição, na ordem em que aparecem.";
    Serie."contarValores" => "(): (qualquer, inteiro)[]", "Pares (valor, quantas vezes ele aparece), do mais frequente para o menos.";
    Serie."contarAusentes" => "(): inteiro", "Quantos valores ausentes (nulo).";
    Serie."removerAusentes" => "(): qualquer", "A série sem os ausentes.";
    Serie."preencherAusentes" => "(valor: qualquer): qualquer", "A série com os ausentes trocados pelo valor.";
    Serie."mapear" => "(f: qualquer): qualquer", "Série nova com a função aplicada a cada valor.";
    Serie."filtrar" => "(condição: qualquer): qualquer", "Série só com os valores para os quais a função devolve verdadeiro.";
    Serie."ordenar" => "(decrescente: lógico = nulo): qualquer", "Série ordenada (ausentes no fim).";
    Serie."cabeça" => "(n: inteiro = nulo): qualquer", "Os n primeiros valores (5 se omitido).";
    Serie."cauda" => "(n: inteiro = nulo): qualquer", "Os n últimos valores (5 se omitido).";
    Serie."descrever" => "(): dicionário<texto, qualquer>", "Contagem, média, desvio padrão, mínimo, quartis e máximo num dicionário.";
    Serie."paraTexto" => "(): texto", "A série em texto, um valor por linha com a posição.";

    // ----- dados: agrupamento -----
    Agrupamento."soma" => "(): qualquer", "Tabela com uma linha por grupo e a soma de cada coluna numérica.";
    Agrupamento."média" => "(): qualquer", "Tabela com uma linha por grupo e a média de cada coluna numérica.";
    Agrupamento."mediana" => "(): qualquer", "Tabela com uma linha por grupo e a mediana de cada coluna numérica.";
    Agrupamento."mínimo" => "(): qualquer", "Tabela com uma linha por grupo e o mínimo de cada coluna.";
    Agrupamento."máximo" => "(): qualquer", "Tabela com uma linha por grupo e o máximo de cada coluna.";
    Agrupamento."contagem" => "(): qualquer", "Tabela com uma linha por grupo e quantas linhas ele tem (coluna contagem).";
    Agrupamento."agregar" => "(regras: dicionário<texto, qualquer>): qualquer", "Tabela com uma linha por grupo e as agregações pedidas por coluna: agregar({\"nota\": \"média\", \"idade\": [\"mínimo\", \"máximo\"]}). Com mais de uma por coluna, o nome vira coluna_agregação.";
    Agrupamento."tamanho" => "(): inteiro", "Quantos grupos há.";
    Agrupamento."chaves" => "(): qualquer[]", "O valor de cada grupo (tupla, se agrupou por várias colunas), na ordem em que aparecem.";
    Agrupamento."grupo" => "(chave: qualquer): qualquer", "As linhas de um grupo, numa tabela.";

    // ----- imagens: imagem -----
    Imagem."largura" => "(): inteiro", "A largura em pixels.";
    Imagem."altura" => "(): inteiro", "A altura em pixels.";
    Imagem."formato" => "(): texto", "De onde a imagem veio: \"pbm\", \"pgm\", \"ppm\", \"png\" ou \"nova\".";
    Imagem."valorMáximo" => "(): inteiro", "O maior valor de um canal no arquivo Netpbm lido (255 nas outras).";
    Imagem."obter" => "(x: inteiro, y: inteiro): qualquer", "A cor do pixel na coluna x e na linha y (0, 0 é o canto de cima à esquerda).";
    Imagem."definir" => "(x: inteiro, y: inteiro, cor: qualquer): vazio", "Pinta o pixel da coluna x e da linha y.";
    Imagem."pixels" => "(): qualquer[][]", "A matriz de cores: pixels()[y][x] é o pixel da linha y e coluna x.";
    Imagem."cinzas" => "(): inteiro[][]", "A matriz de tons de cinza (0 a 255, pela luminância), boa para exercícios de matrizes.";
    Imagem."copiar" => "(): qualquer", "Uma cópia da imagem.";
    Imagem."tonsDeCinza" => "(): qualquer", "Imagem nova em tons de cinza (luminância 0,299 R + 0,587 G + 0,114 B).";
    Imagem."negativo" => "(): qualquer", "Imagem nova com as cores invertidas (255 menos cada canal).";
    Imagem."brilho" => "(quanto: inteiro): qualquer", "Imagem nova com quanto somado a cada canal (negativo escurece), limitado a 0..255.";
    Imagem."contraste" => "(fator: real): qualquer", "Imagem nova com o contraste multiplicado pelo fator em volta do cinza médio (128).";
    Imagem."limiarizar" => "(limite: inteiro = nulo): qualquer", "Imagem preto e branco: branco onde a luminância passa do limite (128 se omitido), preto no resto.";
    Imagem."espelharHorizontal" => "(): qualquer", "Imagem nova espelhada da esquerda para a direita.";
    Imagem."espelharVertical" => "(): qualquer", "Imagem nova de cabeça para baixo.";
    Imagem."girar90" => "(vezes: inteiro = nulo): qualquer", "Imagem nova girada 90 graus no sentido horário (vezes negativo gira no anti-horário).";
    Imagem."recortar" => "(x: inteiro, y: inteiro, largura: inteiro, altura: inteiro): qualquer", "O pedaço da imagem que começa em (x, y).";
    Imagem."redimensionar" => "(largura: inteiro, altura: inteiro, modo: texto = nulo): qualquer", "Imagem nova no tamanho pedido. `modo` é \"vizinho\" (padrão, o pixel mais próximo) ou \"bilinear\" (média ponderada dos quatro vizinhos).";
    Imagem."convoluir" => "(núcleo: real[][]): qualquer", "Imagem nova com a convolução pelo núcleo (matriz de lado ímpar); as bordas repetem o pixel da beira.";
    Imagem."desfocar" => "(): qualquer", "Imagem nova desfocada (núcleo gaussiano 3 x 3).";
    Imagem."nitidez" => "(): qualquer", "Imagem nova com mais nitidez.";
    Imagem."bordas" => "(): qualquer", "Imagem nova em tons de cinza com as bordas pelo filtro de Sobel (claro onde a cor muda muito).";
    Imagem."histograma" => "(canal: texto = nulo): inteiro[]", "Quantos pixels há de cada tom de 0 a 255 (vetor de 256). `canal` é \"cinza\" (padrão), \"vermelho\", \"verde\" ou \"azul\".";
    Imagem."linha" => "(x0: inteiro, y0: inteiro, x1: inteiro, y1: inteiro, cor: qualquer, espessura: inteiro = nulo): vazio", "Desenha um segmento de reta (algoritmo de Bresenham; com espessura maior que 1, um traço dessa largura).";
    Imagem."polígono" => "(pontos: qualquer, cor: qualquer, preenchido: lógico = nulo): vazio", "Desenha o polígono de vértices dados, um vetor de pares (x, y), fechando o último no primeiro. Com preenchido = verdadeiro, pinta o interior (compondo cores com transparência).";
    Imagem."retângulo" => "(x: inteiro, y: inteiro, largura: inteiro, altura: inteiro, cor: qualquer, preenchido: lógico = nulo): vazio", "Desenha o contorno de um retângulo, ou ele cheio com `preenchido: verdadeiro`.";
    Imagem."círculo" => "(cx: inteiro, cy: inteiro, raio: inteiro, cor: qualquer, preenchido: lógico = nulo): vazio", "Desenha um círculo (algoritmo do ponto médio), cheio com `preenchido: verdadeiro`.";
    Imagem."preencher" => "(x: inteiro, y: inteiro, cor: qualquer): vazio", "Pinta a região da mesma cor em volta de (x, y), como o balde de tinta (busca em largura).";
    Imagem."salvar" => "(caminho: texto, binário: lógico = nulo): vazio", "Grava a imagem. O formato vem da extensão: .png, .ppm, .pgm ou .pbm (Netpbm em texto, ou binário com `binário: verdadeiro`).";
    Imagem."paraTexto" => "(formato: texto = nulo): texto", "A imagem como texto Netpbm: \"ppm\" (padrão), \"pgm\" ou \"pbm\".";
    Imagem."paraSvg" => "(): texto", "Uma figura SVG com a imagem dentro (em PNG).";
    Imagem."mostrar" => "(largura: inteiro = nulo): vazio", "Mostra a imagem: no terminal, em blocos coloridos, reduzida para caber em `largura` colunas (64 se omitida); no editor web, como figura.";

    // ----- imagens: cor -----
    Cor."vermelho" => "(): inteiro", "O canal vermelho, de 0 a 255.";
    Cor."verde" => "(): inteiro", "O canal verde, de 0 a 255.";
    Cor."azul" => "(): inteiro", "O canal azul, de 0 a 255.";
    Cor."alfa" => "(): inteiro", "A opacidade, de 0 (transparente) a 255 (opaca).";
    Cor."cinza" => "(): inteiro", "O tom de cinza da cor (luminância), de 0 a 255.";
    Cor."paraHex" => "(): texto", "A cor no formato \"#rrggbb\" (ou \"#rrggbbaa\" se não for opaca).";
    Cor."paraTupla" => "(): (inteiro, inteiro, inteiro, inteiro)", "Os canais (r, g, b, a).";
    Cor."nome" => "(): texto?", "O nome da cor, se ela for uma das conhecidas, ou nulo.";
    Cor."misturar" => "(outra: qualquer, proporção: real = nulo): qualquer", "A mistura com outra cor: proporção 0 é esta, 1 é a outra (0,5 se omitida).";
    Cor."clarear" => "(fator: real = nulo): qualquer", "A cor mais clara (mistura com branco, 0,2 se omitido).";
    Cor."escurecer" => "(fator: real = nulo): qualquer", "A cor mais escura (mistura com preto, 0,2 se omitido).";

    // ----- gráfico: tartaruga -----
    Tartaruga."frente" => "(passos: real): vazio", "Anda para a frente, desenhando se a caneta estiver abaixada.";
    Tartaruga."trás" => "(passos: real): vazio", "Anda para trás, sem virar.";
    Tartaruga."esquerda" => "(graus: real): vazio", "Vira para a esquerda (sentido anti-horário).";
    Tartaruga."direita" => "(graus: real): vazio", "Vira para a direita (sentido horário).";
    Tartaruga."levantar" => "(): vazio", "Levanta a caneta: anda sem desenhar.";
    Tartaruga."abaixar" => "(): vazio", "Abaixa a caneta: volta a desenhar.";
    Tartaruga."cor" => "(cor: qualquer): vazio", "A cor da caneta (nome, \"#rrggbb\", tupla ou cor).";
    Tartaruga."espessura" => "(largura: real): vazio", "A largura do traço.";
    Tartaruga."irPara" => "(x: real, y: real): vazio", "Vai direto ao ponto (x, y), desenhando se a caneta estiver abaixada. O centro da tela é (0, 0) e y cresce para cima.";
    Tartaruga."apontar" => "(graus: real): vazio", "Vira para a direção dada: 0 é a direita, 90 é para cima.";
    Tartaruga."casa" => "(): vazio", "Volta ao centro, virada para a direita.";
    Tartaruga."círculo" => "(raio: real, graus: real = nulo): vazio", "Desenha um círculo (ou um arco de `graus` graus) com o centro à esquerda da tartaruga (raio negativo: à direita).";
    Tartaruga."começarPreenchimento" => "(cor: qualquer = nulo): vazio", "Começa a guardar o caminho a preencher (com a cor dada ou a da caneta).";
    Tartaruga."terminarPreenchimento" => "(): vazio", "Preenche o caminho andado desde começarPreenchimento.";
    Tartaruga."preencher" => "(cor: qualquer, desenho: qualquer): vazio", "Executa a função `desenho` e preenche com a cor o caminho que ela fez: t.preencher(\"amarelo\", () => { t.círculo(50) }).";
    Tartaruga."escrever" => "(texto_escrito: texto, tamanho: inteiro = nulo): vazio", "Escreve um texto onde a tartaruga está.";
    Tartaruga."ponto" => "(diâmetro: real = nulo, cor: qualquer = nulo): vazio", "Desenha um ponto redondo onde a tartaruga está.";
    Tartaruga."posição" => "(): (real, real)", "A posição (x, y) da tartaruga.";
    Tartaruga."direção" => "(): real", "Para onde a tartaruga aponta, em graus (0 é a direita, 90 é para cima).";
    Tartaruga."velocidade" => "(v: inteiro): vazio", "Aceita e ignora a velocidade (o desenho sai pronto), para programas de outras tartarugas.";
    Tartaruga."fundo" => "(cor: qualquer): vazio", "A cor do fundo da tela.";
    Tartaruga."limpar" => "(): vazio", "Apaga os desenhos (a tartaruga fica onde está).";
    Tartaruga."paraSvg" => "(): texto", "O desenho em SVG.";
    Tartaruga."paraTexto" => "(): texto", "O desenho em texto, com pontos braille.";
    Tartaruga."paraImagem" => "(): qualquer", "O desenho como imagem do módulo imagens.";
    Tartaruga."salvar" => "(caminho: texto): vazio", "Grava o desenho em .svg ou .png.";
    Tartaruga."mostrar" => "(): vazio", "Mostra o desenho: no terminal, em pontos braille; no editor web, como figura.";

    // ----- gráfico: tela -----
    Tela."linha" => "(x1: real, y1: real, x2: real, y2: real, cor: qualquer = nulo, espessura: real = nulo): vazio", "Um segmento de reta de (x1, y1) a (x2, y2).";
    Tela."retângulo" => "(x: real, y: real, largura: real, altura: real, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Um retângulo com o canto de cima à esquerda em (x, y); `preenchimento` é a cor de dentro (vazio se omitido).";
    Tela."círculo" => "(cx: real, cy: real, raio: real, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Um círculo com centro em (cx, cy).";
    Tela."elipse" => "(cx: real, cy: real, rx: real, ry: real, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Uma elipse com centro em (cx, cy) e raios rx e ry.";
    Tela."polígono" => "(pontos: qualquer, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Um polígono fechado pelos pontos, um vetor de tuplas (x, y).";
    Tela."texto" => "(x: real, y: real, conteúdo: texto, cor: qualquer = nulo, tamanho: real = nulo): vazio", "Um texto com o começo da linha de base em (x, y).";
    Tela."ponto" => "(x: real, y: real, cor: qualquer = nulo): vazio", "Um ponto pequeno.";
    Tela."fundo" => "(cor: qualquer): vazio", "A cor do fundo.";
    Tela."limpar" => "(): vazio", "Apaga os desenhos.";
    Tela."largura" => "(): inteiro", "A largura da tela.";
    Tela."altura" => "(): inteiro", "A altura da tela.";
    Tela."paraSvg" => "(): texto", "O desenho em SVG.";
    Tela."paraTexto" => "(): texto", "O desenho em texto, com pontos braille.";
    Tela."paraImagem" => "(): qualquer", "O desenho como imagem do módulo imagens.";
    Tela."salvar" => "(caminho: texto): vazio", "Grava o desenho em .svg ou .png.";
    Tela."mostrar" => "(): vazio", "Mostra o desenho: no terminal, em pontos braille; no editor web, como figura.";

    // ----- gráfico: gráficos de dados -----
    Figura."título" => "(t: texto): qualquer", "Põe o título e devolve o próprio gráfico (para encadear).";
    Figura."eixos" => "(x: texto, y: texto = nulo): qualquer", "Os nomes dos eixos x e y.";
    Figura."legenda" => "(mostrar: qualquer = nulo): qualquer", "Liga (padrão) ou desliga a legenda, ou dá os nomes das séries num vetor.";
    Figura."série" => "(nome: texto, a: qualquer, b: qualquer = nulo): qualquer", "Mais uma série: série(nome, valores) nas barras e linhas, série(nome, x, y) nas linhas e na dispersão.";
    Figura."cores" => "(cores: qualquer): qualquer", "As cores das séries (ou das fatias da pizza), em ordem.";
    Figura."tamanho" => "(largura: inteiro, altura: inteiro): qualquer", "O tamanho da figura SVG e PNG (640 x 400 se omitido).";
    Figura."paraSvg" => "(): texto", "O gráfico em SVG, com título, eixos, marcas e legenda.";
    Figura."paraTexto" => "(): texto", "O gráfico em texto: barras com blocos e linhas e pontos em braille.";
    Figura."paraImagem" => "(): qualquer", "O gráfico como imagem do módulo imagens (os textos ficam de fora).";
    Figura."salvar" => "(caminho: texto): vazio", "Grava o gráfico em .svg ou .png.";
    Figura."mostrar" => "(): vazio", "Mostra o gráfico: no terminal, em texto; no editor web, como figura SVG.";

    Regex."corresponde" => "(alvo: texto): lógico", "Verdadeiro se o texto inteiro corresponde à expressão.";
    Regex."buscar" => "(alvo: texto): qualquer", "A primeira correspondência no texto, ou nulo.";
    Regex."buscarTodos" => "(alvo: texto): qualquer[]", "Todas as correspondências no texto (com posições e grupos).";
    Regex."substituirTodos" => "(alvo: texto, novo_texto: qualquer): texto", "O texto com cada correspondência trocada ($1 e $<nome> no novo texto, ou uma função).";
    Regex."dividir" => "(alvo: texto): texto[]", "O texto dividido onde a expressão corresponde.";
    Regex."padrão" => "(): texto", "O texto do padrão.";
    Regex."opções" => "(): texto", "As opções (i, m, s).";
    Regex."nomes" => "(): texto[]", "Os nomes dos grupos nomeados.";

    Correspondencia."texto" => "(): texto", "O trecho encontrado.";
    Correspondencia."início" => "(): inteiro", "Onde o trecho começa (em grafemas).";
    Correspondencia."fim" => "(): inteiro", "Onde o trecho termina (exclusive).";
    Correspondencia."grupo" => "(qual: qualquer = nulo): texto?", "O grupo pelo número (0 é o trecho todo) ou pelo nome; nulo se não participou.";
    Correspondencia."grupos" => "(): qualquer[]", "Os grupos 1, 2, ... (nulo para os que não participaram).";
    Correspondencia."nomeados" => "(): dicionário<texto, qualquer>", "Dicionário com os grupos nomeados.";

    Arquivo."lerTudo" => "(): texto", "O resto do conteúdo do arquivo.";
    Arquivo."lerLinha" => "(): texto?", "A próxima linha (sem a quebra), ou nulo no fim do arquivo.";
    Arquivo."linhas" => "(): texto[]", "As linhas que faltam ler.";
    Arquivo."terminou" => "(): lógico", "Verdadeiro se já leu tudo.";
    Arquivo."escrever" => "(conteúdo: qualquer): vazio", "Escreve no arquivo, sem quebra de linha.";
    Arquivo."escreverLinha" => "(conteúdo: qualquer = nulo): vazio", "Escreve no arquivo e quebra a linha.";
    Arquivo."finalizar" => "(): vazio", "Fecha o arquivo (o `tendo` chama sozinho no fim do bloco).";
    Arquivo."fechar" => "(): vazio", "O mesmo que finalizar.";
    Arquivo."fechado" => "(): lógico", "Verdadeiro se o arquivo já foi fechado.";
    Arquivo."caminho" => "(): texto", "O caminho do arquivo.";

    Data."ano" => "(): inteiro", "O ano.";
    Data."mês" => "(): inteiro", "O mês, de 1 a 12.";
    Data."dia" => "(): inteiro", "O dia do mês.";
    Data."hora" => "(): inteiro", "A hora, de 0 a 23.";
    Data."minuto" => "(): inteiro", "O minuto.";
    Data."segundo" => "(): inteiro", "O segundo.";
    Data."milissegundo" => "(): inteiro", "O milissegundo.";
    Data."diaDaSemana" => "(): inteiro", "O dia da semana: 0 é domingo, 6 é sábado.";
    Data."diaDoAno" => "(): inteiro", "O dia do ano: 1 é 1º de janeiro.";
    Data."nomeDoDia" => "(): texto", "O nome do dia da semana: \"segunda-feira\".";
    Data."nomeDoMês" => "(): texto", "O nome do mês: \"dezembro\".";
    Data."fuso" => "(): texto", "O fuso da data: \"UTC-3\".";
    Data."noFuso" => "(fuso: qualquer): qualquer", "O mesmo instante visto em outro fuso.";
    Data."formatar" => "(modelo: texto = nulo): texto",
        "A data no modelo: dd, mm, aaaa, aa, hh, mi, ss, mmmm (nome do mês), mmm, dddd (nome do dia), ddd. Padrão \"dd/mm/aaaa hh:mi:ss\".";
    Data."porExtenso" => "(): texto", "A data por extenso: \"terça-feira, 15 de dezembro de 2026\".";
    Data."paraISO" => "(): texto", "A data no formato ISO 8601: \"2026-12-15T09:30:00-03:00\".";
    Data."paraTexto" => "(): texto", "A data como dd/mm/aaaa hh:mi:ss.";
    Data."timestamp" => "(): inteiro", "Segundos desde 1/1/1970 (UTC).";
    Data."somar" => "(d: qualquer): qualquer", "A data depois da duração.";
    Data."somarDias" => "(dias: inteiro): qualquer", "A data alguns dias depois (ou antes, com número negativo).";
    Data."somarMeses" => "(meses: inteiro): qualquer", "A data alguns meses depois; 31/01 mais um mês dá o último dia de fevereiro.";
    Data."subtrair" => "(outro: qualquer): qualquer", "Com uma data, a duração entre as duas; com uma duração, a data antes dela.";
    Data."comparar" => "(outra: qualquer): inteiro", "Negativo se for antes da outra, zero se for o mesmo instante, positivo se depois.";
    Data."éBissexto" => "(): lógico", "Verdadeiro se o ano da data é bissexto.";

    Duracao."emDias" => "(): real", "A duração em dias.";
    Duracao."emHoras" => "(): real", "A duração em horas.";
    Duracao."emMinutos" => "(): real", "A duração em minutos.";
    Duracao."emSegundos" => "(): real", "A duração em segundos.";
    Duracao."emMilissegundos" => "(): inteiro", "A duração em milissegundos.";
    Duracao."somar" => "(outra: qualquer): qualquer", "A soma de duas durações.";
    Duracao."subtrair" => "(outra: qualquer): qualquer", "A diferença entre duas durações.";
    Duracao."multiplicar" => "(fator: real): qualquer", "A duração multiplicada pelo número.";
    Duracao."formatar" => "(): texto", "A duração como relógio: \"01:30:00\" (com dias: \"2d 01:30:00\").";
    Duracao."paraTexto" => "(): texto", "A duração por extenso: \"1 hora e 30 minutos\".";

    Cronometro."parar" => "(): vazio", "Pausa o cronômetro.";
    Cronometro."continuar" => "(): vazio", "Volta a contar depois de parar.";
    Cronometro."zerar" => "(): vazio", "Volta o tempo para zero.";
    Cronometro."decorrido" => "(): qualquer", "O tempo contado, como duração.";
    Cronometro."milissegundos" => "(): inteiro", "O tempo contado em milissegundos.";
    Cronometro."segundos" => "(): real", "O tempo contado em segundos.";
    Cronometro."rodando" => "(): lógico", "Verdadeiro se está contando.";

    Fracao."numerador" => "(): inteiro", "O numerador (com o sinal da fração).";
    Fracao."denominador" => "(): inteiro", "O denominador (sempre positivo).";
    Fracao."somar" => "(outra: qualquer): qualquer", "A soma com outra fração ou inteiro, simplificada.";
    Fracao."subtrair" => "(outra: qualquer): qualquer", "A diferença com outra fração ou inteiro.";
    Fracao."multiplicar" => "(outra: qualquer): qualquer", "O produto com outra fração ou inteiro.";
    Fracao."dividir" => "(outra: qualquer): qualquer", "O quociente por outra fração ou inteiro.";
    Fracao."inverso" => "(): qualquer", "A fração de cabeça para baixo.";
    Fracao."paraReal" => "(): real", "O valor como real: 3/4 dá 0.75.";
    Fracao."paraTexto" => "(): texto", "A fração em texto: \"3/4\".";
    Fracao."misto" => "(): texto", "Como número misto: 7/4 dá \"1 3/4\".";
    Fracao."comparar" => "(outra: qualquer): inteiro", "Negativo se for menor que a outra, zero se igual, positivo se maior.";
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
