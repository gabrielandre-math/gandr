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
    // Módulo `rede`.
    Resposta,
    Conexao,
    Servidor,
    ClienteHttp,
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
            Receptor::Dicionario => "dicionario",
            Receptor::Tupla => "tupla",
            Receptor::Intervalo => "intervalo",
            Receptor::Conjunto => "conjunto",
            Receptor::Regex => "regex",
            Receptor::Correspondencia => "correspondencia",
            Receptor::Arquivo => "arquivo",
            Receptor::Data => "data",
            Receptor::Duracao => "duracao",
            Receptor::Cronometro => "cronometro",
            Receptor::Fracao => "fracao",
            Receptor::Resposta => "resposta",
            Receptor::Conexao => "conexao",
            Receptor::Servidor => "servidor",
            Receptor::ClienteHttp => "clienteHttp",
            Receptor::Tabela => "tabela",
            Receptor::Serie => "serie",
            Receptor::Agrupamento => "agrupamento",
            Receptor::Imagem => "imagem",
            Receptor::Cor => "cor",
            Receptor::Tartaruga => "tartaruga",
            Receptor::Tela => "tela",
            Receptor::Figura => "figura",
        }
    }

    /// Nome do tipo dos objetos da biblioteca, como o aluno escreve numa
    /// anotação (`var f: Arquivo`). Os receptores dos tipos da linguagem
    /// (texto, vetor...) não têm nome de tipo próprio.
    pub fn nome_tipo(self) -> &'static str {
        match self {
            Receptor::Regex => "Regex",
            Receptor::Correspondencia => "Correspondencia",
            Receptor::Arquivo => "Arquivo",
            Receptor::Data => "Data",
            Receptor::Duracao => "Duracao",
            Receptor::Cronometro => "Cronometro",
            Receptor::Fracao => "Fracao",
            Receptor::Resposta => "Resposta",
            Receptor::Conexao => "Conexao",
            Receptor::Servidor => "Servidor",
            Receptor::ClienteHttp => "ClienteHttp",
            Receptor::Tabela => "Tabela",
            Receptor::Serie => "Serie",
            Receptor::Agrupamento => "Agrupamento",
            Receptor::Imagem => "Imagem",
            Receptor::Cor => "Cor",
            Receptor::Tartaruga => "Tartaruga",
            Receptor::Tela => "Tela",
            Receptor::Figura => "Figura",
            r => r.nome(),
        }
    }

    /// O receptor de um objeto da biblioteca pelo nome do tipo, sem diferença
    /// de acentos (`Conexao` e `Conexão`).
    pub fn por_nome_tipo(nome: &str) -> Option<Receptor> {
        let alvo = gandr_diagnosticos::sem_acentos(nome);
        Receptor::TODOS[9..]
            .iter()
            .copied()
            .find(|r| gandr_diagnosticos::sem_acentos(r.nome_tipo()) == alvo)
    }

    /// Todos os receptores, na ordem dos códigos usados pela máquina virtual.
    pub const TODOS: [Receptor; 28] = [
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
        Receptor::Resposta,
        Receptor::Conexao,
        Receptor::Servidor,
        Receptor::ClienteHttp,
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
    // tipos com tamanho do C#: `int.máximo`, `byte.mínimo`...
    "int",
    "long",
    "short",
    "byte",
    "sbyte",
    "ushort",
    "uint",
    "float",
    "double",
    "aleatorio",
    "texto",
    "matematica",
    "tempo",
    "arquivos",
    "sistema",
    "formatos",
    "rede",
    "estatistica",
    "cripto",
    "brasil",
    "dados",
    "imagens",
    "grafico",
    // módulo `testes` (seção 13): `teste.pular`, `afirmar.igual`...
    "testes",
    "teste",
    "afirmar",
];

/// Espaços que só existem depois de `importar` (os outros estão sempre disponíveis).
pub static MODULOS_PADRAO: &[&str] = &[
    "matematica",
    "tempo",
    "arquivos",
    "sistema",
    "formatos",
    "aleatorio",
    "testes",
    "rede",
    "estatistica",
    "cripto",
    "brasil",
    "dados",
    "imagens",
    "grafico",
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
    "inteiro.maximo" => ": inteiro", "Maior inteiro representável: 9223372036854775807.";
    "inteiro.minimo" => ": inteiro", "Menor inteiro representável: -9223372036854775808.";
    "real" => "(valor: qualquer): real",
        "Converte para real: de inteiro, sem perda até 2^53; de texto, aceita vírgula ou ponto.";
    "real.de" => "(valor: texto): real?",
        "Converte um texto em real, ou devolve nulo se o texto não for um número.";
    "caractere" => "(codigo: inteiro): caractere",
        "Caractere com o código Unicode dado: caractere(65) é `A`.";
    "formatar" => "(valor: real, casas: inteiro = nulo, largura: inteiro = nulo): texto",
        "Número em texto no formato brasileiro, com vírgula: formatar(3.14159, casas: 2) dá \"3,14\".";
    "maximo", variadico 0 => "(valores: T): T",
        "Maior entre os valores, ou maior elemento de um vetor. Com `chave:`, compara pelo resultado da função: máximo(nomes, chave: n => n.tamanho()).";
    "minimo", variadico 0 => "(valores: T): T",
        "Menor entre os valores, ou menor elemento de um vetor. Com `chave:`, compara pelo resultado da função: mínimo(nomes, chave: n => n.tamanho()).";
    "somar" => "(valores: T[]): T", "Soma dos elementos de um vetor de números.";
    "absoluto" => "(x: T): T", "Valor absoluto de um número.";
    "arredondar" => "(x: real, casas: inteiro = nulo): real",
        "Arredonda para o número de casas pedido (0 se omitido). Metade vai para longe do zero: 2.5 vira 3.";
    "raiz" => "(x: real): real", "Raiz quadrada. Falha com E3003 para números negativos.";
    "potencia" => "(base: real, expoente: real): real", "base elevada ao expoente, como real.";
    "vetor" => "(tamanho: inteiro, valor: T): T[]", "Vetor com `tamanho` cópias de `valor`: vetor(3, 0) dá [0, 0, 0].";
    "intervalo" => "(inicio: inteiro, fim: inteiro): intervalo", "O mesmo que início..fim (sem incluir o fim).";
    "ordenado" => "(valores: T[], chave: funcao(T): U = nulo): T[]",
        "Cópia ordenada do vetor, sem alterar o original. Com `chave:`, ordena pelo resultado da função (estável).";
    "mapear" => "(valores: T[], f: funcao(T): U): U[]", "Vetor com f aplicada a cada elemento.";
    "filtrar" => "(valores: T[], f: funcao(T): logico): T[]", "Elementos para os quais f devolve verdadeiro.";
    "reduzir" => "(valores: T[], f: funcao(U, T): U, inicial: U): U",
        "Combina os elementos da esquerda para a direita, começando por `inicial`.";
    "algum" => "(valores: T[], f: funcao(T): logico): logico", "Verdadeiro se f vale para algum elemento.";
    "todos" => "(valores: T[], f: funcao(T): logico): logico", "Verdadeiro se f vale para todos os elementos.";
    "enumerar" => "(valores: T[]): (inteiro, T)[]", "Pares (posição, elemento).";
    "zipar" => "(a: T[], b: U[]): (T, U)[]", "Pares formados pelos elementos de mesma posição.";
    "clonar" => "(valor: T): T", "Cópia profunda: vetores e dicionários dentro dele também são copiados.";
    "mesmo" => "(a: qualquer, b: qualquer): logico", "Verdadeiro se a e b são o mesmo objeto na memória (não apenas iguais).";
    "refletir" => "(valor: qualquer): qualquer", "Descrição da classe de um objeto (ou da própria classe): nome, campos, métodos e decoradores, num registro Reflexão.";
    "aleatorio.inteiro" => "(minimo: inteiro, maximo: inteiro): inteiro", "Inteiro sorteado entre mínimo e máximo, incluindo os dois.";
    "aleatorio.real" => "(): real", "Real sorteado entre 0 (incluído) e 1 (excluído).";
    "aleatorio.escolher" => "(valores: T[]): T", "Elemento sorteado do vetor.";
    "aleatorio.semente" => "(semente: inteiro): vazio",
        "Fixa a semente do sorteio, para que o programa sorteie sempre a mesma sequência (útil na correção automática).";
    "aleatorio.embaralhar" => "(valores: T[]): vazio", "Embaralha o próprio vetor (Fisher-Yates).";
    "conjunto" => "(valores: T[]): conjunto<T>", "Conjunto com os elementos do vetor, sem repetições.";
    "logico" => "(valor: qualquer): logico",
        "Converte para lógico: de inteiro, zero é falso; de texto, aceita \"verdadeiro\", \"falso\", \"sim\" e \"não\".";
    "tupla" => "(valores: T[] = nulo): qualquer", "Tupla com os elementos do vetor: tupla([1, 2]) dá (1, 2).";
    "dicionario" => "(pares: (K, V)[] = nulo): dicionario<K, V>",
        "Dicionário com os pares (chave, valor) do vetor, ou vazio: dicionário([(\"a\", 1)]).";
    "ordenar" => "(valores: T[], comparador: funcao(T, T): inteiro = nulo): T[]",
        "Ordena o próprio vetor (merge sort, estável) e o devolve. O comparador devolve negativo, zero ou positivo.";
    "encontrar" => "(valores: T[], f: funcao(T): logico): T?", "O primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    "encontrarIndice" => "(valores: T[], f: funcao(T): logico): inteiro?", "A posição do primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    "encontrarUltimo" => "(valores: T[], f: funcao(T): logico): T?", "O último elemento para o qual f devolve verdadeiro, ou nulo.";
    "encontrarUltimoIndice" => "(valores: T[], f: funcao(T): logico): inteiro?", "A posição do último elemento para o qual f devolve verdadeiro, ou nulo.";
    "paraCada" => "(valores: T[], f: funcao(T): U): vazio", "Chama f com cada elemento, em ordem.";
    "inverter" => "(valores: T): T", "Cópia de trás para frente de um vetor, texto (por grafemas) ou tupla.";
    "filtrarPor" => "(valores: T[], f: funcao(T): logico): T[]", "O mesmo que filtrar (nome da outra linguagem).";
    "incluido" => "(valores: T[], item: T): logico", "Verdadeiro se o vetor tem o elemento (nome da outra linguagem).";
    "primeiroEmCondicao" => "(valores: T[], f: funcao(T): logico): T?", "O mesmo que encontrar (nome da outra linguagem).";
    "todosEmCondicao" => "(valores: T[], f: funcao(T): logico): logico", "O mesmo que todos (nome da outra linguagem).";
    "aleatorioEntre" => "(minimo: inteiro, maximo: inteiro): inteiro",
        "Inteiro sorteado entre mínimo e máximo, incluindo os dois (nome da outra linguagem para aleatório.inteiro).";
    "longo" => "(valor: qualquer): inteiro", "O mesmo que inteiro (nome da outra linguagem).";
    "numero" => "(valor: qualquer): real", "O mesmo que real (nome da outra linguagem).";
    "regex" => "(expressao: texto, opcoes: texto = nulo): Regex",
        "Expressão regular. Opções: i (ignora maiúsculas), m (^ e $ em cada linha), s (o ponto pega quebra de linha). Aceita classes [a-z], \\d \\w \\s \\b, quantificadores gulosos e preguiçosos (*?), grupos (...), grupos nomeados (?<nome>...) e alternativas a|b. regex(\"a+\", \"i\") é o mesmo valor que o literal r/a+/i.";
    "aleatorio.amostra" => "(valores: T[], quantidade: inteiro): T[]", "Sorteia `quantidade` elementos diferentes do vetor (sem repetir posições).";

    "matematica.pi" => ": real", "A razão entre o perímetro e o diâmetro de um círculo: 3.141592653589793.";
    "matematica.e" => ": real", "A base dos logaritmos naturais: 2.718281828459045.";
    "matematica.infinito" => ": real", "Um real maior que qualquer outro.";
    "matematica.raiz" => "(x: real): real", "Raiz quadrada. Falha com E3003 para números negativos.";
    "matematica.potencia" => "(base: real, expoente: real): real", "base elevada ao expoente.";
    "matematica.seno" => "(x: real): real", "Seno de x (x em radianos).";
    "matematica.cosseno" => "(x: real): real", "Cosseno de x (x em radianos).";
    "matematica.tangente" => "(x: real): real", "Tangente de x (x em radianos).";
    "matematica.arcoSeno" => "(x: real): real", "Ângulo (em radianos) cujo seno é x.";
    "matematica.arcoCosseno" => "(x: real): real", "Ângulo (em radianos) cujo cosseno é x.";
    "matematica.arcoTangente" => "(x: real): real", "Ângulo (em radianos) cuja tangente é x.";
    "matematica.arcoTangente2" => "(y: real, x: real): real", "Ângulo (em radianos) do ponto (x, y), considerando o quadrante.";
    "matematica.log" => "(x: real): real", "Logaritmo natural (base e).";
    "matematica.log10" => "(x: real): real", "Logaritmo na base 10.";
    "matematica.log2" => "(x: real): real", "Logaritmo na base 2.";
    "matematica.exp" => "(x: real): real", "e elevado a x.";
    "matematica.piso" => "(x: real): inteiro", "Maior inteiro menor ou igual a x.";
    "matematica.teto" => "(x: real): inteiro", "Menor inteiro maior ou igual a x.";
    "matematica.arredondar" => "(x: real, casas: inteiro = nulo): real", "Arredonda para o número de casas (0 se omitido).";
    "matematica.absoluto" => "(x: real): real", "Valor absoluto.";
    "matematica.radianos" => "(graus: real): real", "Converte graus em radianos.";
    "matematica.graus" => "(radianos: real): real", "Converte radianos em graus.";
    "matematica.mdc" => "(a: inteiro, b: inteiro): inteiro", "Máximo divisor comum.";
    "matematica.mmc" => "(a: inteiro, b: inteiro): inteiro", "Mínimo múltiplo comum.";
    "matematica.fatorial" => "(n: inteiro): inteiro", "n! (falha com E3001 se não couber num inteiro).";
    "matematica.combinacao" => "(n: inteiro, k: inteiro): inteiro", "Quantas escolhas de k entre n, sem importar a ordem: C(n, k).";
    "matematica.arranjo" => "(n: inteiro, k: inteiro): inteiro", "Quantas filas de k entre n, importando a ordem: A(n, k).";
    "matematica.permutacao" => "(n: inteiro): inteiro", "Quantas ordens possíveis para n elementos: n!.";
    "matematica.combinacoes" => "(valores: T[], k: inteiro): T[][]", "Todas as combinações de k elementos do vetor, em ordem.";
    "matematica.permutacoes" => "(valores: T[]): T[][]", "Todas as ordens dos elementos do vetor (até 9 elementos).";
    "matematica.fibonacci" => "(n: inteiro): inteiro", "O n-ésimo número de Fibonacci (fibonacci(0) é 0, fibonacci(1) é 1).";
    "matematica.ePrimo" => "(n: inteiro): logico", "Verdadeiro se n é primo.";
    "matematica.primos" => "(limite: inteiro): inteiro[]", "Os primos até o número, pelo crivo de Eratóstenes.";
    "matematica.bhaskara" => "(a: real, b: real, c: real): real[]", "As raízes reais de ax² + bx + c = 0, em ordem crescente (vazio se não houver).";
    "matematica.hipotenusa" => "(a: real, b: real): real", "A hipotenusa do triângulo retângulo de catetos a e b.";
    "matematica.distancia" => "(p: T[], q: U[]): real", "Distância entre dois pontos dados por coordenadas: distância([0, 0], [3, 4]) dá 5.";
    "matematica.pontoMedio" => "(p: T[], q: U[]): real[]", "O ponto no meio do segmento pq.";
    "matematica.inclinacao" => "(p: T[], q: U[]): real", "A inclinação (coeficiente angular) da reta que passa por p e q.";
    "matematica.areaPoligono" => "(vertices: T[][]): real", "Área do polígono pelos vértices em ordem (fórmula do cadarço).";
    "matematica.produtoEscalar" => "(u: T[], v: U[]): real", "Produto escalar de dois vetores.";
    "matematica.produtoVetorial" => "(u: T[], v: U[]): real[]", "Produto vetorial de dois vetores de 3 coordenadas.";
    "matematica.norma" => "(v: T[]): real", "O comprimento do vetor.";
    "matematica.normalizar" => "(v: T[]): real[]", "O vetor com a mesma direção e comprimento 1.";
    "matematica.somarVetores" => "(u: T[], v: U[]): real[]", "Soma coordenada a coordenada.";
    "matematica.subtrairVetores" => "(u: T[], v: U[]): real[]", "Diferença coordenada a coordenada.";
    "matematica.multiplicarVetor" => "(v: T[], k: real): real[]", "O vetor multiplicado pelo número k.";
    "matematica.anguloEntre" => "(u: T[], v: U[]): real", "O ângulo entre dois vetores, em radianos.";
    "matematica.identidade" => "(n: inteiro): real[][]", "A matriz identidade n x n.";
    "matematica.transposta" => "(m: T[][]): real[][]", "A matriz com linhas e colunas trocadas.";
    "matematica.somarMatrizes" => "(a: T[][], b: U[][]): real[][]", "Soma de duas matrizes do mesmo tamanho.";
    "matematica.multiplicarMatrizes" => "(a: T[][], b: U[][]): real[][]", "Produto de matrizes (colunas de a = linhas de b).";
    "matematica.determinante" => "(m: T[][]): real", "Determinante de uma matriz quadrada (eliminação de Gauss).";
    "matematica.inversa" => "(m: T[][]): real[][]", "A matriz inversa (falha se o determinante for zero).";
    "matematica.fracao" => "(numerador: qualquer, denominador: inteiro = nulo): Fracao",
        "Fração exata, sempre simplificada: fração(6, 8) é 3/4. Também aceita um real (fração(0.75)) ou um texto (fração(\"3/4\")).";

    "tempo.agora" => "(): real", "Segundos desde 1/1/1970, com fração.";
    "tempo.milissegundos" => "(): inteiro", "Milissegundos desde que o programa começou (para medir duração).";
    "tempo.dormir" => "(milissegundos: inteiro): vazio", "Espera o tempo pedido antes de continuar.";
    "tempo.data" => "(): texto", "A data de hoje no formato dd/mm/aaaa (horário UTC).";
    "tempo.hora" => "(): texto", "A hora atual no formato hh:mm:ss (horário UTC).";
    "tempo.dataHora" => "(fuso: qualquer = nulo): Data",
        "A data e a hora de agora, no fuso pedido (Brasília, UTC-3, se omitido). O fuso pode ser horas (-4), um texto (\"UTC+1\") ou uma capital (\"Manaus\").";
    "tempo.criarData" => "(ano: inteiro, mes: inteiro, dia: inteiro, hora: inteiro = nulo, minuto: inteiro = nulo, segundo: inteiro = nulo, fuso: qualquer = nulo): Data",
        "Uma data do calendário (horário de Brasília se o fuso for omitido). Falha com E3012 para datas que não existem, como 30/02.";
    "tempo.lerData" => "(texto_data: texto, fuso: qualquer = nulo): Data",
        "Lê uma data escrita como \"15/12/2026\", \"15/12/2026 14:30\" ou \"2026-12-15T14:30:00-03:00\".";
    "tempo.duracao" => "(dias: real = nulo, horas: real = nulo, minutos: real = nulo, segundos: real = nulo, milissegundos: real = nulo): Duracao",
        "Uma duração: tempo.duracao(horas: 1, minutos: 30). Some a uma data com data.somar(d).";
    "tempo.cronometro" => "(): Cronometro", "Um cronômetro já rodando; use parar(), continuar(), zerar() e decorrido().";
    "tempo.fusos" => "(): texto[]", "Os nomes de fuso horário conhecidos (capitais brasileiras e UTC).";
    "tempo.nomeDoMes" => "(mes: inteiro): texto", "O nome do mês em português: 1 é janeiro.";
    "tempo.nomeDoDia" => "(dia: inteiro): texto", "O nome do dia da semana: 0 é domingo, 6 é sábado.";
    "tempo.meses" => "(): texto[]", "Os nomes dos meses, de janeiro a dezembro.";
    "tempo.diasDaSemana" => "(): texto[]", "Os nomes dos dias da semana, de domingo a sábado.";
    "tempo.eBissexto" => "(ano: inteiro): logico", "Verdadeiro se o ano tem 29 de fevereiro.";
    "tempo.diasNoMes" => "(ano: inteiro, mes: inteiro): inteiro", "Quantos dias tem o mês naquele ano.";

    "arquivos.ler" => "(caminho: texto): texto", "Todo o conteúdo do arquivo. Falha com ErroDeArquivo se não conseguir ler.";
    "arquivos.linhas" => "(caminho: texto): texto[]", "As linhas do arquivo.";
    "arquivos.escrever" => "(caminho: texto, conteudo: texto): vazio", "Escreve o conteúdo no arquivo, substituindo o que havia.";
    "arquivos.acrescentar" => "(caminho: texto, conteudo: texto): vazio", "Acrescenta o conteúdo ao fim do arquivo.";
    "arquivos.existe" => "(caminho: texto): logico", "Verdadeiro se o arquivo existe.";
    "arquivos.remover" => "(caminho: texto): vazio", "Apaga o arquivo.";
    "arquivos.apagar" => "(caminho: texto): vazio", "Apaga o arquivo ou a pasta vazia.";
    "arquivos.listar" => "(pasta: texto = nulo): texto[]", "Os nomes dentro da pasta (a atual se omitida), em ordem alfabética.";
    "arquivos.abrir" => "(caminho: texto, modo: texto = nulo): Arquivo",
        "Abre o arquivo para ler (\"l\", o padrão), escrever do zero (\"e\") ou acrescentar (\"a\"). Use com `tendo arquivos.abrir(c) como arq { ... }` para fechar automaticamente.";
    "arquivos.caminho", variadico 0 => "(partes: qualquer): texto", "Junta as partes de um caminho com a barra do sistema: arquivos.caminho(\"dados\", \"notas.csv\").";
    "arquivos.nome" => "(caminho: texto): texto", "O nome do arquivo, sem as pastas: \"notas.csv\".";
    "arquivos.extensao" => "(caminho: texto): texto", "A extensão, sem o ponto: \"csv\" (vazio se não houver).";
    "arquivos.semExtensao" => "(caminho: texto): texto", "O nome do arquivo sem a extensão: \"notas\".";
    "arquivos.pasta" => "(caminho: texto): texto", "A pasta onde o arquivo está.";
    "arquivos.absoluto" => "(caminho: texto): texto", "O caminho completo, a partir da raiz.";
    "arquivos.ePasta" => "(caminho: texto): logico", "Verdadeiro se o caminho é uma pasta.";
    "arquivos.eArquivo" => "(caminho: texto): logico", "Verdadeiro se o caminho é um arquivo comum.";
    "arquivos.criarPasta" => "(caminho: texto): vazio", "Cria a pasta (e as que faltarem no caminho).";
    "arquivos.tamanho" => "(caminho: texto): inteiro", "Tamanho do arquivo em bytes.";
    "arquivos.copiar" => "(origem: texto, destino: texto): vazio", "Copia o arquivo.";
    "arquivos.mover" => "(origem: texto, destino: texto): vazio", "Move ou renomeia o arquivo.";
    "arquivos.pastaAtual" => "(): texto", "A pasta de onde o programa foi executado.";

    "sistema.argumentos" => "(): texto[]", "Os argumentos passados ao programa na linha de comando.";
    "sistema.sair" => "(codigo: inteiro = nulo): vazio", "Termina o programa com o código de saída (0 se omitido).";
    "sistema.variavel" => "(nome: texto): texto?", "Valor de uma variável de ambiente, ou nulo.";
    "sistema.plataforma" => "(): texto", "O sistema operacional: linux, macos ou windows.";
    "sistema.executar" => "(comando: texto, argumentos: texto[] = nulo): dicionario<texto, qualquer>",
        "Roda outro programa e espera ele terminar. Devolve {\"código\": ..., \"saída\": ..., \"erro\": ...}. Falha com E3073 se o programa não existir.";
    "sistema.escreverErro", variadico 0 => "(valores: qualquer): vazio", "Escreve na saída de erro (stderr), não na saída normal.";
    "sistema.arquitetura" => "(): texto", "A arquitetura do processador: x86_64, aarch64...";
    "sistema.argumentosNomeados" => "(): dicionario<texto, texto>",
        "Os argumentos no formato --nome=valor, --nome valor ou --opção (que vale \"verdadeiro\").";
    "sistema.argumento" => "(nome: texto, se_ausente: texto = nulo): texto?", "O valor do argumento --nome, ou `se_ausente` (nulo se omitido).";
    "sistema.variaveis" => "(): dicionario<texto, texto>", "Todas as variáveis de ambiente, em ordem alfabética.";

    "formatos.json" => "(valor: qualquer, recuo: inteiro = nulo): texto", "O valor em JSON (vetores, dicionários, registros e objetos viram listas e objetos JSON). Com `recuo`, uma entrada por linha.";
    "formatos.moeda" => "(valor: real): texto", "O valor em reais: formatos.moeda(1234.5) dá \"R$ 1.234,50\".";
    "formatos.porcentagem" => "(valor: real, casas: inteiro = nulo): texto", "A fração como porcentagem: formatos.porcentagem(0.256) dá \"25,6%\".";
    "formatos.milhares" => "(valor: inteiro): texto", "O número com ponto separando os milhares: 1.234.567.";
    "formatos.lerJson" => "(texto_json: texto): qualquer",
        "Lê JSON: objetos viram dicionários, listas viram vetores. Falha com E3072 (e a linha) se o texto estiver mal formatado.";
    "formatos.csv" => "(linhas: qualquer, separador: texto = nulo): texto",
        "Texto CSV a partir de um vetor de vetores, ou de dicionários (as chaves viram o cabeçalho). Células com vírgula ou aspas ficam entre aspas.";
    "formatos.lerCsv" => "(texto_csv: texto, separador: texto = nulo, cabecalho: logico = nulo, numeros: logico = nulo): qualquer",
        "Lê CSV: um vetor de linhas (vetores de textos). Com `cabecalho: verdadeiro`, cada linha vira um dicionário; com `numeros: verdadeiro`, células numéricas viram números.";
    "formatos.yaml" => "(valor: qualquer): texto", "O valor em YAML.";
    "formatos.lerYaml" => "(texto_yaml: texto): qualquer",
        "Lê YAML simples: dicionários e listas por recuo, valores em linha [a, b] e {a: 1}, textos com ou sem aspas, comentários #.";
    "formatos.toml" => "(valor: qualquer): texto", "O dicionário em TOML (dicionários dentro viram [tabelas]).";
    "formatos.lerToml" => "(texto_toml: texto): qualquer", "Lê TOML: chaves, [tabelas], [[listas de tabelas]], textos, números, lógicos, listas e tabelas em linha.";

    // ----- módulo `rede`: cliente HTTP/1.1, TCP e servidor HTTP didático -----
    "rede.obter" => "(url: texto, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo, redirecionamentos: inteiro = nulo): Resposta",
        "Faz um GET e devolve a resposta: r.estado (200, 404...), r.mensagem, r.cabeçalhos, r.url, r.ok, r.texto() e r.json(). O tempo limite é em milissegundos (30000 se omitido) e segue até 5 redirecionamentos (0 desliga). Endereços https usam o programa curl, se existir.";
    "rede.enviar" => "(url: texto, corpo: qualquer = nulo, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo, redirecionamentos: inteiro = nulo): Resposta",
        "Faz um POST. Um corpo de texto vai como está; um dicionário ou vetor vai em JSON, com Content-Type: application/json.";
    "rede.atualizar" => "(url: texto, corpo: qualquer = nulo, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo, redirecionamentos: inteiro = nulo): Resposta",
        "Faz um PUT (troca o recurso inteiro), com o corpo como em rede.enviar.";
    "rede.modificar" => "(url: texto, corpo: qualquer = nulo, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo, redirecionamentos: inteiro = nulo): Resposta",
        "Faz um PATCH (muda parte do recurso), com o corpo como em rede.enviar.";
    "rede.remover" => "(url: texto, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo, redirecionamentos: inteiro = nulo): Resposta",
        "Faz um DELETE.";
    "rede.requisicao" => "(metodo: texto, url: texto, corpo: qualquer = nulo, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo, redirecionamentos: inteiro = nulo): Resposta",
        "Faz uma requisição HTTP com qualquer método (GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS).";
    "rede.cliente" => "(urlBase: texto = nulo, cabecalhos: qualquer = nulo, tempoLimite: inteiro = nulo): ClienteHttp",
        "Um cliente HTTP que guarda a URL base, cabeçalhos e tempo limite: c.obter(\"/alunos\"), c.enviar(\"/alunos\", dados), c.cabecalho(\"Authorization\", \"...\").";
    "rede.conectar" => "(host: texto, porta: inteiro, tempoLimite: inteiro = nulo): Conexao",
        "Abre uma conexão TCP: escreva com escrever(t) ou escreverLinha(t), leia com lerLinha(), ler() ou lerTudo() e feche com fechar() (o `tendo` fecha automaticamente).";
    "rede.ouvir" => "(porta: inteiro, endereco: texto = nulo): Servidor",
        "Abre um servidor TCP na porta (só para esta máquina, 127.0.0.1, se o endereço for omitido; \"0.0.0.0\" aceita de fora). Use aceitar() para esperar cada conexão; a porta 0 deixa o sistema escolher, e porta() diz qual foi.";
    "rede.servirHttp" => "(porta: qualquer, tratador: qualquer, maximo: inteiro = nulo, endereco: texto = nulo): inteiro",
        "Servidor HTTP mínimo, para aprender: para cada requisição chama tratador(req), com req[\"método\"], req[\"caminho\"], req[\"consulta\"], req[\"cabeçalhos\"] e req[\"corpo\"]. O tratador devolve um texto (resposta 200), um dicionário com \"estado\", \"cabeçalhos\" e \"corpo\", ou um vetor ou dicionário que vira JSON. Para depois de `maximo` requisições (sem fim se omitido) e devolve quantas atendeu. A porta pode ser um número ou um servidor de rede.ouvir.";
    "rede.analisarUrl" => "(url: texto): dicionario<texto, qualquer>",
        "As partes de uma URL: esquema, host, porta, caminho, consulta, fragmento e parâmetros (a consulta já decodificada, como dicionário).";
    "rede.codificarUrl" => "(t: texto): texto", "O texto com os caracteres especiais trocados por %XX, para ir num pedaço de URL: \"a b&c\" dá \"a%20b%26c\".";
    "rede.decodificarUrl" => "(t: texto): texto", "Desfaz o %XX (e o + de formulários): \"a%20b\" dá \"a b\".";
    "rede.codificarFormulario" => "(dados: dicionario<texto, qualquer>): texto", "Os pares do dicionário no formato de formulário e de consulta: {\"q\": \"gandr br\", \"p\": 2} dá \"q=gandr%20br&p=2\".";
    "rede.mensagemDoEstado" => "(codigo: inteiro): texto", "O significado de um código de estado HTTP, em português: 404 dá \"não encontrado\".";
    "rede.disponivel" => "(): logico", "Verdadeiro se este ambiente deixa usar a rede (no corretor, nos testes e no editor web, não).";
    "rede.httpsDisponivel" => "(): logico", "Verdadeiro se a rede é permitida e o programa curl, usado para https, está instalado.";

    // ----- módulo `estatística` -----
    "estatistica.media" => "(valores: T[]): real", "Média aritmética. Falha com E3009 se o vetor estiver vazio.";
    "estatistica.mediaPonderada" => "(valores: T[], pesos: U[]): real", "Média em que cada valor conta conforme o seu peso.";
    "estatistica.mediaGeometrica" => "(valores: T[]): real", "A raiz n-ésima do produto (todos os valores precisam ser positivos).";
    "estatistica.mediaHarmonica" => "(valores: T[]): real", "n dividido pela soma dos inversos (valores positivos).";
    "estatistica.mediana" => "(valores: T[]): real", "O valor do meio dos dados ordenados (a média dos dois do meio, se forem pares).";
    "estatistica.moda" => "(valores: T[]): T[]", "Os valores que mais aparecem, em ordem crescente: mais de um se houver empate (dados multimodais).";
    "estatistica.amplitude" => "(valores: T[]): real", "Maior valor menos o menor.";
    "estatistica.minimo" => "(valores: T[]): real", "O menor valor.";
    "estatistica.maximo" => "(valores: T[]): real", "O maior valor.";
    "estatistica.soma" => "(valores: T[]): real", "A soma dos valores.";
    "estatistica.variancia" => "(valores: T[], populacao: logico = nulo): real",
        "Variância amostral (divide por n - 1); com população: verdadeiro, a populacional (divide por n).";
    "estatistica.desvioPadrao" => "(valores: T[], populacao: logico = nulo): real",
        "Desvio padrão amostral (n - 1); com população: verdadeiro, o populacional (n).";
    "estatistica.varianciaPopulacional" => "(valores: T[]): real", "Variância da população inteira (divide por n).";
    "estatistica.desvioPadraoPopulacional" => "(valores: T[]): real", "Desvio padrão da população inteira (divide por n).";
    "estatistica.coeficienteDeVariacao" => "(valores: T[]): real", "Desvio padrão amostral dividido pela média.";
    "estatistica.erroPadrao" => "(valores: T[]): real", "Erro padrão da média: desvio padrão amostral dividido pela raiz de n.";
    "estatistica.percentil" => "(valores: T[], p: real): real",
        "O percentil p (de 0 a 100), com interpolação linear entre as posições, como PERCENTIL.INC das planilhas.";
    "estatistica.quartis" => "(valores: T[]): real[]", "Os três quartis [Q1, Q2, Q3] (percentis 25, 50 e 75, com interpolação linear).";
    "estatistica.intervaloInterquartil" => "(valores: T[]): real", "Q3 menos Q1.";
    "estatistica.discrepantes" => "(valores: T[]): T[]", "Os valores fora de [Q1 - 1,5 IIQ, Q3 + 1,5 IIQ], a regra do diagrama de caixa.";
    "estatistica.resumo" => "(valores: T[]): dicionario<texto, real>",
        "Resumo dos cinco números e mais: n, mínimo, q1, mediana, q3, máximo, média e desvio padrão amostral.";
    "estatistica.assimetria" => "(valores: T[]): real",
        "Coeficiente de assimetria amostral (G1, o DISTORÇÃO das planilhas): positivo com a cauda à direita. Precisa de 3 valores.";
    "estatistica.curtose" => "(valores: T[]): real",
        "Curtose em excesso amostral (o CURT das planilhas): 0 para a normal, positivo para caudas pesadas. Precisa de 4 valores.";
    "estatistica.covariancia" => "(x: T[], y: U[], populacao: logico = nulo): real", "Covariância amostral (n - 1) ou, com população: verdadeiro, populacional.";
    "estatistica.correlacao" => "(x: T[], y: U[]): real", "Correlação de Pearson, de -1 a 1.";
    "estatistica.spearman" => "(x: T[], y: U[]): real", "Correlação de postos de Spearman (empates recebem o posto médio).";
    "estatistica.postos" => "(valores: T[]): real[]", "O posto de cada valor (1 para o menor; empates ganham a média dos postos).";
    "estatistica.regressao" => "(x: T[], y: U[]): dicionario<texto, real>",
        "Regressão linear simples y = a + bx pelos mínimos quadrados: dicionário com inclinação, intercepto e r2 (coeficiente de determinação).";
    "estatistica.inclinacao" => "(x: T[], y: U[]): real", "A inclinação b da reta de regressão.";
    "estatistica.intercepto" => "(x: T[], y: U[]): real", "O intercepto a da reta de regressão (onde ela corta o eixo y).";
    "estatistica.determinacao" => "(x: T[], y: U[]): real", "O r² da regressão linear: a fração da variação de y explicada pela reta.";
    "estatistica.prever" => "(x: T[], y: U[], novoX: real): real", "O y que a reta de regressão prevê para novoX.";
    "estatistica.zEscore" => "(valor: real, media: real, desvio: real): real", "Quantos desvios padrão o valor está acima (ou abaixo) da média.";
    "estatistica.zEscores" => "(valores: T[]): real[]", "O z-escore de cada valor, com a média e o desvio padrão amostral dos próprios dados.";
    "estatistica.normalizar" => "(valores: T[]): real[]", "Leva os valores para a faixa de 0 a 1 (mínimo vira 0 e máximo vira 1).";
    "estatistica.padronizar" => "(valores: T[]): real[]", "O mesmo que zEscores: média 0 e desvio padrão 1.";
    "estatistica.normal" => "(x: real, media: real = nulo, desvio: real = nulo): real", "Densidade da distribuição normal em x (média 0 e desvio 1 se omitidos).";
    "estatistica.normalAcumulada" => "(x: real, media: real = nulo, desvio: real = nulo): real", "P(X <= x) na distribuição normal.";
    "estatistica.normalInversa" => "(p: real, media: real = nulo, desvio: real = nulo): real", "O x com P(X <= x) = p (p entre 0 e 1): normalInversa(0.975) é cerca de 1.96.";
    "estatistica.binomial" => "(k: inteiro, n: inteiro, p: real): real", "P(X = k) com n tentativas e chance p de sucesso em cada uma.";
    "estatistica.binomialAcumulada" => "(k: inteiro, n: inteiro, p: real): real", "P(X <= k) na distribuição binomial.";
    "estatistica.poisson" => "(k: inteiro, lambda: real): real", "P(X = k) na distribuição de Poisson de média lambda.";
    "estatistica.poissonAcumulada" => "(k: inteiro, lambda: real): real", "P(X <= k) na distribuição de Poisson.";
    "estatistica.frequencias" => "(valores: T[]): dicionario<T, inteiro>", "Quantas vezes cada valor aparece, em ordem crescente de valor.";
    "estatistica.tabelaDeFrequencias" => "(valores: T[]): texto",
        "Tabela de frequências em texto: valor, frequência absoluta (fi), relativa (fr), acumulada (Fi) e relativa acumulada (Fr).";
    "estatistica.histograma" => "(valores: T[], classes: inteiro = nulo, largura: inteiro = nulo): texto",
        "Histograma em texto com barras de #: as classes têm o mesmo tamanho (quantas pela regra de Sturges, se omitido) e a maior barra tem `largura` caracteres (40 se omitido).";

    // ----- módulo `cripto` (as cifras são didáticas: não protegem dados reais) -----
    "cripto.md5" => "(mensagem: texto): texto", "O hash MD5 do texto (em UTF-8), em hexadecimal. Quebrado: só para conferir arquivos e aprender.";
    "cripto.sha1" => "(mensagem: texto): texto", "O hash SHA-1 do texto, em hexadecimal. Quebrado para assinaturas: prefira sha256.";
    "cripto.sha256" => "(mensagem: texto): texto", "O hash SHA-256 do texto, em hexadecimal (64 dígitos).";
    "cripto.sha512" => "(mensagem: texto): texto", "O hash SHA-512 do texto, em hexadecimal (128 dígitos).";
    "cripto.hash" => "(mensagem: texto, algoritmo: texto = nulo): texto", "O hash com o algoritmo pedido pelo nome: \"md5\", \"sha1\", \"sha256\" (o padrão) ou \"sha512\".";
    "cripto.hmac" => "(chave: texto, mensagem: texto, algoritmo: texto = nulo): texto", "O HMAC (código de autenticação com chave) da mensagem, em hexadecimal; sha256 se o algoritmo for omitido.";
    "cripto.hmacSha256" => "(mensagem: texto, chave: texto): texto", "HMAC-SHA256 da mensagem, na ordem de argumentos da outra linguagem.";
    "cripto.hmacSha512" => "(mensagem: texto, chave: texto): texto", "HMAC-SHA512 da mensagem, na ordem de argumentos da outra linguagem.";
    "cripto.pbkdf2" => "(senha: texto, sal: texto, iteracoes: inteiro = nulo, tamanho: inteiro = nulo, algoritmo: texto = nulo): texto",
        "Deriva uma chave da senha com PBKDF2-HMAC (sha256, 100000 iterações e 32 bytes se omitidos), em hexadecimal.";
    "cripto.base64" => "(t: texto): texto", "O texto (em UTF-8) codificado em Base64. Codificar não é cifrar: qualquer um decodifica.";
    "cripto.deBase64" => "(t: texto): texto", "Decodifica Base64 de volta para texto.";
    "cripto.base64Url" => "(t: texto): texto", "Base64 com - e _ no lugar de + e / e sem o = do fim, para ir em URLs e nomes de arquivo.";
    "cripto.deBase64Url" => "(t: texto): texto", "Decodifica Base64 de URL.";
    "cripto.hex" => "(t: texto): texto", "Os bytes do texto (em UTF-8) em hexadecimal: \"oi\" dá \"6f69\".";
    "cripto.deHex" => "(t: texto): texto", "Decodifica hexadecimal de volta para texto.";
    "cripto.cesar" => "(t: texto, deslocamento: inteiro = nulo): texto", "Cifra de César: anda cada letra (com ou sem acento, que é tirado) o deslocamento no alfabeto (3 se omitido).";
    "cripto.decifrarCesar" => "(t: texto, deslocamento: inteiro = nulo): texto", "Desfaz a cifra de César.";
    "cripto.rot13" => "(t: texto): texto", "César com deslocamento 13: aplicar duas vezes volta ao original.";
    "cripto.vigenere" => "(t: texto, chave: texto): texto", "Cifra de Vigenère: cada letra anda o tanto da letra correspondente da chave (só as letras da chave contam).";
    "cripto.decifrarVigenere" => "(t: texto, chave: texto): texto", "Desfaz a cifra de Vigenère.";
    "cripto.atbash" => "(t: texto): texto", "Cifra de Atbash: o alfabeto ao contrário (a vira z, b vira y). É a própria inversa.";
    "cripto.transposicao" => "(t: texto, chave: texto): texto", "Transposição colunar: escreve o texto em linhas da largura da chave e lê as colunas na ordem alfabética das letras da chave.";
    "cripto.decifrarTransposicao" => "(t: texto, chave: texto): texto", "Desfaz a transposição colunar.";
    "cripto.xor" => "(t: texto, chave: texto): texto", "XOR byte a byte com a chave repetida; o resultado sai em hexadecimal (o cifrarXor da outra linguagem).";
    "cripto.deXor" => "(hexadecimal: texto, chave: texto): texto", "Desfaz o xor: recebe o hexadecimal e a mesma chave.";
    "cripto.meninoDoAcre" => "(t: texto, tema: texto = nulo): texto", "Troca as letras por símbolos, como na outra linguagem: tema \"rúnico\" (o padrão), \"alquímico\" ou \"híbrido\" (vogais rúnicas e consoantes alquímicas).";
    "cripto.deMeninoDoAcre" => "(t: texto, tema: texto = nulo): texto", "Desfaz o meninoDoAcre (as letras voltam minúsculas). Reconhece os símbolos rúnicos e alquímicos, então o tema pode ser omitido.";
    "cripto.aes256" => "(t: texto, chave: texto, iv: texto = nulo): texto",
        "Cifra com AES-256-GCM, no formato da outra linguagem: a chave é o SHA-256 do texto da chave, o nonce sai do MD5 do iv, e o resultado (com a etiqueta de autenticação) vem em hexadecimal. Implementação escrita à mão para aprender, sem auditoria: não proteja dados reais com ela.";
    "cripto.deAes256" => "(hexadecimal: texto, chave: texto, iv: texto = nulo): texto?", "Decifra o aes256; devolve nulo se a chave, o iv ou os dados não baterem (a etiqueta não confere).";
    "cripto.rsaGerarChaves" => "(bits: inteiro = nulo): dicionario<texto, inteiro>",
        "RSA de brinquedo: sorteia dois primos e devolve {p, q, n, phi, e, d}. O tamanho de n vai de 16 a 62 bits (32 se omitido): pequeno o bastante para fatorar à mão, por isso nunca serve para segredos.";
    "cripto.rsaCifrar" => "(m: inteiro, expoente: inteiro, n: inteiro): inteiro", "RSA de brinquedo: m elevado ao expoente, módulo n (precisa 0 <= m < n).";
    "cripto.rsaDecifrar" => "(c: inteiro, d: inteiro, n: inteiro): inteiro", "RSA de brinquedo: c elevado a d, módulo n.";
    "cripto.rsaCifrarTexto" => "(t: texto, expoente: inteiro, n: inteiro): inteiro[]", "Cifra cada byte do texto separadamente (didático: isso vaza padrões, o RSA de verdade usa preenchimento).";
    "cripto.rsaDecifrarTexto" => "(cifrado: inteiro[], d: inteiro, n: inteiro): texto", "Desfaz o rsaCifrarTexto.";
    "cripto.rsaAssinar" => "(m: inteiro, d: inteiro, n: inteiro): inteiro", "Assinatura RSA de brinquedo: m elevado a d, módulo n.";
    "cripto.rsaVerificar" => "(m: inteiro, assinatura: inteiro, expoente: inteiro, n: inteiro): logico", "Verdadeiro se a assinatura elevada ao expoente, módulo n, dá m.";
    "cripto.mdcEstendido" => "(a: inteiro, b: inteiro): (inteiro, inteiro, inteiro)", "O algoritmo de Euclides estendido: (mdc, x, y) com a*x + b*y = mdc.";
    "cripto.inversoModular" => "(a: inteiro, m: inteiro): inteiro", "O x entre 0 e m - 1 com a*x % m == 1; falha se a e m não forem primos entre si.";
    "cripto.potenciaModular" => "(base: inteiro, expoente: inteiro, m: inteiro): inteiro", "base elevada ao expoente, módulo m, por quadrados sucessivos (sem estourar).";
    "cripto.ePrimo" => "(n: inteiro): logico", "Teste de Miller-Rabin com as bases que dão resposta exata para qualquer inteiro de 64 bits.";
    "cripto.proximoPrimo" => "(n: inteiro): inteiro", "O menor primo maior que n.";
    "cripto.bytesAleatorios" => "(quantidade: inteiro): inteiro[]", "Bytes (0 a 255) do gerador seguro do sistema. No modo isolado (corretor, testes) a sequência é fixa, para o resultado se repetir.";
    "cripto.textoAleatorio" => "(bytes: inteiro = nulo): texto", "Bytes aleatórios seguros em hexadecimal (16 se omitido).";
    "cripto.inteiroAleatorio" => "(minimo: inteiro, maximo: inteiro): inteiro", "Inteiro de mínimo a máximo (incluídos), sorteado com o gerador seguro e sem viés.";
    "cripto.uuid" => "(): texto", "Um identificador único aleatório (UUID versão 4): \"f47ac10b-58cc-4372-a567-0e02b2c3d479\".";
    "cripto.sal" => "(bytes: inteiro = nulo): texto", "Um sal aleatório em hexadecimal (16 bytes se omitido), para guardar junto do hash de uma senha.";
    "cripto.iguais" => "(a: texto, b: texto): logico", "Compara em tempo constante (o tempo não depende de onde está a diferença), como se deve comparar hashes e códigos.";

    // ----- módulo `brasil` -----
    "brasil.cpfValido" => "(cpf: texto): logico", "Verdadeiro se o CPF tem 11 dígitos, os dois dígitos verificadores certos e não é uma repetição (111.111.111-11). Aceita com ou sem pontuação.";
    "brasil.formatarCpf" => "(cpf: texto): texto", "O CPF como 123.456.789-09. Falha com E3087 se não tiver 11 dígitos.";
    "brasil.limparCpf" => "(cpf: texto): texto", "Só os dígitos do CPF.";
    "brasil.gerarCpf" => "(formatado: logico = nulo): texto", "Um CPF válido sorteado, para testes (com pontuação se formatado: verdadeiro).";
    "brasil.cpfRegiao" => "(cpf: texto): texto", "Os estados da região fiscal do CPF, pelo nono dígito: 7 dá \"ES, RJ\".";
    "brasil.cnpjValido" => "(cnpj: texto): logico", "Verdadeiro se o CNPJ tem os dígitos verificadores certos. Aceita o CNPJ alfanumérico (letras nas 12 primeiras posições, valendo o código ASCII menos 48), em uso a partir de julho de 2026.";
    "brasil.formatarCnpj" => "(cnpj: texto): texto", "O CNPJ como 12.345.678/0001-95 (letras do alfanumérico ficam maiúsculas).";
    "brasil.limparCnpj" => "(cnpj: texto): texto", "Só os dígitos e as letras do CNPJ, em maiúsculas.";
    "brasil.gerarCnpj" => "(formatado: logico = nulo, alfanumerico: logico = nulo): texto", "Um CNPJ válido sorteado, para testes; com alfanumérico: verdadeiro, com letras na raiz e na ordem.";
    "brasil.cnhValida" => "(cnh: texto): logico", "Verdadeiro se o número da CNH (11 dígitos) tem os dígitos verificadores certos.";
    "brasil.gerarCnh" => "(): texto", "Um número de CNH válido sorteado, para testes.";
    "brasil.pisValido" => "(pis: texto): logico", "Verdadeiro se o PIS/PASEP/NIT (11 dígitos) tem o dígito verificador certo.";
    "brasil.formatarPis" => "(pis: texto): texto", "O PIS como 123.45678.90-0.";
    "brasil.gerarPis" => "(formatado: logico = nulo): texto", "Um PIS válido sorteado, para testes.";
    "brasil.tituloValido" => "(titulo: texto): logico", "Verdadeiro se o título de eleitor (12 dígitos) tem o estado (01 a 28) e os dígitos verificadores certos.";
    "brasil.formatarTitulo" => "(titulo: texto): texto", "O título de eleitor como 1234 5678 9012.";
    "brasil.gerarTitulo" => "(uf: texto = nulo): texto", "Um título de eleitor válido sorteado, para testes (do estado pedido, se informado).";
    "brasil.renavamValido" => "(renavam: texto): logico", "Verdadeiro se o RENAVAM (11 dígitos; os de 9 ganham zeros à esquerda) tem o dígito verificador certo.";
    "brasil.gerarRenavam" => "(): texto", "Um RENAVAM válido sorteado, para testes.";
    "brasil.passaporteValido" => "(passaporte: texto): logico", "Verdadeiro se o passaporte brasileiro tem duas letras e seis dígitos (AB123456).";
    "brasil.processoValido" => "(numero: texto): logico", "Verdadeiro se o número de processo judicial (padrão CNJ, 20 dígitos) tem o dígito verificador certo (módulo 97).";
    "brasil.formatarProcesso" => "(numero: texto): texto", "O processo no padrão CNJ: 0000000-00.0000.0.00.0000.";
    "brasil.gerarProcesso" => "(ano: inteiro = nulo, justica: inteiro = nulo, tribunal: inteiro = nulo, origem: inteiro = nulo): texto", "Um número de processo CNJ válido sorteado, para testes.";
    "brasil.cepValido" => "(cep: texto): logico", "Verdadeiro se o CEP tem 8 dígitos (com ou sem o hífen) e cai numa faixa de algum estado.";
    "brasil.formatarCep" => "(cep: texto): texto", "O CEP como 01310-100.";
    "brasil.limparCep" => "(cep: texto): texto", "Só os dígitos do CEP.";
    "brasil.gerarCep" => "(uf: texto = nulo): texto", "Um CEP sorteado dentro da faixa do estado (ou de qualquer um), para testes.";
    "brasil.estadoDoCep" => "(cep: texto): texto?", "A sigla do estado pela faixa do CEP (01000-000 a 19999-999 é SP), ou nulo.";
    "brasil.faixasDeCep" => "(uf: texto): texto[]", "As faixas de CEP do estado, como \"01000-000 a 19999-999\".";
    "brasil.consultarCep" => "(cep: texto): dicionario<texto, qualquer>?",
        "Consulta o endereço no ViaCEP (precisa de rede e do curl, pois o serviço é https): dicionário com cep, logradouro, bairro, localidade e uf, ou nulo se o CEP não existir.";
    "brasil.telefoneValido" => "(telefone: texto): logico", "Verdadeiro se é um fixo (10 dígitos com DDD) ou celular (11, começando com 9) com DDD que existe. Aceita +55 e pontuação.";
    "brasil.celularValido" => "(telefone: texto): logico", "Verdadeiro se é um celular: DDD que existe e 9 dígitos começando com 9.";
    "brasil.fixoValido" => "(telefone: texto): logico", "Verdadeiro se é um telefone fixo: DDD que existe e 8 dígitos começando de 2 a 5.";
    "brasil.formatarTelefone" => "(telefone: texto): texto", "O telefone como (21) 98765-4321 ou (21) 3456-7890.";
    "brasil.limparTelefone" => "(telefone: texto): texto", "Só os dígitos do telefone (sem o +55).";
    "brasil.gerarTelefone" => "(celular: logico = nulo, uf: texto = nulo): texto", "Um telefone sorteado com DDD que existe (celular, se pedido), para testes.";
    "brasil.dddValido" => "(ddd: inteiro): logico", "Verdadeiro se o DDD existe.";
    "brasil.estadoDoDdd" => "(ddd: inteiro): texto?", "A sigla do estado do DDD (21 dá \"RJ\"), ou nulo.";
    "brasil.ddds" => "(uf: texto): inteiro[]", "Os DDDs do estado.";
    "brasil.placaValida" => "(placa: texto): logico", "Verdadeiro para placa antiga (ABC-1234) ou Mercosul (ABC1D23).";
    "brasil.tipoDaPlaca" => "(placa: texto): texto?", "\"antiga\", \"mercosul\" ou nulo se não for placa.";
    "brasil.formatarPlaca" => "(placa: texto): texto", "A placa em maiúsculas: antiga com hífen (ABC-1234), Mercosul sem (ABC1D23).";
    "brasil.placaParaMercosul" => "(placa: texto): texto", "Converte a placa antiga: o segundo número vira letra (0 vira A, 1 vira B...), ABC-1234 dá ABC1C34.";
    "brasil.gerarPlaca" => "(mercosul: logico = nulo): texto", "Uma placa sorteada (Mercosul, se pedido), para testes.";
    "brasil.boletoValido" => "(linha: texto): logico", "Verdadeiro se a linha digitável do boleto bancário (47 dígitos) tem os três dígitos dos campos e o dígito geral certos.";
    "brasil.formatarBoleto" => "(linha: texto): texto", "A linha digitável com pontos e espaços: 00190.00009 01234.567898 ...";
    "brasil.infoBoleto" => "(linha: texto): dicionario<texto, qualquer>",
        "Banco, moeda, valor e vencimento da linha digitável. O vencimento vem do fator (dias desde 7/10/1997, que recomeçou em 1000 em 22/2/2025) e é nulo quando o fator é zero. Como o fator se repete a cada ciclo, vale a data mais perto de hoje.";
    "brasil.gerarBoleto" => "(valor: real = nulo, banco: inteiro = nulo, vencimento: qualquer = nulo): texto", "Uma linha digitável válida, para testes.";
    "brasil.emailValido" => "(email: texto): logico", "Verdadeiro se o e-mail tem o formato nome@domínio.extensão.";
    "brasil.moeda" => "(valor: real): texto", "O valor em reais: 1234.56 dá \"R$ 1.234,56\" e -5 dá \"-R$ 5,00\".";
    "brasil.lerMoeda" => "(t: texto): real", "Lê um valor em reais: \"R$ 1.234,56\" dá 1234.56.";
    "brasil.porExtenso" => "(numero: qualquer, genero: texto = nulo): texto",
        "O número por extenso em português: 1234 dá \"mil duzentos e trinta e quatro\". Aceita até quatrilhões e negativos; gênero \"f\" dá \"duas\", \"duzentas\".";
    "brasil.moedaPorExtenso" => "(valor: real): texto", "O valor em reais por extenso: 1234.5 dá \"mil duzentos e trinta e quatro reais e cinquenta centavos\".";
    "brasil.ordinal" => "(numero: inteiro, genero: texto = nulo): texto", "O ordinal por extenso: 23 dá \"vigésimo terceiro\" (gênero \"f\": \"vigésima terceira\").";
    "brasil.capitalizar" => "(t: texto): texto", "Primeira letra de cada palavra maiúscula, menos as partículas de, da, do, das, dos e e: \"maria da silva\" dá \"Maria da Silva\".";
    "brasil.estados" => "(): dicionario<texto, qualquer>[]", "Os 27 estados (com o DF), em ordem de sigla: dicionários com sigla, nome, capital, região e código IBGE.";
    "brasil.estado" => "(sigla: texto): dicionario<texto, qualquer>?", "O estado pela sigla (\"rj\" ou \"RJ\") ou pelo nome (\"Rio de Janeiro\"), ou nulo.";
    "brasil.siglas" => "(): texto[]", "As 27 siglas, em ordem alfabética.";
    "brasil.regioes" => "(): texto[]", "As cinco regiões: Norte, Nordeste, Centro-Oeste, Sudeste e Sul.";
    "brasil.estadosDaRegiao" => "(regiao: texto): texto[]", "As siglas dos estados da região.";
    "brasil.capital" => "(uf: texto): texto", "A capital do estado.";
    "brasil.municipios" => "(uf: texto): texto[]", "Os nomes dos municípios do estado, consultados no serviço do IBGE (precisa de rede e do curl).";
    "brasil.pascoa" => "(ano: inteiro): Data", "A data do domingo de Páscoa no ano (algoritmo de Meeus/Jones/Butcher, calendário gregoriano).";
    "brasil.feriados" => "(ano: inteiro, facultativos: logico = nulo): dicionario<texto, qualquer>[]",
        "Os feriados nacionais do ano em ordem: dicionários com data, nome e tipo (\"feriado\" ou \"facultativo\"). Carnaval (47 dias antes da Páscoa), Sexta-feira Santa (2 antes) e Corpus Christi (60 depois) são calculados a partir da Páscoa. Carnaval (segunda e terça) e Corpus Christi vêm com o tipo \"facultativo\", por serem pontos facultativos na lei federal; com facultativos: falso, ficam de fora.";
    "brasil.eFeriado" => "(data: qualquer): logico", "Verdadeiro se a data (uma data do módulo tempo ou um texto \"25/12/2026\") é feriado nacional ou ponto facultativo nacional (Carnaval, Corpus Christi).";
    "brasil.nomeDoFeriado" => "(data: qualquer): texto?", "O nome do feriado nacional na data, ou nulo.";
    "brasil.eDiaUtil" => "(data: qualquer): logico", "Verdadeiro se não é sábado, domingo, feriado nacional nem ponto facultativo nacional (os feriados estaduais e municipais não entram).";
    "brasil.diasUteis" => "(inicio: qualquer, fim: qualquer): inteiro", "Quantos dias úteis há de início a fim, os dois incluídos (negativo se fim vier antes).";
    "brasil.somarDiasUteis" => "(data: qualquer, dias: inteiro): Data", "A data depois de tantos dias úteis (ou antes, com número negativo).";
    "brasil.proximoDiaUtil" => "(data: qualquer): Data", "A própria data, se for dia útil, ou o próximo dia útil.";

    // ----- dados: tabela de dados no estilo pandas -----
    "dados.tabela" => "(origem: qualquer = nulo, colunas: texto[] = nulo): Tabela",
        "Tabela de dados com colunas tipadas. A origem é um dicionário de colunas ({\"nome\": [\"Ana\", \"Bia\"], \"nota\": [8.5, 7]}), um vetor de registros (dicionários, registros ou objetos) ou um vetor de linhas (vetores) com `colunas`. Sem origem, uma tabela vazia.";
    "dados.serie" => "(valores: qualquer, nome: texto = nulo): Serie",
        "Uma série: uma coluna solta, com nome e tipo, e as estatísticas soma, média, mediana, mínimo, máximo e desvioPadrão.";
    "dados.lerCsv" => "(caminho: texto, separador: texto = nulo): Tabela",
        "Lê um arquivo CSV com cabeçalho e devolve a tabela. Números viram inteiros ou reais, verdadeiro e falso viram lógicos e células vazias ficam ausentes (nulo).";
    "dados.deCsv" => "(texto_csv: texto, separador: texto = nulo): Tabela",
        "Como dados.lerCsv, a partir do texto CSV.";
    "dados.lerJson" => "(caminho: texto): Tabela",
        "Lê um arquivo JSON com uma lista de objetos (uma linha cada) ou um objeto de colunas e devolve a tabela.";
    "dados.deJson" => "(texto_json: texto): Tabela",
        "Como dados.lerJson, a partir do texto JSON.";
    "dados.concatenar" => "(tabelas: qualquer[]): Tabela",
        "Uma tabela com as linhas de todas, uma embaixo da outra. Colunas que faltam numa delas ficam ausentes.";

    // ----- imagens: pixels, Netpbm e PNG -----
    "imagens.Imagem" => "(largura: inteiro, altura: inteiro, cor: qualquer = nulo): Imagem",
        "Imagem nova, toda da cor dada (preto se omitida). A cor é um nome (\"azul\"), um texto \"#rrggbb\", uma tupla (r, g, b) ou (r, g, b, a), um inteiro de 0 a 255 (cinza) ou uma cor de imagens.cor.";
    "imagens.ler" => "(caminho: texto): Imagem",
        "Lê uma imagem PNG ou Netpbm (PBM, PGM, PPM, em texto ou binário), reconhecida pelo conteúdo. Arquivo inválido dá E3088.";
    "imagens.deTexto" => "(texto_netpbm: texto): Imagem",
        "A imagem descrita num texto Netpbm (P1, P2 ou P3): imagens.deTexto(\"P1 2 1 1 0\") é uma imagem 2x1 preta e branca.";
    "imagens.deMatriz" => "(matriz: qualquer[]): Imagem",
        "Imagem a partir de uma matriz (vetor de linhas). Cada elemento é um tom de cinza (0 a 255) ou uma cor.";
    "imagens.cor" => "(r: qualquer, g: inteiro = nulo, b: inteiro = nulo, a: inteiro = nulo): Cor",
        "Uma cor: imagens.cor(255, 128, 0), imagens.cor(255, 0, 0, 128) com transparência, imagens.cor(\"laranja\") ou imagens.cor(\"#ff8000\").";
    "imagens.cores" => "(): texto[]", "Os nomes de cores conhecidos (preto, branco, vermelho, verde, azul, amarelo, laranja, roxo...).";
    "imagens.nucleo" => "(nome: texto): real[][]",
        "Um núcleo de convolução pronto: \"desfoque\", \"gaussiano\", \"nitidez\", \"bordas\", \"sobelX\", \"sobelY\" ou \"relevo\".";

    // ----- gráfico: tartaruga, desenho 2D e gráficos de dados -----
    "grafico.Tartaruga" => "(largura: inteiro = nulo, altura: inteiro = nulo): Tartaruga",
        "Uma tartaruga no meio de uma tela (400 x 400 se omitida), virada para a direita e com a caneta abaixada. Ela anda com frente(passos), vira com esquerda(graus) e direita(graus) e desenha por onde passa.";
    "grafico.Tela" => "(largura: inteiro = nulo, altura: inteiro = nulo, fundo: qualquer = nulo): Tela",
        "Uma tela de desenho (400 x 300 se omitida) com origem no canto de cima à esquerda e y crescendo para baixo: linha, retângulo, círculo, elipse, polígono e texto.";
    "grafico.barras" => "(rotulos: qualquer, valores: qualquer = nulo): Figura",
        "Gráfico de barras: grafico.barras([\"jan\", \"fev\"], [10, 12]) ou grafico.barras({\"jan\": 10, \"fev\": 12}). Mais séries com série(nome, valores).";
    "grafico.linhas" => "(x: qualquer, y: qualquer = nulo): Figura",
        "Gráfico de linhas: grafico.linhas([1, 2, 3], [2, 4, 3]), ou só os valores (x vira 0, 1, 2...). Mais séries com série(nome, y).";
    "grafico.dispersao" => "(x: qualquer, y: qualquer): Figura",
        "Gráfico de dispersão (pontos soltos) dos pares (x, y). Mais séries com série(nome, x, y).";
    "grafico.pizza" => "(rotulos: qualquer, valores: qualquer = nulo): Figura",
        "Gráfico de pizza: cada fatia é proporcional ao valor, com a porcentagem na legenda.";
    "grafico.histograma" => "(valores: qualquer, faixas: inteiro = nulo): Figura",
        "Histograma: conta quantos valores caem em cada faixa (10 se omitido) de mesma largura.";

    "inteiroGrande" => "(valor: qualquer): inteiroGrande",
        "Converte para inteiroGrande, o inteiro sem limite de tamanho: de inteiro, sem perda; de real e decimal, trunca; de texto, lê os dígitos. O literal 10g já é um inteiroGrande.";
    "longo" => "(valor: qualquer): inteiroGrande",
        "O mesmo que inteiroGrande(valor), com o nome usado na outra linguagem.";
    "decimal" => "(valor: qualquer): decimal",
        "Converte para decimal, o número exato de até 28 dígitos (bom para dinheiro): decimal(\"19.90\"), decimal(5), decimal(0.1). De real, usa o texto mais curto do número, então decimal(0.1) é exatamente 0.1.";

    // Tipos com tamanho do C#: conversões e limites.
    "int" => "(valor: qualquer): inteiro",
        "Converte para int, o inteiro de 32 bits do C# (-2147483648 a 2147483647): converte como inteiro(valor) e para com E3026 se o resultado não couber.";
    "long" => "(valor: qualquer): inteiro",
        "Converte para long, o inteiro de 64 bits do C# (a mesma faixa do inteiro): o mesmo que inteiro(valor).";
    "short" => "(valor: qualquer): inteiro",
        "Converte para short, o inteiro de 16 bits do C# (-32768 a 32767): converte como inteiro(valor) e para com E3026 se o resultado não couber.";
    "byte" => "(valor: qualquer): inteiro",
        "Converte para byte, o inteiro de 8 bits sem sinal do C# (0 a 255): converte como inteiro(valor) e para com E3026 se o resultado não couber.";
    "sbyte" => "(valor: qualquer): inteiro",
        "Converte para sbyte, o inteiro de 8 bits com sinal do C# (-128 a 127): converte como inteiro(valor) e para com E3026 se o resultado não couber.";
    "ushort" => "(valor: qualquer): inteiro",
        "Converte para ushort, o inteiro de 16 bits sem sinal do C# (0 a 65535): converte como inteiro(valor) e para com E3026 se o resultado não couber.";
    "uint" => "(valor: qualquer): inteiro",
        "Converte para uint, o inteiro de 32 bits sem sinal do C# (0 a 4294967295): converte como inteiro(valor) e para com E3026 se o resultado não couber.";
    "float" => "(valor: qualquer): real",
        "Converte para float, o real de 32 bits do C# (até cerca de 3.4e38): converte como real(valor) e para com E3026 se o resultado não couber.";
    "double" => "(valor: qualquer): real",
        "Converte para double, o real de 64 bits do C# (a mesma faixa do real): o mesmo que real(valor).";
    "int.maximo" => ": inteiro", "Maior int: 2147483647 (int.MaxValue no C#).";
    "int.minimo" => ": inteiro", "Menor int: -2147483648 (int.MinValue no C#).";
    "long.maximo" => ": inteiro", "Maior long: 9223372036854775807 (long.MaxValue no C#).";
    "long.minimo" => ": inteiro", "Menor long: -9223372036854775808 (long.MinValue no C#).";
    "short.maximo" => ": inteiro", "Maior short: 32767 (short.MaxValue no C#).";
    "short.minimo" => ": inteiro", "Menor short: -32768 (short.MinValue no C#).";
    "byte.maximo" => ": inteiro", "Maior byte: 255 (byte.MaxValue no C#).";
    "byte.minimo" => ": inteiro", "Menor byte: 0 (byte.MinValue no C#).";
    "sbyte.maximo" => ": inteiro", "Maior sbyte: 127 (sbyte.MaxValue no C#).";
    "sbyte.minimo" => ": inteiro", "Menor sbyte: -128 (sbyte.MinValue no C#).";
    "ushort.maximo" => ": inteiro", "Maior ushort: 65535 (ushort.MaxValue no C#).";
    "ushort.minimo" => ": inteiro", "Menor ushort: 0 (ushort.MinValue no C#).";
    "uint.maximo" => ": inteiro", "Maior uint: 4294967295 (uint.MaxValue no C#).";
    "uint.minimo" => ": inteiro", "Menor uint: 0 (uint.MinValue no C#).";
    "float.maximo" => ": real", "Maior float: cerca de 3.4028235e38 (float.MaxValue no C#).";
    "float.minimo" => ": real", "Menor float: cerca de -3.4028235e38 (float.MinValue no C#).";
    "double.maximo" => ": real", "Maior double: cerca de 1.7976931348623157e308 (double.MaxValue no C#).";
    "double.minimo" => ": real", "Menor double: cerca de -1.7976931348623157e308 (double.MinValue no C#).";

    // Recursos de ensino (seções 12.2, 12.3 e 12.6 da especificação).
    "medir" => "(bloco: funcao(): T): Medicao",
        "Roda o bloco e conta o que ele fez: comparações, trocas, atribuições, acessos, chamadas, alocações, passos e tempo (ms). A forma `medir { ... }` é o mesmo que medir(funcao() { ... }).";
    "complexidade" => "(f: funcao(inteiro): T, tamanhos: inteiro[] = nulo): texto",
        "Roda f(n) para cada tamanho (10, 100 e 1000 se omitidos), conta as operações e devolve a ordem de crescimento estimada: O(1), O(log n), O(n), O(n log n), O(n²), O(n³) ou O(2ⁿ).";
    "contarOperacoes" => "(tamanhos: inteiro[], bloco: funcao(inteiro): T, tamanho: funcao(inteiro): inteiro = nulo): vazio",
        "Roda o bloco para cada tamanho e escreve a tabela n x operações, um gráfico de barras e a ordem de crescimento estimada. É o que a instrução `contar operacoes(n) para n em [...] { ... }` faz.";
    "memoria" => "(): vazio",
        "Escreve o estado atual da memória: a pilha de chamadas com as variáveis de cada função, as globais e os objetos do montão.";
    "coletarCiclos" => "(): inteiro",
        "Roda agora o coletor de ciclos e devolve quantos valores ele liberou: vetores, objetos e dicionários que só seguravam uns aos outros (a.outro = b, b.outro = a) e que nenhuma variável alcança mais. O coletor também roda automaticamente de tempos em tempos.";
    "desenhar" => "(valor: qualquer, formato: texto = nulo): texto?",
        "Desenha a estrutura: vetores com índices, e objetos de classes marcadas com @visualizar (lista como caixas e setas, árvore, grafo, heap, tabela hash, pilha, fila). Sem formato, escreve o desenho em texto; com formato: \"svg\", devolve o SVG.";
    "destacar" => "(estrutura: qualquer, rotulo: texto, valor: qualquer): vazio",
        "Guarda um destaque para o próximo desenho da estrutura: destacar(v, \"i\", 2) pinta a posição 2 do vetor; destacar(árvore, \"atual\", nó) pinta o nó. Valor nulo apaga o rótulo.";
    "pausar" => "(): vazio",
        "Ponto de parada: no depurador e no editor a execução para aqui; no terminal, mostra a memória e espera Enter; sem terminal, não faz nada.";
    "ajuda" => "(assunto: qualquer = nulo): vazio",
        "Explica uma palavra-chave, tipo, função, método (\"vetor.ordenar\"), módulo ou classe: ajuda(\"para\"), ajuda(escreva), ajuda(MinhaClasse).";

    // ----- módulo `testes` (seção 13) -----
    "testes.teste" => "(nome: texto, corpo: funcao(): vazio): vazio",
        "Declara um teste: roda `corpo` e marca o teste como aprovado, ou como falho se uma afirmação falhar ou acontecer um erro. Uma falha não para o programa: o próximo teste roda.";
    "testes.grupo" => "(nome: texto, corpo: funcao(): vazio): vazio",
        "Reúne testes (e outros grupos) sob um nome. Os ganchos declarados dentro do grupo valem só para os testes dele.";
    "testes.afirmar" => ": qualquer", "As afirmações usadas dentro dos testes: `afirmar.igual(obtido, esperado)`, `afirmar.verdadeiro(x)`...";
    "testes.antesDeTodos" => "(gancho: funcao(): vazio): vazio", "Roda o gancho uma vez, antes do primeiro teste do grupo.";
    "testes.depoisDeTodos" => "(gancho: funcao(): vazio): vazio", "Roda o gancho uma vez, depois do último teste do grupo.";
    "testes.antesDeCada" => "(gancho: funcao(): vazio): vazio", "Roda o gancho antes de cada teste do grupo (e dos grupos de dentro).";
    "testes.depoisDeCada" => "(gancho: funcao(): vazio): vazio", "Roda o gancho depois de cada teste do grupo, mesmo quando o teste falha.";
    "testes.pularTeste" => "(nome: texto, corpo: funcao(): vazio): vazio", "O mesmo que `teste.pular`: o teste aparece como pulado e não roda.";
    "testes.apenasTeste" => "(nome: texto, corpo: funcao(): vazio): vazio", "O mesmo que `teste.apenas`: só os testes marcados assim rodam.";
    "testes.testeParametrizado" => "(nome: texto, casos: qualquer[], corpo: qualquer): vazio", "O mesmo que `teste.parametrizado`: um teste para cada caso.";
    "testes.resumo" => "(): inteiro", "Escreve o resumo dos testes que já rodaram (\"3 testes, 2 passaram, 1 falhou\") e devolve quantos falharam.";
    "teste.pular" => "(nome: texto, corpo: funcao(): vazio): vazio", "Declara um teste que não roda agora: ele aparece como pulado no resultado.";
    "teste.apenas" => "(nome: texto, corpo: funcao(): vazio): vazio", "Declara um teste em foco: quando existe algum, só os testes marcados com `teste.apenas` rodam.";
    "teste.parametrizado" => "(nome: texto, casos: qualquer[], corpo: qualquer): vazio",
        "Um teste para cada caso do vetor. Cada caso (uma tupla ou um valor) vira os argumentos de `corpo`: teste.parametrizado(\"soma\", [(1, 2, 3)], funcao(a, b, c) { ... }).";
    "afirmar.igual" => "(obtido: qualquer, esperado: qualquer, mensagem: texto = nulo): vazio",
        "Falha se os valores forem diferentes. Vetores, dicionários e objetos são comparados por dentro, e a falha diz onde está a diferença.";
    "afirmar.diferente" => "(obtido: qualquer, esperado: qualquer, mensagem: texto = nulo): vazio", "Falha se os valores forem iguais.";
    "afirmar.verdadeiro" => "(valor: logico, mensagem: texto = nulo): vazio", "Falha se o valor não for verdadeiro.";
    "afirmar.falso" => "(valor: logico, mensagem: texto = nulo): vazio", "Falha se o valor não for falso.";
    "afirmar.nulo" => "(valor: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor não for nulo.";
    "afirmar.naoNulo" => "(valor: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor for nulo.";
    "afirmar.aproximado" => "(obtido: real, esperado: real, tolerancia: real = nulo, mensagem: texto = nulo): vazio",
        "Falha se a distância entre os números passar da tolerância (0.000001 se omitida). Use para reais, que são aproximados.";
    "afirmar.contem" => "(colecao: qualquer, item: qualquer, mensagem: texto = nulo): vazio",
        "Falha se o texto não contiver o pedaço, ou se o vetor, conjunto ou dicionário (pelas chaves) não contiver o item.";
    "afirmar.tipo" => "(valor: qualquer, tipo: qualquer, mensagem: texto = nulo): vazio",
        "Falha se o valor não for do tipo: um nome como \"inteiro\" ou \"vetor\", ou uma classe (vale também para as filhas).";
    "afirmar.maiorQue" => "(valor: qualquer, limite: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor não for maior que o limite.";
    "afirmar.menorQue" => "(valor: qualquer, limite: qualquer, mensagem: texto = nulo): vazio", "Falha se o valor não for menor que o limite.";
    "afirmar.lanca" => "(acao: qualquer, erro: qualquer = nulo, mensagem: texto = nulo): qualquer",
        "Roda a função e falha se ela terminar sem erro, ou com um erro de outra classe que não a pedida. Devolve o erro lançado.";
    "afirmar.erro" => "(mensagem: texto = nulo): vazio", "Marca o teste como falho, com a mensagem.";
    "afirmar.saida" => "(programa: texto, entrada: texto, esperado: texto, mensagem: texto = nulo): vazio",
        "Roda outro programa com a entrada dada e falha se ele não escrever exatamente o esperado (funciona em `gandr testar`).";

}

metodos! {
    Texto."tamanho" => "(): inteiro", "Quantidade de grafemas, o que a pessoa vê como uma letra: \"é\" com acento combinado, \"👍🏽\" e \"🇧🇷\" contam 1.";
    Texto."vazio" => "(): logico", "Verdadeiro se o texto não tem caracteres.";
    Texto."maiusculo" => "(): texto", "O texto em letras maiúsculas.";
    Texto."minusculo" => "(): texto", "O texto em letras minúsculas.";
    Texto."aparar" => "(): texto", "O texto sem espaços no começo e no fim.";
    Texto."dividir" => "(separador: qualquer = nulo): texto[]", "Partes do texto. Sem separador, divide nos espaços; com separador vazio, em grafemas; com uma regex, onde ela corresponder.";
    Texto."inclui" => "(parte: texto): logico", "Verdadeiro se o texto contém a parte.";
    Texto."contem" => "(parte: texto): logico", "Verdadeiro se o texto contém a parte.";
    Texto."comecaCom" => "(prefixo: texto): logico", "Verdadeiro se o texto começa com o prefixo.";
    Texto."terminaCom" => "(sufixo: texto): logico", "Verdadeiro se o texto termina com o sufixo.";
    Texto."substituir" => "(antigo: texto, novo_texto: texto): texto", "Troca todas as ocorrências de `antigo` por `novo_texto`.";
    Texto."fatiar" => "(inicio: inteiro, fim: inteiro = nulo): texto", "Pedaço do texto do início até antes do fim, contando grafemas. Posições negativas contam do fim.";
    Texto."caracteres" => "(): caractere[]", "Vetor com os grafemas do texto (um emoji composto é um elemento só).";
    Texto."repetir" => "(vezes: inteiro): texto", "O texto repetido.";
    Texto."inverter" => "(): texto", "O texto de trás para frente, por grafemas (os acentos e emojis compostos continuam inteiros).";
    Texto."encontrar" => "(parte: texto): inteiro?", "Posição (em grafemas) da primeira ocorrência, ou nulo.";
    Texto."contar" => "(parte: texto): inteiro", "Quantas vezes a parte aparece, sem sobreposição.";
    Texto."linhas" => "(): texto[]", "Vetor com as linhas do texto.";
    Texto."eNumero" => "(): logico", "Verdadeiro se o texto é um número inteiro ou real.";
    Texto."semAcentos" => "(): texto", "O texto com as letras acentuadas trocadas pelas sem acento.";

    Caractere."eLetra" => "(): logico", "Verdadeiro para letras, com ou sem acento.";
    Caractere."eDigito" => "(): logico", "Verdadeiro para 0 a 9.";
    Caractere."eEspaco" => "(): logico", "Verdadeiro para espaço, tabulação e quebra de linha.";
    Caractere."maiusculo" => "(): caractere", "A letra maiúscula correspondente.";
    Caractere."minusculo" => "(): caractere", "A letra minúscula correspondente.";
    Caractere."codigo" => "(): inteiro", "Código Unicode do caractere.";

    Inteiro."comparar" => "(outro: inteiro): inteiro", "Negativo se for menor que o outro, zero se igual, positivo se maior.";
    Real."comparar" => "(outro: real): inteiro", "Negativo se for menor que o outro, zero se igual, positivo se maior.";
    Texto."comparar" => "(outro: texto): inteiro", "Ordem alfabética: negativo se vem antes do outro, zero se igual, positivo se vem depois.";
    Caractere."comparar" => "(outro: caractere): inteiro", "Negativo se vem antes do outro, zero se igual, positivo se vem depois.";
    Inteiro."ePar" => "(): logico", "Verdadeiro se o número é par.";
    Inteiro."eImpar" => "(): logico", "Verdadeiro se o número é ímpar.";
    Inteiro."ePrimo" => "(): logico", "Verdadeiro se o número é primo.";
    Inteiro."absoluto" => "(): inteiro", "Valor absoluto.";
    Inteiro."paraBinario" => "(): texto", "Representação em base 2.";
    Inteiro."paraHexadecimal" => "(): texto", "Representação em base 16.";

    Real."arredondar" => "(casas: inteiro = nulo): real", "Arredonda para o número de casas (0 se omitido).";
    Real."arredondarParaBaixo" => "(): inteiro", "Maior inteiro menor ou igual ao número.";
    Real."arredondarParaCima" => "(): inteiro", "Menor inteiro maior ou igual ao número.";
    Real."truncar" => "(): inteiro", "Parte inteira, descartando a fração.";
    Real."absoluto" => "(): real", "Valor absoluto.";
    Real."formatar" => "(casas: inteiro = nulo): texto", "O número em texto com vírgula decimal.";

    Vetor."tamanho" => "(): inteiro", "Quantidade de elementos.";
    Vetor."vazio" => "(): logico", "Verdadeiro se o vetor não tem elementos.";
    Vetor."adicionar", variadico 0 => "(itens: T): T[]", "Acrescenta um ou mais elementos ao final e devolve o próprio vetor, para encadear: v.adicionar(1).adicionar(2).";
    Vetor."inserir" => "(posicao: inteiro, item: T): vazio", "Insere o elemento na posição, empurrando os seguintes.";
    Vetor."remover" => "(posicao: inteiro): T", "Tira o elemento da posição e o devolve.";
    Vetor."removerUltimo" => "(): T", "Tira o último elemento e o devolve.";
    Vetor."removerPrimeiro" => "(): T", "Tira o primeiro elemento e o devolve.";
    Vetor."inclui" => "(item: T): logico", "Verdadeiro se o vetor tem o elemento.";
    Vetor."contem" => "(item: T): logico", "Verdadeiro se o vetor tem o elemento.";
    Vetor."indice" => "(item: T): inteiro?", "Posição da primeira ocorrência, ou nulo.";
    Vetor."contar" => "(item: T): inteiro", "Quantas vezes o elemento aparece.";
    Vetor."inverter" => "(): T[]", "Cópia do vetor de trás para frente.";
    Vetor."ordenar" => "(comparador: funcao(T, T): inteiro = nulo): vazio",
        "Ordena o próprio vetor (merge sort, estável, O(n log n)). O comparador devolve negativo, zero ou positivo.";
    Vetor."juntar" => "(separador: texto = nulo): texto", "Os elementos em texto, unidos pelo separador.";
    Vetor."primeiro" => "(): T", "O primeiro elemento.";
    Vetor."ultimo" => "(): T", "O último elemento.";
    Vetor."copiar" => "(): T[]", "Cópia rasa do vetor.";
    Vetor."limpar" => "(): vazio", "Remove todos os elementos.";
    Vetor."fatiar" => "(inicio: inteiro, fim: inteiro = nulo): T[]", "Pedaço do vetor do início até antes do fim.";
    Vetor."mapear" => "(f: funcao(T): U): U[]", "Vetor com f aplicada a cada elemento.";
    Vetor."filtrar" => "(f: funcao(T): logico): T[]", "Elementos para os quais f devolve verdadeiro.";
    Vetor."reduzir" => "(f: funcao(U, T): U, inicial: U): U", "Combina os elementos da esquerda para a direita.";
    Vetor."somar" => "(): T", "Soma dos elementos.";
    Vetor."maximo" => "(): T", "Maior elemento.";
    Vetor."minimo" => "(): T", "Menor elemento.";
    Vetor."media" => "(): real", "Média aritmética dos elementos.";
    Vetor."enumerar" => "(): (inteiro, T)[]", "Pares (posição, elemento).";
    Vetor."algum" => "(f: funcao(T): logico): logico", "Verdadeiro se f vale para algum elemento.";
    Vetor."todos" => "(f: funcao(T): logico): logico", "Verdadeiro se f vale para todos os elementos.";

    Dicionario."tamanho" => "(): inteiro", "Quantidade de pares.";
    Dicionario."vazio" => "(): logico", "Verdadeiro se o dicionário não tem pares.";
    Dicionario."chaves" => "(): K[]", "As chaves, na ordem em que foram inseridas.";
    Dicionario."valores" => "(): V[]", "Os valores, na ordem em que foram inseridos.";
    Dicionario."itens" => "(): (K, V)[]", "Os pares (chave, valor), na ordem em que foram inseridos.";
    Dicionario."contem" => "(chave: K): logico", "Verdadeiro se a chave existe.";
    Dicionario."obter" => "(chave: K, se_ausente: V = nulo): V?", "O valor da chave, ou `se_ausente` se ela não existir (nulo se omitido; com `se_ausente`, o resultado não é opcional).";
    Dicionario."remover" => "(chave: K): logico", "Remove a chave e diz se ela existia.";
    Dicionario."limpar" => "(): vazio", "Remove todos os pares.";

    Tupla."tamanho" => "(): inteiro", "Quantidade de elementos.";

    Intervalo."paraVetor" => "(): inteiro[]", "Vetor com os números do intervalo.";
    Intervalo."tamanho" => "(): inteiro", "Quantidade de números do intervalo.";

    Conjunto."tamanho" => "(): inteiro", "Quantidade de elementos.";
    Conjunto."vazio" => "(): logico", "Verdadeiro se o conjunto não tem elementos.";
    Conjunto."adicionar" => "(item: T): vazio", "Acrescenta o elemento (se já existir, nada muda).";
    Conjunto."remover" => "(item: T): logico", "Tira o elemento e diz se ele estava no conjunto.";
    Conjunto."contem" => "(item: T): logico", "Verdadeiro se o elemento está no conjunto.";
    Conjunto."uniao" => "(outro: conjunto<T>): conjunto<T>", "Elementos que estão em um ou no outro.";
    Conjunto."intersecao" => "(outro: conjunto<T>): conjunto<T>", "Elementos que estão nos dois.";
    Conjunto."diferenca" => "(outro: conjunto<T>): conjunto<T>", "Elementos deste que não estão no outro.";
    Conjunto."diferencaSimetrica" => "(outro: conjunto<T>): conjunto<T>", "Elementos que estão em só um dos dois.";
    Conjunto."eSubconjunto" => "(outro: conjunto<T>): logico", "Verdadeiro se todos os elementos estão no outro.";
    Conjunto."paraVetor" => "(): T[]", "Vetor com os elementos, na ordem em que entraram.";
    Conjunto."limpar" => "(): vazio", "Remove todos os elementos.";

    Vetor."trocar" => "(i: inteiro, j: inteiro): vazio",
        "Troca os elementos das posições i e j. Conta como uma troca em `medir` (e como 4 acessos e 2 atribuições).";

    Texto."apararInicio" => "(): texto", "O texto sem espaços no começo.";
    Texto."apararFim" => "(): texto", "O texto sem espaços no fim.";
    Texto."concatenar", variadico 0 => "(partes: qualquer): texto", "O texto seguido das partes (convertidas em texto).";
    Texto."encontrarUltimo" => "(parte: texto): inteiro?", "Posição (em grafemas) da última ocorrência, ou nulo.";
    Texto."subtexto" => "(inicio: inteiro, fim: inteiro = nulo): texto", "O mesmo que fatiar (nome da outra linguagem).";
    Texto."tudoMaiusculo" => "(): texto", "O mesmo que maiúsculo (nome da outra linguagem).";
    Texto."tudoMinusculo" => "(): texto", "O mesmo que minúsculo (nome da outra linguagem).";
    Texto."particao" => "(separador: texto): (texto, texto, texto)", "Tupla (antes, separador, depois) na primeira ocorrência; sem ela, (texto, \"\", \"\").";
    Texto."substituirTodos" => "(expressao: qualquer, novo_texto: qualquer): texto",
        "Troca todas as ocorrências. A expressão é um texto ou uma regex; o novo texto aceita $1 e $<nome> com regex, ou uma função que recebe o trecho encontrado.";
    Texto."centralizar" => "(largura: inteiro, preenchimento: texto = nulo): texto", "O texto no meio de uma faixa da largura dada.";
    Texto."preencherEsquerda" => "(largura: inteiro, preenchimento: texto = nulo): texto", "Completa à esquerda até a largura: \"7\".preencherEsquerda(3, \"0\") dá \"007\".";
    Texto."preencherDireita" => "(largura: inteiro, preenchimento: texto = nulo): texto", "Completa à direita até a largura.";
    Texto."eLetra" => "(): logico", "Verdadeiro se o texto não está vazio e só tem letras.";
    Texto."eDigito" => "(): logico", "Verdadeiro se o texto não está vazio e só tem dígitos de 0 a 9.";
    Texto."eEspaco" => "(): logico", "Verdadeiro se o texto não está vazio e só tem espaços.";
    Texto."bytes" => "(): inteiro[]", "Os bytes do texto em UTF-8.";
    Texto."escalares" => "(): caractere[]", "Os escalares Unicode do texto, um por um (um acento combinado é separado da letra).";
    Texto."grafemas" => "(): texto[]", "Os grafemas do texto como textos.";
    Texto."corresponde" => "(expressao: qualquer): logico", "Verdadeiro se o texto inteiro corresponde ao padrão (texto da regex ou regex).";
    Texto."buscar" => "(expressao: qualquer): Correspondencia?", "A primeira correspondência do padrão (com início, fim e grupos), ou nulo.";
    Texto."buscarTodos" => "(expressao: qualquer): texto[]", "Todos os trechos que correspondem ao padrão.";
    Texto."formatar", variadico 0 => "(valores: qualquer): texto",
        "Preenche o modelo: {} pega o próximo valor, {0} pela posição, {:.2} fixa as casas, {:>8} alinha numa largura.";

    Inteiro."arredondar" => "(casas: inteiro = nulo): inteiro", "O próprio número; com casas negativas, arredonda para dezenas (-1), centenas (-2)...";
    Inteiro."arredondarParaBaixo" => "(): inteiro", "O próprio número (já é inteiro).";
    Inteiro."arredondarParaCima" => "(): inteiro", "O próprio número (já é inteiro).";
    Inteiro."truncar" => "(): inteiro", "O próprio número (já é inteiro).";
    Inteiro."formatar" => "(casas: inteiro = nulo): texto", "O número em texto; com casas, no formato brasileiro com vírgula.";
    Inteiro."raiz" => "(): real", "Raiz quadrada.";
    Inteiro."potencia" => "(expoente: inteiro): inteiro", "O número elevado ao expoente (falha se não couber num inteiro).";
    Inteiro."mdc" => "(outro: inteiro): inteiro", "Máximo divisor comum.";
    Inteiro."mmc" => "(outro: inteiro): inteiro", "Mínimo múltiplo comum.";
    Inteiro."eFinito" => "(): logico", "Sempre verdadeiro para inteiros.";
    Inteiro."eNaN" => "(): logico", "Sempre falso para inteiros.";
    Inteiro."limitar" => "(minimo: inteiro, maximo: inteiro): inteiro", "O número trazido para dentro da faixa: 15.limitar(0, 10) dá 10.";
    Real."raiz" => "(): real", "Raiz quadrada.";
    Real."potencia" => "(expoente: real): real", "O número elevado ao expoente.";
    Real."eFinito" => "(): logico", "Falso para infinito e NaN.";
    Real."eNaN" => "(): logico", "Verdadeiro se o valor não é um número (NaN).";
    Real."limitar" => "(minimo: real, maximo: real): real", "O número trazido para dentro da faixa.";
    Real."paraBinario" => "(): texto", "Representação em base 2, com a parte fracionária: 2.5 dá \"10.1\".";
    Real."paraHexadecimal" => "(): texto", "Representação em base 16, com a parte fracionária.";

    Vetor."empilhar", variadico 0 => "(itens: T): T[]", "O mesmo que adicionar (nome da outra linguagem).";
    Vetor."concatenar", variadico 0 => "(outros: T[]): T[]", "Novo vetor com este seguido dos outros.";
    Vetor."encaixar", variadico 2 => "(inicio: inteiro, quantidade: inteiro, novos: T): T[]",
        "Remove `quantidade` elementos a partir de `inicio`, põe os novos no lugar e devolve os removidos.";
    Vetor."filtrarPor" => "(f: funcao(T): logico): T[]", "O mesmo que filtrar (nome da outra linguagem).";
    Vetor."paraTupla" => "(): qualquer", "Tupla com os elementos do vetor.";
    Vetor."ordenarPor" => "(chave: funcao(T): U): vazio",
        "Ordena o próprio vetor pelo resultado da função (estável): pessoas.ordenarPor(p => p.idade).";
    Vetor."embaralhar" => "(semente: inteiro = nulo): vazio", "Embaralha o próprio vetor; com semente, sempre do mesmo jeito.";
    Vetor."buscaBinaria" => "(item: T): inteiro?", "Posição do elemento num vetor já ordenado, em O(log n), ou nulo.";
    Vetor."unicos" => "(): T[]", "Os elementos sem repetição, na ordem em que aparecem.";
    Vetor."agrupar" => "(chave: funcao(T): K): dicionario<K, T[]>", "Dicionário da chave para os elementos que a têm.";
    Vetor."agruparPor" => "(chave: funcao(T): K): dicionario<K, T[]>",
        "Dicionário da chave para os elementos que a têm, na ordem em que aparecem (o GroupBy do C#).";
    Vetor."distintos" => "(): T[]", "Os elementos sem repetição, na ordem em que aparecem (o Distinct do C#).";
    Vetor."distintosPor" => "(chave: funcao(T): K): T[]",
        "O primeiro elemento de cada chave, na ordem em que aparecem: pessoas.distintosPor(p => p.cidade).";
    Vetor."uniao" => "(outro: T[]): T[]", "Os elementos dos dois vetores, sem repetição.";
    Vetor."intersecao" => "(outro: T[]): T[]", "Os elementos que também estão em `outro`, sem repetição.";
    Vetor."exceto" => "(outro: T[]): T[]", "Os elementos que não estão em `outro`, sem repetição.";
    Vetor."ordenadoPor" => "(chave: funcao(T): U): T[]",
        "Cópia ordenada pela chave, sem mexer no vetor (estável): notas.ordenadoPor(n => n.valor).";
    Vetor."ordenadoPorDecrescente" => "(chave: funcao(T): U): T[]",
        "Cópia ordenada pela chave, da maior para a menor (estável).";
    Vetor."pegar" => "(n: inteiro): T[]", "Os `n` primeiros elementos (todos, se houver menos).";
    Vetor."pular" => "(n: inteiro): T[]", "O vetor sem os `n` primeiros elementos.";
    Vetor."pegarEnquanto" => "(f: funcao(T): logico): T[]", "Os elementos do começo enquanto f devolve verdadeiro.";
    Vetor."pularEnquanto" => "(f: funcao(T): logico): T[]", "O vetor a partir do primeiro elemento em que f devolve falso.";
    Vetor."maximoPor" => "(chave: funcao(T): U): T", "O elemento de maior chave (o primeiro, se houver empate).";
    Vetor."minimoPor" => "(chave: funcao(T): U): T", "O elemento de menor chave (o primeiro, se houver empate).";
    Vetor."contarQuando" => "(f: funcao(T): logico): inteiro", "Quantos elementos fazem f devolver verdadeiro.";
    Vetor."achatar" => "(): qualquer[]", "Um vetor de vetores vira um vetor só: [[1, 2], [3]].achatar() dá [1, 2, 3].";
    Vetor."mapearEAchatar" => "(f: funcao(T): U[]): U[]",
        "Aplica f (que devolve um vetor) a cada elemento e junta os resultados (o SelectMany do C#).";
    Vetor."paraDicionario" => "(chave: funcao(T): K, valor: funcao(T): V = nulo): dicionario<K, V>",
        "Dicionário com uma entrada por elemento; uma chave repetida é erro (use agruparPor).";
    Vetor."janelas" => "(tamanho: inteiro): T[][]", "Todos os trechos seguidos de `tamanho` elementos: [1, 2, 3].janelas(2) dá [[1, 2], [2, 3]].";
    Vetor."pedacos" => "(tamanho: inteiro): T[][]", "O vetor cortado em pedaços de `tamanho` (o último pode ser menor).";
    Vetor."zipar" => "(outro: U[]): (T, U)[]", "Pares formados pelos elementos de mesma posição.";
    Vetor."encontrar" => "(f: funcao(T): logico): T?", "O primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."encontrarIndice" => "(f: funcao(T): logico): inteiro?", "A posição do primeiro elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."encontrarUltimo" => "(f: funcao(T): logico): T?", "O último elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."encontrarUltimoIndice" => "(f: funcao(T): logico): inteiro?", "A posição do último elemento para o qual f devolve verdadeiro, ou nulo.";
    Vetor."paraCada" => "(f: funcao(T): U): vazio", "Chama f com cada elemento, em ordem.";

    Dicionario."mesclar" => "(outro: dicionario<K, V>): dicionario<K, V>", "Novo dicionário com os pares dos dois (os do outro vencem).";
    Dicionario."concatenar" => "(outro: dicionario<K, V>): dicionario<K, V>", "O mesmo que mesclar (nome da outra linguagem).";
    Dicionario."definirSeAusente" => "(chave: K, valor: V): V", "Guarda o valor se a chave não existir e devolve o valor que ficou.";
    Dicionario."contar" => "(valor: V): inteiro", "Quantas chaves têm esse valor.";

    Tupla."paraVetor" => "(): qualquer[]", "Vetor com os elementos da tupla.";
    Tupla."paraTexto" => "(): texto", "A tupla em texto: (1, \"a\").";

    // ----- dados: tabela -----
    Tabela."formato" => "(): (inteiro, inteiro)", "Quantas linhas e quantas colunas: (3, 2).";
    Tabela."forma" => "(): (inteiro, inteiro)", "O mesmo que formato() (nome da outra linguagem).";
    Tabela."tamanho" => "(): inteiro", "Quantas linhas a tabela tem.";
    Tabela."colunas" => "(): texto[]", "Os nomes das colunas, na ordem.";
    Tabela."tipos" => "(): dicionario<texto, texto>", "O tipo de cada coluna: inteiro, real, texto, lógico ou qualquer (misturada).";
    Tabela."info" => "(): texto", "Resumo da tabela: linhas, colunas, tipo de cada coluna e quantos valores não ausentes ela tem.";
    Tabela."cabeca" => "(n: inteiro = nulo): Tabela", "As n primeiras linhas (5 se omitido), numa tabela nova.";
    Tabela."cauda" => "(n: inteiro = nulo): Tabela", "As n últimas linhas (5 se omitido), numa tabela nova.";
    Tabela."coluna" => "(nome: texto): Serie", "A coluna como série. O mesmo que tabela[\"nome\"].";
    Tabela."obter" => "(nome: texto): Serie", "O mesmo que coluna(nome) (nome da outra linguagem).";
    Tabela."linha" => "(posicao: inteiro): dicionario<texto, qualquer>", "A linha como dicionário coluna: valor. O mesmo que tabela[posição].";
    Tabela."obterLinha" => "(posicao: inteiro): dicionario<texto, qualquer>", "O mesmo que linha(posição) (nome da outra linguagem).";
    Tabela."registros" => "(): dicionario<texto, qualquer>[]", "Todas as linhas, cada uma como dicionário.";
    Tabela."paraDicionario" => "(): dicionario<texto, qualquer[]>", "Um dicionário de colunas: nome da coluna para o vetor de valores.";
    Tabela."selecionar" => "(colunas: qualquer): Tabela", "Tabela só com as colunas pedidas (um nome ou um vetor de nomes), na ordem pedida.";
    Tabela."fatiar" => "(inicio: inteiro, fim: inteiro = nulo): Tabela", "As linhas de início até fim (sem incluir o fim), numa tabela nova.";
    Tabela."filtrar" => "(condicao: qualquer): Tabela", "As linhas para as quais a função devolve verdadeiro. A função recebe a linha como dicionário: t.filtrar(l => l[\"nota\"] >= 7).";
    Tabela."ordenar" => "(colunas: qualquer, decrescente: qualquer = nulo): Tabela", "Tabela ordenada por uma coluna ou por várias (vetor de nomes), em ordem estável. `decrescente` é um lógico ou um vetor de lógicos, um por coluna. Ausentes vão para o fim.";
    Tabela."agrupar" => "(colunas: qualquer): Agrupamento", "Agrupa as linhas pelo valor de uma coluna (ou de várias). Depois use soma(), média(), contagem(), mínimo(), máximo(), mediana() ou agregar(regras).";
    Tabela."juntar" => "(outra: qualquer, chave: qualquer, como: texto = nulo): Tabela", "Junta duas tabelas pelas linhas com o mesmo valor na coluna chave (ou colunas). `como` é \"interna\" (padrão, só as linhas que casam), \"esquerda\" (todas as linhas desta, com ausentes onde a outra não tem par), \"direita\" ou \"externa\" (todas as linhas das duas). Colunas repetidas ganham _x e _y.";
    Tabela."novaColuna" => "(nome: texto, valores: qualquer): Tabela", "Tabela nova com mais uma coluna (ou a coluna trocada). Os valores são um vetor, uma série, um valor só (repetido) ou uma função que recebe a linha: t.novaColuna(\"dobro\", l => l[\"nota\"] * 2).";
    Tabela."removerColunas" => "(colunas: qualquer): Tabela", "Tabela nova sem as colunas pedidas.";
    Tabela."renomear" => "(nomes: dicionario<texto, texto>): Tabela", "Tabela nova com as colunas renomeadas: t.renomear({\"nota\": \"média\"}).";
    Tabela."contarAusentes" => "(): dicionario<texto, inteiro>", "Quantos valores ausentes (nulo) há em cada coluna.";
    Tabela."removerAusentes" => "(colunas: qualquer = nulo): Tabela", "Tabela sem as linhas que têm algum valor ausente (só nas colunas pedidas, se dadas).";
    Tabela."preencherAusentes" => "(valor: qualquer): Tabela", "Tabela com os ausentes trocados pelo valor, ou por coluna com um dicionário: {\"nota\": 0, \"nome\": \"?\"}.";
    Tabela."descrever" => "(): Tabela", "Estatísticas de cada coluna numérica numa tabela: contagem, média, desvio padrão, mínimo, quartis (25%, 50%, 75%) e máximo.";
    Tabela."dinamica" => "(indice: texto, colunas: texto, valores: texto, agregacao: texto = nulo): Tabela", "Tabela dinâmica: uma linha por valor de `indice`, uma coluna por valor de `colunas`, e nas células a agregação (\"soma\" se omitida; também média, contagem, mínimo, máximo, mediana) da coluna `valores`.";
    Tabela."amostra" => "(n: inteiro): Tabela", "n linhas sorteadas, sem repetição (respeita aleatório.semente).";
    Tabela."copiar" => "(): Tabela", "Uma cópia da tabela.";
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
    Serie."obter" => "(posicao: inteiro): qualquer", "O valor na posição. O mesmo que série[posição].";
    Serie."contagem" => "(): inteiro", "Quantos valores não ausentes.";
    Serie."soma" => "(): qualquer", "A soma dos valores (ausentes ficam de fora): inteira se todos forem inteiros, real se não.";
    Serie."media" => "(): real", "A média dos valores não ausentes.";
    Serie."mediana" => "(): real", "O valor do meio dos valores ordenados (a média dos dois do meio, se forem pares).";
    Serie."minimo" => "(): qualquer", "O menor valor.";
    Serie."maximo" => "(): qualquer", "O maior valor.";
    Serie."variancia" => "(): real", "A variância amostral (divide por n - 1).";
    Serie."desvioPadrao" => "(): real", "O desvio padrão amostral (raiz da variância).";
    Serie."quantil" => "(q: real): real", "O quantil q, entre 0 e 1, com interpolação linear: quantil(0.5) é a mediana.";
    Serie."unicos" => "(): qualquer[]", "Os valores sem repetição, na ordem em que aparecem.";
    Serie."contarValores" => "(): (qualquer, inteiro)[]", "Pares (valor, quantas vezes ele aparece), do mais frequente para o menos.";
    Serie."contarAusentes" => "(): inteiro", "Quantos valores ausentes (nulo).";
    Serie."removerAusentes" => "(): Serie", "A série sem os ausentes.";
    Serie."preencherAusentes" => "(valor: qualquer): Serie", "A série com os ausentes trocados pelo valor.";
    Serie."mapear" => "(f: qualquer): Serie", "Série nova com a função aplicada a cada valor.";
    Serie."filtrar" => "(condicao: qualquer): Serie", "Série só com os valores para os quais a função devolve verdadeiro.";
    Serie."ordenar" => "(decrescente: logico = nulo): Serie", "Série ordenada (ausentes no fim).";
    Serie."cabeca" => "(n: inteiro = nulo): Serie", "Os n primeiros valores (5 se omitido).";
    Serie."cauda" => "(n: inteiro = nulo): Serie", "Os n últimos valores (5 se omitido).";
    Serie."descrever" => "(): dicionario<texto, qualquer>", "Contagem, média, desvio padrão, mínimo, quartis e máximo num dicionário.";
    Serie."paraTexto" => "(): texto", "A série em texto, um valor por linha com a posição.";

    // ----- dados: agrupamento -----
    Agrupamento."soma" => "(): Tabela", "Tabela com uma linha por grupo e a soma de cada coluna numérica.";
    Agrupamento."media" => "(): Tabela", "Tabela com uma linha por grupo e a média de cada coluna numérica.";
    Agrupamento."mediana" => "(): Tabela", "Tabela com uma linha por grupo e a mediana de cada coluna numérica.";
    Agrupamento."minimo" => "(): Tabela", "Tabela com uma linha por grupo e o mínimo de cada coluna.";
    Agrupamento."maximo" => "(): Tabela", "Tabela com uma linha por grupo e o máximo de cada coluna.";
    Agrupamento."contagem" => "(): Tabela", "Tabela com uma linha por grupo e quantas linhas ele tem (coluna contagem).";
    Agrupamento."agregar" => "(regras: dicionario<texto, qualquer>): Tabela", "Tabela com uma linha por grupo e as agregações pedidas por coluna: agregar({\"nota\": \"média\", \"idade\": [\"mínimo\", \"máximo\"]}). Com mais de uma por coluna, o nome vira coluna_agregação.";
    Agrupamento."tamanho" => "(): inteiro", "Quantos grupos há.";
    Agrupamento."chaves" => "(): qualquer[]", "O valor de cada grupo (tupla, se agrupou por várias colunas), na ordem em que aparecem.";
    Agrupamento."grupo" => "(chave: qualquer): Tabela", "As linhas de um grupo, numa tabela.";

    // ----- imagens: imagem -----
    Imagem."largura" => "(): inteiro", "A largura em pixels.";
    Imagem."altura" => "(): inteiro", "A altura em pixels.";
    Imagem."formato" => "(): texto", "De onde a imagem veio: \"pbm\", \"pgm\", \"ppm\", \"png\" ou \"nova\".";
    Imagem."valorMaximo" => "(): inteiro", "O maior valor de um canal no arquivo Netpbm lido (255 nas outras).";
    Imagem."obter" => "(x: inteiro, y: inteiro): Cor", "A cor do pixel na coluna x e na linha y (0, 0 é o canto de cima à esquerda).";
    Imagem."definir" => "(x: inteiro, y: inteiro, cor: qualquer): vazio", "Pinta o pixel da coluna x e da linha y.";
    Imagem."pixels" => "(): qualquer[][]", "A matriz de cores: pixels()[y][x] é o pixel da linha y e coluna x.";
    Imagem."cinzas" => "(): inteiro[][]", "A matriz de tons de cinza (0 a 255, pela luminância), boa para exercícios de matrizes.";
    Imagem."copiar" => "(): Imagem", "Uma cópia da imagem.";
    Imagem."tonsDeCinza" => "(): Imagem", "Imagem nova em tons de cinza (luminância 0,299 R + 0,587 G + 0,114 B).";
    Imagem."negativo" => "(): Imagem", "Imagem nova com as cores invertidas (255 menos cada canal).";
    Imagem."brilho" => "(quanto: inteiro): Imagem", "Imagem nova com quanto somado a cada canal (negativo escurece), limitado a 0..255.";
    Imagem."contraste" => "(fator: real): Imagem", "Imagem nova com o contraste multiplicado pelo fator em volta do cinza médio (128).";
    Imagem."limiarizar" => "(limite: inteiro = nulo): Imagem", "Imagem preto e branco: branco onde a luminância passa do limite (128 se omitido), preto no resto.";
    Imagem."espelharHorizontal" => "(): Imagem", "Imagem nova espelhada da esquerda para a direita.";
    Imagem."espelharVertical" => "(): Imagem", "Imagem nova de cabeça para baixo.";
    Imagem."girar90" => "(vezes: inteiro = nulo): Imagem", "Imagem nova girada 90 graus no sentido horário (vezes negativo gira no anti-horário).";
    Imagem."recortar" => "(x: inteiro, y: inteiro, largura: inteiro, altura: inteiro): Imagem", "O pedaço da imagem que começa em (x, y).";
    Imagem."redimensionar" => "(largura: inteiro, altura: inteiro, modo: texto = nulo): Imagem", "Imagem nova no tamanho pedido. `modo` é \"vizinho\" (padrão, o pixel mais próximo) ou \"bilinear\" (média ponderada dos quatro vizinhos).";
    Imagem."convoluir" => "(nucleo: real[][]): Imagem", "Imagem nova com a convolução pelo núcleo (matriz de lado ímpar); as bordas repetem o pixel da beira.";
    Imagem."desfocar" => "(): Imagem", "Imagem nova desfocada (núcleo gaussiano 3 x 3).";
    Imagem."nitidez" => "(): Imagem", "Imagem nova com mais nitidez.";
    Imagem."bordas" => "(): Imagem", "Imagem nova em tons de cinza com as bordas pelo filtro de Sobel (claro onde a cor muda muito).";
    Imagem."histograma" => "(canal: texto = nulo): inteiro[]", "Quantos pixels há de cada tom de 0 a 255 (vetor de 256). `canal` é \"cinza\" (padrão), \"vermelho\", \"verde\" ou \"azul\".";
    Imagem."linha" => "(x0: inteiro, y0: inteiro, x1: inteiro, y1: inteiro, cor: qualquer, espessura: inteiro = nulo): vazio", "Desenha um segmento de reta (algoritmo de Bresenham; com espessura maior que 1, um traço dessa largura).";
    Imagem."poligono" => "(pontos: qualquer, cor: qualquer, preenchido: logico = nulo): vazio", "Desenha o polígono de vértices dados, um vetor de pares (x, y), fechando o último no primeiro. Com preenchido = verdadeiro, pinta o interior (compondo cores com transparência).";
    Imagem."retangulo" => "(x: inteiro, y: inteiro, largura: inteiro, altura: inteiro, cor: qualquer, preenchido: logico = nulo): vazio", "Desenha o contorno de um retângulo, ou ele cheio com `preenchido: verdadeiro`.";
    Imagem."circulo" => "(cx: inteiro, cy: inteiro, raio: inteiro, cor: qualquer, preenchido: logico = nulo): vazio", "Desenha um círculo (algoritmo do ponto médio), cheio com `preenchido: verdadeiro`.";
    Imagem."preencher" => "(x: inteiro, y: inteiro, cor: qualquer): vazio", "Pinta a região da mesma cor em volta de (x, y), como o balde de tinta (busca em largura).";
    Imagem."salvar" => "(caminho: texto, binario: logico = nulo): vazio", "Grava a imagem. O formato vem da extensão: .png, .ppm, .pgm ou .pbm (Netpbm em texto, ou binário com `binario: verdadeiro`).";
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
    Cor."misturar" => "(outra: qualquer, proporcao: real = nulo): Cor", "A mistura com outra cor: proporção 0 é esta, 1 é a outra (0,5 se omitida).";
    Cor."clarear" => "(fator: real = nulo): Cor", "A cor mais clara (mistura com branco, 0,2 se omitido).";
    Cor."escurecer" => "(fator: real = nulo): Cor", "A cor mais escura (mistura com preto, 0,2 se omitido).";

    // ----- gráfico: tartaruga -----
    Tartaruga."frente" => "(passos: real): vazio", "Anda para a frente, desenhando se a caneta estiver abaixada.";
    Tartaruga."tras" => "(passos: real): vazio", "Anda para trás, sem virar.";
    Tartaruga."esquerda" => "(graus: real): vazio", "Vira para a esquerda (sentido anti-horário).";
    Tartaruga."direita" => "(graus: real): vazio", "Vira para a direita (sentido horário).";
    Tartaruga."levantar" => "(): vazio", "Levanta a caneta: anda sem desenhar.";
    Tartaruga."abaixar" => "(): vazio", "Abaixa a caneta: volta a desenhar.";
    Tartaruga."cor" => "(cor: qualquer): vazio", "A cor da caneta (nome, \"#rrggbb\", tupla ou cor).";
    Tartaruga."espessura" => "(largura: real): vazio", "A largura do traço.";
    Tartaruga."irPara" => "(x: real, y: real): vazio", "Vai direto ao ponto (x, y), desenhando se a caneta estiver abaixada. O centro da tela é (0, 0) e y cresce para cima.";
    Tartaruga."apontar" => "(graus: real): vazio", "Vira para a direção dada: 0 é a direita, 90 é para cima.";
    Tartaruga."casa" => "(): vazio", "Volta ao centro, virada para a direita.";
    Tartaruga."circulo" => "(raio: real, graus: real = nulo): vazio", "Desenha um círculo (ou um arco de `graus` graus) com o centro à esquerda da tartaruga (raio negativo: à direita).";
    Tartaruga."comecarPreenchimento" => "(cor: qualquer = nulo): vazio", "Começa a guardar o caminho a preencher (com a cor dada ou a da caneta).";
    Tartaruga."terminarPreenchimento" => "(): vazio", "Preenche o caminho andado desde começarPreenchimento.";
    Tartaruga."preencher" => "(cor: qualquer, desenho: qualquer): vazio", "Executa a função `desenho` e preenche com a cor o caminho que ela fez: t.preencher(\"amarelo\", () => { t.circulo(50) }).";
    Tartaruga."escrever" => "(texto_escrito: texto, tamanho: inteiro = nulo): vazio", "Escreve um texto onde a tartaruga está.";
    Tartaruga."ponto" => "(diametro: real = nulo, cor: qualquer = nulo): vazio", "Desenha um ponto redondo onde a tartaruga está.";
    Tartaruga."posicao" => "(): (real, real)", "A posição (x, y) da tartaruga.";
    Tartaruga."direcao" => "(): real", "Para onde a tartaruga aponta, em graus (0 é a direita, 90 é para cima).";
    Tartaruga."velocidade" => "(v: inteiro): vazio", "Aceita e ignora a velocidade (o desenho sai pronto), para programas de outras tartarugas.";
    Tartaruga."fundo" => "(cor: qualquer): vazio", "A cor do fundo da tela.";
    Tartaruga."limpar" => "(): vazio", "Apaga os desenhos (a tartaruga fica onde está).";
    Tartaruga."paraSvg" => "(): texto", "O desenho em SVG.";
    Tartaruga."paraTexto" => "(): texto", "O desenho em texto, com pontos braille.";
    Tartaruga."paraImagem" => "(): Imagem", "O desenho como imagem do módulo imagens.";
    Tartaruga."salvar" => "(caminho: texto): vazio", "Grava o desenho em .svg ou .png.";
    Tartaruga."mostrar" => "(): vazio", "Mostra o desenho: no terminal, em pontos braille; no editor web, como figura.";

    // ----- gráfico: tela -----
    Tela."linha" => "(x1: real, y1: real, x2: real, y2: real, cor: qualquer = nulo, espessura: real = nulo): vazio", "Um segmento de reta de (x1, y1) a (x2, y2).";
    Tela."retangulo" => "(x: real, y: real, largura: real, altura: real, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Um retângulo com o canto de cima à esquerda em (x, y); `preenchimento` é a cor de dentro (vazio se omitido).";
    Tela."circulo" => "(cx: real, cy: real, raio: real, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Um círculo com centro em (cx, cy).";
    Tela."elipse" => "(cx: real, cy: real, rx: real, ry: real, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Uma elipse com centro em (cx, cy) e raios rx e ry.";
    Tela."poligono" => "(pontos: qualquer, cor: qualquer = nulo, preenchimento: qualquer = nulo): vazio", "Um polígono fechado pelos pontos, um vetor de tuplas (x, y).";
    Tela."texto" => "(x: real, y: real, conteudo: texto, cor: qualquer = nulo, tamanho: real = nulo): vazio", "Um texto com o começo da linha de base em (x, y).";
    Tela."ponto" => "(x: real, y: real, cor: qualquer = nulo): vazio", "Um ponto pequeno.";
    Tela."fundo" => "(cor: qualquer): vazio", "A cor do fundo.";
    Tela."limpar" => "(): vazio", "Apaga os desenhos.";
    Tela."largura" => "(): inteiro", "A largura da tela.";
    Tela."altura" => "(): inteiro", "A altura da tela.";
    Tela."paraSvg" => "(): texto", "O desenho em SVG.";
    Tela."paraTexto" => "(): texto", "O desenho em texto, com pontos braille.";
    Tela."paraImagem" => "(): Imagem", "O desenho como imagem do módulo imagens.";
    Tela."salvar" => "(caminho: texto): vazio", "Grava o desenho em .svg ou .png.";
    Tela."mostrar" => "(): vazio", "Mostra o desenho: no terminal, em pontos braille; no editor web, como figura.";

    // ----- gráfico: gráficos de dados -----
    Figura."titulo" => "(t: texto): Figura", "Põe o título e devolve o próprio gráfico (para encadear).";
    Figura."eixos" => "(x: texto, y: texto = nulo): Figura", "Os nomes dos eixos x e y.";
    Figura."legenda" => "(mostrar: qualquer = nulo): Figura", "Liga (padrão) ou desliga a legenda, ou dá os nomes das séries num vetor.";
    Figura."serie" => "(nome: texto, a: qualquer, b: qualquer = nulo): Figura", "Mais uma série: série(nome, valores) nas barras e linhas, série(nome, x, y) nas linhas e na dispersão.";
    Figura."cores" => "(cores: qualquer): Figura", "As cores das séries (ou das fatias da pizza), em ordem.";
    Figura."tamanho" => "(largura: inteiro, altura: inteiro): Figura", "O tamanho da figura SVG e PNG (640 x 400 se omitido).";
    Figura."paraSvg" => "(): texto", "O gráfico em SVG, com título, eixos, marcas e legenda.";
    Figura."paraTexto" => "(): texto", "O gráfico em texto: barras com blocos e linhas e pontos em braille.";
    Figura."paraImagem" => "(): Imagem", "O gráfico como imagem do módulo imagens (os textos ficam de fora).";
    Figura."salvar" => "(caminho: texto): vazio", "Grava o gráfico em .svg ou .png.";
    Figura."mostrar" => "(): vazio", "Mostra o gráfico: no terminal, em texto; no editor web, como figura SVG.";

    Regex."corresponde" => "(alvo: texto): logico", "Verdadeiro se o texto inteiro corresponde à expressão.";
    Regex."buscar" => "(alvo: texto): Correspondencia?", "A primeira correspondência no texto, ou nulo.";
    Regex."buscarTodos" => "(alvo: texto): Correspondencia[]", "Todas as correspondências no texto (com posições e grupos).";
    Regex."substituirTodos" => "(alvo: texto, novo_texto: qualquer): texto", "O texto com cada correspondência trocada ($1 e $<nome> no novo texto, ou uma função).";
    Regex."dividir" => "(alvo: texto): texto[]", "O texto dividido onde a expressão corresponde.";
    Regex."padrao" => "(): texto", "O texto do padrão.";
    Regex."opcoes" => "(): texto", "As opções (i, m, s).";
    Regex."nomes" => "(): texto[]", "Os nomes dos grupos nomeados.";

    Correspondencia."texto" => "(): texto", "O trecho encontrado.";
    Correspondencia."inicio" => "(): inteiro", "Onde o trecho começa (em grafemas).";
    Correspondencia."fim" => "(): inteiro", "Onde o trecho termina (exclusive).";
    Correspondencia."grupo" => "(qual: qualquer = nulo): texto?", "O grupo pelo número (0 é o trecho todo) ou pelo nome; nulo se não participou.";
    Correspondencia."grupos" => "(): qualquer[]", "Os grupos 1, 2, ... (nulo para os que não participaram).";
    Correspondencia."nomeados" => "(): dicionario<texto, qualquer>", "Dicionário com os grupos nomeados.";

    Arquivo."lerTudo" => "(): texto", "O resto do conteúdo do arquivo.";
    Arquivo."lerLinha" => "(): texto?", "A próxima linha (sem a quebra), ou nulo no fim do arquivo.";
    Arquivo."linhas" => "(): texto[]", "As linhas que faltam ler.";
    Arquivo."terminou" => "(): logico", "Verdadeiro se já leu tudo.";
    Arquivo."escrever" => "(conteudo: qualquer): vazio", "Escreve no arquivo, sem quebra de linha.";
    Arquivo."escreverLinha" => "(conteudo: qualquer = nulo): vazio", "Escreve no arquivo e quebra a linha.";
    Arquivo."finalizar" => "(): vazio", "Fecha o arquivo (o `tendo` chama automaticamente no fim do bloco).";
    Arquivo."fechar" => "(): vazio", "O mesmo que finalizar.";
    Arquivo."fechado" => "(): logico", "Verdadeiro se o arquivo já foi fechado.";
    Arquivo."caminho" => "(): texto", "O caminho do arquivo.";

    Data."ano" => "(): inteiro", "O ano.";
    Data."mes" => "(): inteiro", "O mês, de 1 a 12.";
    Data."dia" => "(): inteiro", "O dia do mês.";
    Data."hora" => "(): inteiro", "A hora, de 0 a 23.";
    Data."minuto" => "(): inteiro", "O minuto.";
    Data."segundo" => "(): inteiro", "O segundo.";
    Data."milissegundo" => "(): inteiro", "O milissegundo.";
    Data."diaDaSemana" => "(): inteiro", "O dia da semana: 0 é domingo, 6 é sábado.";
    Data."diaDoAno" => "(): inteiro", "O dia do ano: 1 é 1º de janeiro.";
    Data."nomeDoDia" => "(): texto", "O nome do dia da semana: \"segunda-feira\".";
    Data."nomeDoMes" => "(): texto", "O nome do mês: \"dezembro\".";
    Data."fuso" => "(): texto", "O fuso da data: \"UTC-3\".";
    Data."noFuso" => "(fuso: qualquer): Data", "O mesmo instante visto em outro fuso.";
    Data."formatar" => "(modelo: texto = nulo): texto",
        "A data no modelo: dd, mm, aaaa, aa, hh, mi, ss, mmmm (nome do mês), mmm, dddd (nome do dia), ddd. Padrão \"dd/mm/aaaa hh:mi:ss\".";
    Data."porExtenso" => "(): texto", "A data por extenso: \"terça-feira, 15 de dezembro de 2026\".";
    Data."paraISO" => "(): texto", "A data no formato ISO 8601: \"2026-12-15T09:30:00-03:00\".";
    Data."paraTexto" => "(): texto", "A data como dd/mm/aaaa hh:mi:ss.";
    Data."timestamp" => "(): inteiro", "Segundos desde 1/1/1970 (UTC).";
    Data."somar" => "(d: Duracao): Data", "A data depois da duração.";
    Data."somarDias" => "(dias: inteiro): Data", "A data alguns dias depois (ou antes, com número negativo).";
    Data."somarMeses" => "(meses: inteiro): Data", "A data alguns meses depois; 31/01 mais um mês dá o último dia de fevereiro.";
    Data."subtrair" => "(outro: qualquer): qualquer", "Com uma data, a duração entre as duas; com uma duração, a data antes dela.";
    Data."comparar" => "(outra: qualquer): inteiro", "Negativo se for antes da outra, zero se for o mesmo instante, positivo se depois.";
    Data."eBissexto" => "(): logico", "Verdadeiro se o ano da data é bissexto.";

    Duracao."emDias" => "(): real", "A duração em dias.";
    Duracao."emHoras" => "(): real", "A duração em horas.";
    Duracao."emMinutos" => "(): real", "A duração em minutos.";
    Duracao."emSegundos" => "(): real", "A duração em segundos.";
    Duracao."emMilissegundos" => "(): inteiro", "A duração em milissegundos.";
    Duracao."somar" => "(outra: Duracao): Duracao", "A soma de duas durações.";
    Duracao."subtrair" => "(outra: Duracao): Duracao", "A diferença entre duas durações.";
    Duracao."multiplicar" => "(fator: real): Duracao", "A duração multiplicada pelo número.";
    Duracao."formatar" => "(): texto", "A duração como relógio: \"01:30:00\" (com dias: \"2d 01:30:00\").";
    Duracao."paraTexto" => "(): texto", "A duração por extenso: \"1 hora e 30 minutos\".";

    Cronometro."parar" => "(): vazio", "Pausa o cronômetro.";
    Cronometro."continuar" => "(): vazio", "Volta a contar depois de parar.";
    Cronometro."zerar" => "(): vazio", "Volta o tempo para zero.";
    Cronometro."decorrido" => "(): Duracao", "O tempo contado, como duração.";
    Cronometro."milissegundos" => "(): inteiro", "O tempo contado em milissegundos.";
    Cronometro."segundos" => "(): real", "O tempo contado em segundos.";
    Cronometro."rodando" => "(): logico", "Verdadeiro se está contando.";

    Fracao."numerador" => "(): inteiro", "O numerador (com o sinal da fração).";
    Fracao."denominador" => "(): inteiro", "O denominador (sempre positivo).";
    Fracao."somar" => "(outra: qualquer): Fracao", "A soma com outra fração ou inteiro, simplificada.";
    Fracao."subtrair" => "(outra: qualquer): Fracao", "A diferença com outra fração ou inteiro.";
    Fracao."multiplicar" => "(outra: qualquer): Fracao", "O produto com outra fração ou inteiro.";
    Fracao."dividir" => "(outra: qualquer): Fracao", "O quociente por outra fração ou inteiro.";
    Fracao."inverso" => "(): Fracao", "A fração de cabeça para baixo.";
    Fracao."paraReal" => "(): real", "O valor como real: 3/4 dá 0.75.";
    Fracao."paraTexto" => "(): texto", "A fração em texto: \"3/4\".";
    Fracao."misto" => "(): texto", "Como número misto: 7/4 dá \"1 3/4\".";
    Fracao."comparar" => "(outra: qualquer): inteiro", "Negativo se for menor que a outra, zero se igual, positivo se maior.";

    Resposta."texto" => "(): texto", "O corpo da resposta como texto.";
    Resposta."json" => "(): qualquer", "O corpo lido como JSON (dicionários e vetores). Falha com E3072 se não for JSON.";
    Resposta."cabecalho" => "(nome: texto): texto?", "O valor de um cabeçalho da resposta, sem diferença entre maiúsculas e minúsculas no nome; nulo se não veio.";

    Conexao."escrever" => "(conteudo: qualquer): vazio", "Manda o conteúdo (como texto, em UTF-8) pela conexão.";
    Conexao."escreverLinha" => "(conteudo: qualquer = nulo): vazio", "Manda o conteúdo e uma quebra de linha.";
    Conexao."ler" => "(maximo: inteiro = nulo): texto", "Lê o que já chegou (até `maximo` bytes, 4096 se omitido), esperando se ainda não chegou nada; texto vazio quando o outro lado fechou.";
    Conexao."lerLinha" => "(): texto?", "Lê até a próxima quebra de linha (que não entra no resultado); nulo quando o outro lado fechou.";
    Conexao."lerTudo" => "(): texto", "Lê até o outro lado fechar a conexão.";
    Conexao."tempoLimite" => "(milissegundos: inteiro = nulo): vazio", "Quanto cada leitura ou escrita pode esperar (sem limite se omitido); passar dele dá E3085.";
    Conexao."remoto" => "(): texto", "O endereço e a porta do outro lado: \"127.0.0.1:50312\".";
    Conexao."local" => "(): texto", "O endereço e a porta deste lado.";
    Conexao."fechar" => "(): vazio", "Fecha a conexão.";
    Conexao."finalizar" => "(): vazio", "O mesmo que fechar (o `tendo` chama automaticamente no fim do bloco).";
    Conexao."fechada" => "(): logico", "Verdadeiro se a conexão já foi fechada.";

    Servidor."aceitar" => "(): Conexao", "Espera alguém conectar e devolve a conexão.";
    Servidor."porta" => "(): inteiro", "A porta ouvida.";
    Servidor."fechar" => "(): vazio", "Para de ouvir a porta.";
    Servidor."finalizar" => "(): vazio", "O mesmo que fechar (para o `tendo`).";

    ClienteHttp."obter" => "(caminho: texto = nulo, cabecalhos: qualquer = nulo): Resposta", "GET na URL base mais o caminho.";
    ClienteHttp."enviar" => "(caminho: texto = nulo, corpo: qualquer = nulo, cabecalhos: qualquer = nulo): Resposta", "POST na URL base mais o caminho.";
    ClienteHttp."atualizar" => "(caminho: texto = nulo, corpo: qualquer = nulo, cabecalhos: qualquer = nulo): Resposta", "PUT na URL base mais o caminho.";
    ClienteHttp."modificar" => "(caminho: texto = nulo, corpo: qualquer = nulo, cabecalhos: qualquer = nulo): Resposta", "PATCH na URL base mais o caminho.";
    ClienteHttp."remover" => "(caminho: texto = nulo, cabecalhos: qualquer = nulo): Resposta", "DELETE na URL base mais o caminho.";
    ClienteHttp."cabecalho" => "(nome: texto, valor: texto): vazio", "Acrescenta um cabeçalho mandado em todas as requisições do cliente.";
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

/// Campos que um objeto nativo expõe sem parênteses (`resposta.estado`),
/// com o tipo de cada um, na ordem em que o autocompletar os mostra.
pub fn campos_nativos(receptor: Receptor) -> Vec<(&'static str, crate::tipos::Tipo)> {
    use crate::tipos::Tipo;
    match receptor {
        Receptor::Resposta => vec![
            ("estado", Tipo::Inteiro),
            ("mensagem", Tipo::Texto),
            ("ok", Tipo::Logico),
            ("url", Tipo::Texto),
            ("corpo", Tipo::Texto),
            (
                "cabecalhos",
                Tipo::Dicionario(Box::new(Tipo::Texto), Box::new(Tipo::Texto)),
            ),
        ],
        _ => Vec::new(),
    }
}

/// O tipo do campo `nome` de um objeto nativo, se ele existir.
pub fn campo_nativo(receptor: Receptor, nome: &str) -> Option<crate::tipos::Tipo> {
    campos_nativos(receptor)
        .into_iter()
        .find(|(n, _)| gandr_diagnosticos::sem_acentos(n) == gandr_diagnosticos::sem_acentos(nome))
        .map(|(_, t)| t)
}
