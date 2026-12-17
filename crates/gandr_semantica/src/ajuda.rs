//! Ajuda embutida: `ajuda(x)` no programa e `gandr ajuda NOME` na linha de comando.
//!
//! O texto vem das mesmas descrições que o verificador usa (as assinaturas e
//! descrições de `nativas.rs`), de um catálogo curto de palavras-chave e tipos
//! e, para as classes e funções do aluno, do que o verificador descobriu
//! (campos, métodos, tipos) mais os comentários de documentação (`///`).

use crate::nativas::{metodos_de, Receptor, ESPACOS, METODOS, MODULOS_PADRAO, NATIVAS};
use crate::verificador::{Contexto, InfoMetodo};
use gandr_diagnosticos::{mais_parecido, sem_acentos, CAMPOS_ERRO, CLASSES_ERRO};
use gandr_sintaxe::ast::{documentacao_em, Documentacao, TipoClasse, Visibilidade};

mod embutidos;

/// Marca, no início de um texto, a ajuda já pronta que o compilador embutiu
/// na chamada `ajuda(Classe)` (classes e funções do programa).
pub const MARCA: char = '\u{1}';

/// Uma palavra-chave: explicação curta e um exemplo.
pub struct PalavraChave {
    pub palavra: &'static str,
    /// Outras formas aceitas (sem acento, infinitivo).
    pub outras: &'static [&'static str],
    pub explicacao: &'static str,
    pub exemplo: &'static str,
}

macro_rules! palavras {
    ($( $p:literal $([$($o:literal),*])? => $exp:literal, $ex:literal; )*) => {
        pub static PALAVRAS: &[PalavraChave] = &[
            $( PalavraChave { palavra: $p, outras: &[$($($o),*)?], explicacao: $exp, exemplo: $ex }, )*
        ];
    };
}

palavras! {
    "var" ["variavel"] => "Declara uma variável. O tipo pode ser escrito ou deduzido do valor.",
        "var idade: inteiro = 20;\nvar nome = \"Ana\";";
    "const" ["constante", "fixo"] => "Declara uma constante: o valor não pode mudar depois.",
        "const PI = 3.14159;";
    "função" ["funcao"] => "Declara uma função (com nome) ou cria uma função anônima.",
        "funcao dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\nvar triplo = (x) => x * 3;";
    "retorna" ["retornar"] => "Termina a função e devolve um valor para quem chamou.",
        "funcao maior(a: inteiro, b: inteiro): inteiro {\n    se a > b { retorna a; }\n    retorna b;\n}";
    "produzir" => "Num gerador, entrega um item e pausa a função até `para cada` pedir o próximo. A função devolve `Iteravel<T>`.",
        "funcao pares(n: inteiro): Iteravel<inteiro> {\n    para i de 0 ate n { produzir i * 2; }\n}\npara cada p em pares(3) { escreva(p); }";
    "se" => "Executa o bloco só se a condição for verdadeira. Pode ter `senao` e `senao se`.",
        "se nota >= 7 {\n    escreva(\"aprovado\");\n} senao {\n    escreva(\"reprovado\");\n}";
    "senão" ["senao"] => "Parte do `se` que executa quando a condição é falsa.",
        "se x > 0 { escreva(\"positivo\"); } senao se x < 0 { escreva(\"negativo\"); } senao { escreva(\"zero\"); }";
    "então" ["entao"] => "Abre o bloco do `se` no estilo do VisuAlg, fechado com `fimse` (as chaves também valem).",
        "se nota >= 7 entao\n    escreva(\"aprovado\");\nsenao\n    escreva(\"reprovado\");\nfimse";
    "fimse" => "Fecha o `se ... entao` no estilo do VisuAlg.",
        "se x > 0 entao\n    escreva(\"positivo\");\nfimse";
    "fimpara" => "Fecha o `para ... faca` no estilo do VisuAlg.",
        "para i de 1 ate 3 faca\n    escreva(i);\nfimpara";
    "fimenquanto" => "Fecha o `enquanto ... faca` no estilo do VisuAlg.",
        "var i = 0;\nenquanto i < 3 faca\n    i += 1;\nfimenquanto";
    "fimescolha" => "Fecha o `escolha` no estilo do VisuAlg, sem chaves.",
        "escolha dia\n    caso 1\n        escreva(\"domingo\");\n    outrocaso\n        escreva(\"outro dia\");\nfimescolha";
    "enquanto" => "Repete o bloco enquanto a condição for verdadeira (testa antes de cada volta).",
        "var i = 0;\nenquanto i < 3 {\n    escreva(i);\n    i += 1;\n}";
    "fazer" ["faça", "faca"] => "Repete o bloco e testa a condição no fim: o bloco roda pelo menos uma vez. Depois de `para` e `enquanto`, abre o corpo no estilo do VisuAlg (`para i de 1 até 3 faça ... fimpara`).",
        "var x = 0;\nfazer {\n    x = leia.inteiro(\"valor: \");\n} enquanto x < 0;";
    "repita" ["repetir"] => "Repete o bloco até a condição ficar verdadeira (testa no fim). Sem chaves, como no VisuAlg: `repita ... ate condicao`.",
        "var i = 0;\nrepita {\n    i += 1;\n} ate i == 5;";
    "até" ["ate"] => "Fim do `para i de A até B` (incluído) e condição de parada do `repita`.",
        "para i de 1 ate 10 { escreva(i); }";
    "para" => "Repete para cada número de um intervalo ou para cada elemento de uma coleção.",
        "para i de 1 ate 10 passo 2 { escreva(i); }\npara cada nome em nomes { escreva(nome); }";
    "cada" => "Usado em `para cada x em colecao`: percorre os elementos.",
        "para cada (chave, valor) em notas { escreva(chave, valor); }";
    "em" => "Percorre uma coleção no `para` e testa pertinência numa expressão.",
        "para x em [1, 2, 3] { escreva(x); }\nse 3 em v { escreva(\"tem 3\"); }";
    "de" => "Começo do `para i de A ate B` e origem do `importar { ... } de modulo`.",
        "para i de 0 ate 9 { }\nimportar { raiz } de matematica;";
    "passo" => "Quanto o `para` soma ao contador a cada volta (1 se omitido; pode ser negativo).",
        "para i de 10 ate 0 passo -2 { escreva(i); }";
    "escolha" ["escolher"] => "Compara um valor com vários casos e executa o primeiro que casar.",
        "escolha dia {\n    caso 1, 7: escreva(\"fim de semana\");\n    caso 2..=6: escreva(\"dia útil\");\n    padrão: escreva(\"inválido\");\n}";
    "caso" => "Um ramo do `escolha`: valores, intervalos ou variantes de enumeração.",
        "escolha resposta {\n    caso \"s\", \"S\": escreva(\"sim\");\n    padrão: escreva(\"não\");\n}";
    "padrão" ["padrao", "outrocaso"] => "Ramo do `escolha` que executa quando nenhum caso casou (`outrocaso` no estilo do VisuAlg).",
        "escolha x {\n    caso 1: escreva(\"um\");\n    padrão: escreva(\"outro\");\n}";
    "sustar" => "Sai do laço imediatamente (o `break` de outras linguagens).",
        "para cada x em v {\n    se x < 0 { sustar; }\n}";
    "continua" ["continuar"] => "Pula o resto desta volta do laço e vai para a próxima.",
        "para i de 1 ate 10 {\n    se i % 2 == 0 { continua; }\n    escreva(i);\n}";
    "verdadeiro" => "Valor lógico verdadeiro.", "var pronto = verdadeiro;";
    "falso" => "Valor lógico falso.", "var pronto = falso;";
    "nulo" => "Ausência de valor. Só cabe em tipos opcionais (`T?`).",
        "var achado: inteiro? = nulo;\nescreva(achado ?? 0);";
    "e" => "E lógico: verdadeiro se os dois lados forem verdadeiros (o segundo só é avaliado se preciso).",
        "se idade >= 18 e temCarteira { escreva(\"pode dirigir\"); }";
    "ou" => "Ou lógico: verdadeiro se algum lado for verdadeiro.",
        "se dia == 1 ou dia == 7 { escreva(\"fim de semana\"); }";
    "não" ["nao"] => "Negação lógica. Também forma `não em`, `não contém` e `não é`.",
        "se nao lista.vazio() { escreva(lista[0]); }";
    "contém" ["contem"] => "Testa se uma coleção ou texto contém um elemento.",
        "se nomes contem \"Ana\" { escreva(\"achei\"); }";
    "é" => "Testa o tipo de um valor (`x é Tipo`, `x nao é Tipo`).",
        "se forma é Circulo { escreva(forma.raio); }";
    "tipo de" => "Devolve o nome do tipo de um valor, como texto.",
        "escreva(tipo de 3.5);   // real";
    "asserção" ["assercao"] => "Para o programa com erro se a condição for falsa.",
        "asserção total >= 0, \"o total não pode ser negativo\";";
    "classe" => "Declara uma classe: campos (dados) e métodos (comportamento).",
        "classe Conta {\n    privado saldo: real = 0;\n    depositar(valor: real) { isto.saldo += valor; }\n}";
    "interface" => "Declara um contrato: métodos que as classes que a implementam precisam ter.",
        "interface Forma {\n    area(): real;\n}";
    "registro" => "Classe só de dados, imutável, com igualdade por valor.",
        "registro Ponto { x: real, y: real }\nvar p = novo Ponto(1, 2);";
    "enumeração" ["enumeracao"] => "Tipo com um conjunto fixo de variantes, que podem carregar dados.",
        "enumeração Cor { Vermelho, Verde, Azul }";
    "mescla" => "Grupo de métodos que várias classes podem incluir (`classe A mescla M`).",
        "mescla Saudável {\n    saudar() { escreva(\"olá\"); }\n}";
    "extensão" ["extensao"] => "Acrescenta métodos a um tipo que já existe.",
        "extensão texto {\n    gritar(): texto { retorna isto.maiusculo() + \"!\"; }\n}";
    "novo" => "Cria um objeto de uma classe, chamando o construtor.",
        "var c = novo Conta(\"Ana\");";
    "isto" => "Dentro de um método, o objeto cujo método está rodando.",
        "classe Conta {\n    saldo: real = 0;\n    depositar(valor: real) { isto.saldo += valor; }\n}";
    "super" => "Chama a versão da classe mãe de um método ou construtor.",
        "classe Cachorro herda Animal {\n    construtor(nome: texto) { super.construtor(nome); }\n}";
    "herda" => "Diz de qual classe mãe a classe herda campos e métodos.",
        "classe Cachorro herda Animal { }";
    "implementa" => "Diz quais interfaces a classe cumpre.",
        "classe Quadrado implementa Forma {\n    lado: real = 1;\n    area(): real { retorna isto.lado * isto.lado; }\n}";
    "construtor" => "Método que prepara um objeto novo; roda no `novo`.",
        "classe Conta {\n    titular: texto;\n    construtor(titular: texto) { isto.titular = titular; }\n}";
    "público" ["publico"] => "Membro visível em qualquer lugar (é o padrão).", "classe Conta {\n    público titular: texto = \"\";\n}";
    "privado" => "Membro visível só dentro da própria classe.", "classe Conta {\n    privado saldo: real = 0;\n}";
    "protegido" => "Membro visível na classe e nas classes filhas.", "classe Conta {\n    protegido nivel: inteiro = 1;\n}";
    "estático" ["estatico"] => "Membro da classe, não de cada objeto.",
        "classe Conta {\n    estatico total: inteiro = 0;\n}\nescreva(Conta.total);";
    "abstrata" ["abstrato"] => "Classe que não pode ser criada com `novo`, ou método sem corpo que as filhas precisam escrever.",
        "classe abstrata Forma {\n    abstrato area(): real;\n}";
    "final" => "Classe que não pode ter filhas, ou método que as filhas não podem redefinir.",
        "classe final Moeda { }";
    "operador" => "Redefine um operador para objetos da classe.",
        "registro Vetor2 {\n    x: real, y: real;\n    operador +(o: Vetor2): Vetor2 { retorna novo Vetor2(isto.x + o.x, isto.y + o.y); }\n}";
    "obter" => "Acessor: um campo calculado, lido como se fosse campo.",
        "classe Conta {\n    privado saldo: real = 0;\n    obter saldoAtual: real { retorna isto.saldo; }\n}";
    "definir" => "Acessor de escrita: roda quando alguém atribui ao campo.",
        "classe Conta {\n    privado lim: real = 0;\n    obter limite: real { retorna isto.lim; }\n    definir limite(v: real) { se v >= 0 { isto.lim = v; } }\n}";
    "tente" ["tentar"] => "Executa um bloco e, se acontecer um erro, desvia para o `pegue`.",
        "tente {\n    var n = inteiro(leia());\n} pegue (erro: ErroDeConversão) {\n    escreva(\"não é número\");\n}";
    "pegue" ["pegar"] => "Trata um erro lançado dentro do `tente`.",
        "tente { usar(); } pegue (erro) { escreva(erro.mensagem); }";
    "finalmente" => "Bloco do `tente` que sempre roda, com ou sem erro.",
        "tente { usar(); } finalmente { fechar(); }";
    "falhar" => "Lança um erro.", "falhar ErroDeValor(\"valor inválido\");";
    "tendo" => "Usa um recurso e chama `finalizar()` dele no fim, mesmo com erro.",
        "tendo novo Conexão(\"banco\") como c {\n    c.enviar(\"olá\");\n}   // c.finalizar() roda no fim";
    "como" => "Dá outro nome numa importação ou no `tendo`.",
        "importar tudo como m de matematica;";
    "importar" => "Traz nomes de outro arquivo ou de um módulo padrão.",
        "importar { raiz, pi } de matematica;\nimportar \"geometria.gandr\";";
    "exportar" => "Torna uma declaração visível para quem importar o arquivo.",
        "exportar função área(r: real): real { retorna 3.14 * r * r; }";
    "tudo" => "Importa todos os nomes exportados por um módulo.",
        "importar tudo como g de geometria;";
    "medir" => "Roda o bloco e devolve um registro `Medicao` com o que ele fez: comparações, trocas, atribuições, acessos, chamadas, alocações, passos e tempo (ms).",
        "var r = medir {\n    v.ordenar();\n};\nescreva(r.comparacoes, r.trocas, r.passos);";
    "contar operações" ["contar"] => "Roda o bloco para cada tamanho, escreve a tabela n x operações com um gráfico de barras e estima a ordem de crescimento.",
        "contar operações(n) para n em [100, 1000, 10000] {\n    buscaLinear(gerarVetor(n), -1);\n}";
    "#nível" ["nivel", "nível"] => "Diretiva do topo do arquivo: escolhe o nível da disciplina (algoritmos1, algoritmos2, poo, estruturas, completo).",
        "#nível algoritmos1";
    "#dicas" ["dicas"] => "Diretiva do topo do arquivo: liga ou desliga dicas pedagógicas pelo código, ou muda a gravidade delas (erro ou aviso).",
        "#dicas desligar D0003, D0009\n#dicas ligar D0009\n#dicas erro W0101";
    "#formas" ["formas"] => "Diretiva do topo do arquivo: aceita só a forma imperativa das palavras (retorna, escolha, tente), só a infinitiva (retornar, escolher, tentar) ou as duas (ambas, o padrão).",
        "#formas imperativa";
    "@pura" ["pura"] => "Decorador de função ou método: o verificador recusa mudar variáveis de fora, alterar o conteúdo dos parâmetros, escrever, ler e depender do relógio ou de sorteio.",
        "@pura\nfunção dobro(x: inteiro): inteiro { retorna x * 2; }";
    "@complexidade" => "Decorador de função ou método: anota a complexidade (notação O entre aspas), que aparece na `ajuda` da função.",
        "@complexidade(\"O(n)\")\nfunção soma(v: inteiro[]): inteiro { retorna v.somar(); }";
    "@visualizar" ["visualizar"] => "Decorador de classe: diz como `desenhar`, `memoria()`, o passo a passo e o painel Memória desenham os objetos da classe (pilha, fila, deque, lista, lista_dupla, árvore, heap, tabela_hash, grafo, união_busca, matriz ou nó). As opções nomeadas trocam os nomes dos campos.",
        "@visualizar(como: \"lista\", inicio: \"primeiro\")\nclasse Lista {\n    primeiro: Nó? = nulo;\n}";
    "@limiteTempo" ["limiteTempo"] => "Decorador de teste: no `gandr testar`, o teste falha se o corpo levar mais do que o limite (\"2s\", \"500ms\" ou um número de segundos).",
        "@teste\n@limiteTempo(\"1s\")\nfunção ordena() { afirmar.igual(ordenado([2, 1]), [1, 2]); }";
}

/// Tipos embutidos: explicação e exemplo. O receptor (se houver) lista os métodos.
struct TipoAjuda {
    nome: &'static str,
    outras: &'static [&'static str],
    receptor: Option<Receptor>,
    explicacao: &'static str,
    exemplo: &'static str,
}

static TIPOS: &[TipoAjuda] = &[
    TipoAjuda { nome: "inteiro", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Número inteiro de 64 bits, com sinal. Estouro é erro (E3001). Também é a função que converte para inteiro.",
        exemplo: "var idade: inteiro = 20;\nvar n = inteiro(\"42\");" },
    TipoAjuda { nome: "real", outras: &["número", "numero"], receptor: Some(Receptor::Real),
        explicacao: "Número com parte fracionária (ponto flutuante de 64 bits). Com um lado real, `/` dá real; entre dois inteiros é a divisão inteira, como em C# e Java. Também é a função que converte para real.",
        exemplo: "var media: real = 7.5;\nescreva(10 / 4);   // 2.5" },
    TipoAjuda { nome: "inteiroGrande", outras: &["longo", "inteirogrande"], receptor: None,
        explicacao: "Inteiro sem limite de tamanho; o literal leva o sufixo g (10g). Mistura com inteiro (que vira inteiroGrande), mas não com real. `/` e `%` ficam inteiros. `longo` é apelido. Também é a função que converte.",
        exemplo: "var f: inteiroGrande = 1;\npara i em 1..=30 { f = f * i; }\nescreva(f, 2g ** 100);" },
    TipoAjuda { nome: "decimal", outras: &[], receptor: None,
        explicacao: "Número exato com até 28 dígitos, bom para dinheiro: 0.1 + 0.2 dá exatamente 0.3. Mistura com inteiro, mas não com real; crie com decimal(\"19.90\"). As casas aparecem como foram escritas e a divisão arredonda a 28 dígitos. Também é a função que converte.",
        exemplo: "var preco = decimal(\"19.90\");\nescreva(preco * 3);   // 59.70" },
    TipoAjuda { nome: "int", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 32 bits do C# e do Java, de -2147483648 a 2147483647. No Gandr é um inteiro conferido: uma constante fora da faixa é erro de compilação (E2105) e um valor calculado que não cabe para o programa (E3026), como o C# num bloco `checked`. int.máximo e int.mínimo dão os limites; int(x) converte.",
        exemplo: "var idade: int = 20;\nescreva(int.maximo);   // 2147483647" },
    TipoAjuda { nome: "long", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 64 bits do C# e do Java: o próprio inteiro do Gandr, com a mesma faixa e o mesmo erro de estouro (E3001).",
        exemplo: "var populacao: long = 8000000000;" },
    TipoAjuda { nome: "short", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 16 bits do C# e do Java, de -32768 a 32767. Guardar um valor fora da faixa para o programa com E3026.",
        exemplo: "var ano: short = 2026;\nano += 1;" },
    TipoAjuda { nome: "byte", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 8 bits sem sinal do C#, de 0 a 255 (no Java o byte vai de -128 a 127; o tradutor para Java usa short). Bom para cores e bytes de arquivos. Guardar 256 para o programa com E3026 em vez de virar 0.",
        exemplo: "var vermelho: byte = 255;\nvar pixels: byte[] = [0, 128, 255];" },
    TipoAjuda { nome: "sbyte", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 8 bits com sinal do C#, de -128 a 127 (o byte do Java).",
        exemplo: "var ajuste: sbyte = -5;" },
    TipoAjuda { nome: "ushort", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 16 bits sem sinal do C#, de 0 a 65535.",
        exemplo: "var porta: ushort = 8080;" },
    TipoAjuda { nome: "uint", outras: &[], receptor: Some(Receptor::Inteiro),
        explicacao: "Inteiro de 32 bits sem sinal do C#, de 0 a 4294967295. Um valor negativo para o programa com E3026.",
        exemplo: "var visitas: uint = 0;\nvisitas++;" },
    TipoAjuda { nome: "float", outras: &[], receptor: Some(Receptor::Real),
        explicacao: "Real de 32 bits do C# e do Java, até cerca de 3.4e38 com uns 7 dígitos. O Gandr guarda o valor com a precisão do real, avisa (W0114) quando um literal tem mais casas do que o float guarda e para com E3026 quando o valor passa da faixa.",
        exemplo: "var altura: float = 1.75;\nescreva(float.maximo);" },
    TipoAjuda { nome: "double", outras: &[], receptor: Some(Receptor::Real),
        explicacao: "Real de 64 bits do C# e do Java: o próprio real do Gandr.",
        exemplo: "var media: double = 7.5;" },
    TipoAjuda { nome: "lógico", outras: &["logico"], receptor: None,
        explicacao: "verdadeiro ou falso. Condições de `se` e `enquanto` precisam ser lógicas.",
        exemplo: "var aprovado: logico = nota >= 7;" },
    TipoAjuda { nome: "caractere", outras: &[], receptor: Some(Receptor::Caractere),
        explicacao: "Um único símbolo, escrito entre crases.",
        exemplo: "var letra: caractere = `a`;\nescreva(letra.maiusculo());" },
    TipoAjuda { nome: "texto", outras: &[], receptor: Some(Receptor::Texto),
        explicacao: "Sequência de caracteres, imutável, entre aspas. Aceita interpolação: \"Olá, ${nome}\". Também é a função que converte qualquer valor em texto.",
        exemplo: "var nome = \"Ana\";\nescreva(nome.maiusculo(), nome.tamanho());" },
    TipoAjuda { nome: "vetor", outras: &[], receptor: Some(Receptor::Vetor),
        explicacao: "Lista de elementos do mesmo tipo, com posições a partir de 0. Escrito `T[]` nas anotações. Também é a função vetor(tamanho, valor).",
        exemplo: "var v: inteiro[] = [5, 3, 8];\nv.adicionar(1);\nescreva(v[0], v.tamanho());" },
    TipoAjuda { nome: "dicionário", outras: &["dicionario"], receptor: Some(Receptor::Dicionario),
        explicacao: "Pares chave e valor, na ordem de inserção.",
        exemplo: "var notas = {\"Ana\": 9, \"Rui\": 7};\nnotas[\"Bia\"] = 8;" },
    TipoAjuda { nome: "conjunto", outras: &[], receptor: Some(Receptor::Conjunto),
        explicacao: "Coleção sem repetições, escrita #{...}.",
        exemplo: "var c = #{1, 2, 3};\nc.adicionar(2);   // nada muda" },
    TipoAjuda { nome: "tupla", outras: &[], receptor: Some(Receptor::Tupla),
        explicacao: "Grupo fixo de valores, que podem ter tipos diferentes. Acesso por posição (t.0, t.1) ou pelo nome ordinal (t.primeiro, t.segundo, até t.décimo).",
        exemplo: "var p = (\"Ana\", 20);\nescreva(p.0, p.1);" },
    TipoAjuda { nome: "intervalo", outras: &[], receptor: Some(Receptor::Intervalo),
        explicacao: "Sequência de inteiros: 1..10 (sem o 10) ou 1..=10 (com o 10).",
        exemplo: "para i em 0..5 { escreva(i); }" },
    TipoAjuda { nome: "qualquer", outras: &[], receptor: None,
        explicacao: "Desliga a verificação de tipos para o valor; os erros só aparecem na execução.",
        exemplo: "var x: qualquer = 3;\nx = \"agora texto\";" },
    TipoAjuda { nome: "vazio", outras: &[], receptor: None,
        explicacao: "Tipo de retorno de uma função que não devolve valor.",
        exemplo: "funcao saudar(): vazio { escreva(\"oi\"); }" },
];

fn igual(a: &str, b: &str) -> bool {
    sem_acentos(a).to_lowercase() == sem_acentos(b).to_lowercase()
}

fn recuar(texto: &str, espacos: usize) -> String {
    let r = " ".repeat(espacos);
    texto
        .lines()
        .map(|l| {
            if l.is_empty() {
                String::new()
            } else {
                format!("{r}{l}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn receptor_por_nome(nome: &str) -> Option<Receptor> {
    Receptor::TODOS
        .into_iter()
        .find(|r| igual(r.nome(), nome))
        // os apelidos (`byte`, `float`...) têm os métodos do tipo que representam
        .or_else(|| {
            TIPOS
                .iter()
                .find(|t| igual(t.nome, nome) || t.outras.iter().any(|o| igual(o, nome)))
                .and_then(|t| t.receptor)
        })
}

fn texto_palavra(p: &PalavraChave) -> String {
    let mut s = format!("{} (palavra-chave)\n  {}\n", p.palavra, p.explicacao);
    if !p.outras.is_empty() {
        let outras: Vec<&str> = p
            .outras
            .iter()
            .copied()
            .filter(|o| sem_acentos(o) != sem_acentos(p.palavra.trim_start_matches('#')))
            .collect();
        if !outras.is_empty() {
            s.push_str(&format!("  Também se escreve: {}\n", outras.join(", ")));
        }
    }
    s.push_str("  Exemplo:\n");
    s.push_str(&recuar(p.exemplo, 4));
    s
}

fn texto_tipo(t: &TipoAjuda) -> String {
    let mut s = format!(
        "{} (tipo)\n  {}\n  Exemplo:\n{}",
        t.nome,
        t.explicacao,
        recuar(t.exemplo, 4)
    );
    if let Some(r) = t.receptor {
        let nomes: Vec<&str> = metodos_de(r).map(|m| m.nome).collect();
        if !nomes.is_empty() {
            s.push_str(&format!(
                "\n  Métodos: {}\n  Veja um deles com ajuda(\"{}.{}\").",
                nomes.join(", "),
                t.nome,
                nomes[0]
            ));
        }
    }
    s
}

fn texto_nativa(i: usize) -> String {
    let n = &NATIVAS[i];
    let mut s = if let Some(t) = n.assinatura.strip_prefix(':') {
        format!("{}: {} (constante)\n", n.nome, t.trim())
    } else {
        format!("{}{} (função)\n", n.nome, n.assinatura)
    };
    s.push_str(&format!("  {}", n.descricao));
    if let Some((m, _)) = n.nome.split_once('.') {
        if MODULOS_PADRAO.contains(&m) {
            s.push_str(&format!(
                "\n  Do módulo `{m}`: importar {{ {} }} de {m}",
                n.nome.split_once('.').map(|x| x.1).unwrap_or(n.nome)
            ));
        }
    }
    s
}

fn texto_metodo(i: usize) -> String {
    let m = &METODOS[i];
    format!(
        "{}.{}{} (método de {})\n  {}",
        m.receptor.nome(),
        m.nome,
        m.assinatura,
        m.receptor.nome(),
        m.descricao
    )
}

/// Uma frase sobre o módulo, quando o nome das funções não basta.
fn descricao_modulo(nome: &str) -> Option<&'static str> {
    Some(match nome {
        "rede" => "Cliente HTTP (http feito pelo próprio Gandr, https pelo programa curl), conexões TCP e um servidor HTTP mínimo. O corretor, os testes e o editor web recusam a rede (E3064).",
        "estatistica" => "Estatística descritiva, correlação, regressão linear e as distribuições normal, binomial e de Poisson. As funções amostrais dividem por n - 1; passe população: verdadeiro para dividir por n.",
        "cripto" => "Resumos (md5, sha1, sha256, sha512), HMAC, PBKDF2, AES-256-GCM, base64 e hexadecimal, feitos à mão. As cifras clássicas (César, Vigenère, Atbash, transposição, XOR, menino do Acre) e o RSA de brinquedo são didáticos: servem para aprender, nunca para proteger segredos.",
        "brasil" => "Documentos (CPF, CNPJ, também o alfanumérico, CNH, PIS, título, RENAVAM, processo), CEP, telefone, placas, boleto, moeda em real, números por extenso, estados e regiões, feriados nacionais e dias úteis.",
        _ => return None,
    })
}

fn texto_modulo(nome: &str) -> String {
    let prefixo = format!("{nome}.");
    let nomes: Vec<&str> = NATIVAS
        .iter()
        .filter_map(|n| n.nome.strip_prefix(&prefixo))
        .collect();
    let mut s = format!("{nome} (módulo padrão)\n");
    if let Some(d) = descricao_modulo(nome) {
        s.push_str(&format!("  {d}\n"));
    }
    if MODULOS_PADRAO.contains(&nome) {
        let exemplo = nomes.first().copied().unwrap_or("algo");
        s.push_str(&format!(
            "  Use depois de importar: importar {{ {exemplo} }} de {nome}, ou importar {nome} e escreva {nome}.{exemplo}.\n"
        ));
    } else {
        s.push_str(&format!(
            "  Sempre disponível, sem importar: {nome}.{}.\n",
            nomes.first().copied().unwrap_or("algo")
        ));
    }
    s.push_str(&format!("  Conteúdo: {}", nomes.join(", ")));
    s
}

fn texto_classe_embutida(nome: &str) -> Option<String> {
    if let Some((n, pai)) = CLASSES_ERRO.iter().find(|(n, _)| igual(n, nome)) {
        let mut s = format!("{n} (classe de erro embutida)\n");
        if pai.is_empty() {
            s.push_str(
                "  A classe mãe de todos os erros. Classes de erro do programa herdam dela.\n",
            );
        } else {
            s.push_str(&format!("  Herda de {pai}.\n"));
        }
        s.push_str(&format!("  Campos: {}\n", CAMPOS_ERRO.join(", ")));
        s.push_str(&format!(
            "  Exemplo:\n    falhar {n}(\"mensagem\");\n    tente {{ ... }} pegue (e: {n}) {{ escreva(e.mensagem); }}"
        ));
        return Some(s);
    }
    let (n, desc, campos): (&str, &str, &[&str]) = match sem_acentos(nome).to_lowercase().as_str()
    {
        "medicao" => (
            "Medicao",
            "Registro devolvido por `medir { }`. Os contadores são inteiros e `tempo` é em milissegundos (real).",
            gandr_diagnosticos::CAMPOS_MEDICAO,
        ),
        "reflexao" => (
            "Reflexao",
            "Registro devolvido por `refletir(valor)`, com a descrição da classe.",
            gandr_diagnosticos::CAMPOS_REFLEXAO,
        ),
        "comparavel" => (
            "Comparavel",
            "Interface embutida: quem a implementa escreve comparar(outro): inteiro e pode ser ordenado.",
            &["comparar"],
        ),
        "iterador" => (
            "Iterador",
            "Interface embutida: temProximo(): logico e proximo(): T. Usada pelo `para cada`.",
            &["temProximo", "proximo"],
        ),
        "iteravel" => (
            "Iteravel",
            "Interface embutida: iterador(): Iterador<T>. Objetos iteráveis podem ir num `para cada`.",
            &["iterador"],
        ),
        _ => return None,
    };
    Some(format!(
        "{n} (embutido)\n  {desc}\n  Membros: {}",
        campos.join(", ")
    ))
}

/// Explica um nome da linguagem ou da biblioteca padrão.
/// Em caso de nome desconhecido, devolve `Err` com uma sugestão, se houver.
pub fn explicar(nome: &str) -> Result<String, Option<String>> {
    let nome = nome.trim();
    if eh_codigo_de_erro(nome) {
        return explicar_codigo(nome).ok_or(None);
    }
    let sem_cerq = nome.trim_start_matches('#');
    // método de um tipo: "vetor.ordenar"
    if let Some((r, m)) = nome.split_once('.') {
        if let Some(i) = NATIVAS.iter().position(|n| igual(n.nome, nome)) {
            return Ok(texto_nativa(i));
        }
        if let Some(rec) = receptor_por_nome(r) {
            if let Some(i) = METODOS
                .iter()
                .position(|x| x.receptor == rec && igual(x.nome, m))
            {
                return Ok(texto_metodo(i));
            }
            let nomes: Vec<String> = metodos_de(rec)
                .map(|x| format!("{}.{}", rec.nome(), x.nome))
                .collect();
            return Err(mais_parecido(nome, nomes.iter().map(|s| s.as_str())).map(String::from));
        }
    }
    if nome.starts_with('#') {
        if let Some(p) = PALAVRAS
            .iter()
            .find(|p| p.palavra.starts_with('#') && igual(&p.palavra[1..], sem_cerq))
        {
            return Ok(texto_palavra(p));
        }
    }
    if let Some(p) = PALAVRAS
        .iter()
        .find(|p| igual(p.palavra, nome) || p.outras.iter().any(|o| igual(o, nome)))
    {
        return Ok(texto_palavra(p));
    }
    if let Some(t) = TIPOS
        .iter()
        .find(|t| igual(t.nome, nome) || t.outras.iter().any(|o| igual(o, nome)))
    {
        return Ok(texto_tipo(t));
    }
    if let Some(i) = NATIVAS.iter().position(|n| igual(n.nome, nome)) {
        return Ok(texto_nativa(i));
    }
    if let Some(m) = MODULOS_PADRAO
        .iter()
        .chain(ESPACOS.iter())
        .find(|m| igual(m, nome))
    {
        return Ok(texto_modulo(m));
    }
    if let Some(t) = texto_classe_embutida(nome) {
        return Ok(t);
    }
    if let Some(t) = embutidos::explicar(nome) {
        return Ok(t);
    }
    let todos = todos_os_nomes();
    Err(mais_parecido(nome, todos.iter().map(|s| s.as_str())).map(String::from))
}

/// `E3007`, `w0001`...: uma letra e quatro algarismos.
pub fn eh_codigo_de_erro(nome: &str) -> bool {
    let b = nome.as_bytes();
    b.len() == 5 && b[0].is_ascii_alphabetic() && b[1..].iter().all(u8::is_ascii_digit)
}

/// Explicação de um código do catálogo de erros e avisos.
pub fn explicar_codigo(codigo: &str) -> Option<String> {
    let c = codigo.to_uppercase();
    let titulo = gandr_diagnosticos::titulo_do_codigo(&c)?;
    let mut s = format!("{c}: {titulo}");
    if let Some(e) = gandr_diagnosticos::explicacao_longa(&c) {
        s.push_str("\n\n");
        s.push_str(e);
    }
    Some(s)
}

/// Todos os nomes que `explicar` conhece (para sugerir "você quis dizer").
pub fn todos_os_nomes() -> Vec<String> {
    let mut v: Vec<String> = PALAVRAS.iter().map(|p| p.palavra.to_string()).collect();
    v.extend(TIPOS.iter().map(|t| t.nome.to_string()));
    v.extend(NATIVAS.iter().map(|n| n.nome.to_string()));
    v.extend(
        METODOS
            .iter()
            .map(|m| format!("{}.{}", m.receptor.nome(), m.nome)),
    );
    v.extend(MODULOS_PADRAO.iter().map(|m| m.to_string()));
    v.extend(
        gandr_padrao_gandr::MODULOS
            .iter()
            .map(|m| m.nome.to_string()),
    );
    v.extend(CLASSES_ERRO.iter().map(|(n, _)| n.to_string()));
    v.extend(
        gandr_diagnosticos::CLASSES_EXTRAS
            .iter()
            .map(|n| n.to_string()),
    );
    v
}

/// Texto para um nome desconhecido.
pub fn desconhecido(nome: &str, sugestao: Option<&str>) -> String {
    let mut s = format!("Não há ajuda para `{nome}`.");
    if let Some(x) = sugestao {
        s.push_str(&format!(" Você quis dizer `{x}`?"));
    }
    s.push_str(" Escreva ajuda() para ver os assuntos.");
    s
}

/// Explica um nome; para nomes desconhecidos, o texto diz isso e sugere outro.
pub fn explicar_ou_sugerir(nome: &str) -> String {
    match explicar(nome) {
        Ok(t) => t,
        Err(s) => desconhecido(nome, s.as_deref()),
    }
}

/// O que `ajuda()` sem argumento mostra.
pub fn geral() -> String {
    let palavras: Vec<&str> = PALAVRAS
        .iter()
        .map(|p| p.palavra)
        .filter(|p| !p.starts_with('#'))
        .collect();
    let tipos: Vec<&str> = TIPOS.iter().map(|t| t.nome).collect();
    let funcoes: Vec<&str> = NATIVAS
        .iter()
        .filter(|n| !n.nome.contains('.'))
        .map(|n| n.nome)
        .collect();
    format!(
        "Ajuda do Gandr: escreva ajuda(\"nome\") para saber mais sobre um assunto.\n\
         Palavras-chave: {}\n\
         Tipos: {}\n\
         Funções: {}\n\
         Módulos: {}\n\
         Métodos: ajuda(\"vetor.ordenar\"), ajuda(\"texto.dividir\")...\n\
         Classes do programa: ajuda(MinhaClasse)",
        palavras.join(", "),
        tipos.join(", "),
        funcoes.join(", "),
        MODULOS_PADRAO
            .iter()
            .copied()
            .chain(gandr_padrao_gandr::MODULOS.iter().map(|m| m.nome))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

// ----- classes e funções do programa ------------------------------------------------

fn vis(v: Visibilidade) -> &'static str {
    match v {
        Visibilidade::Publico => "",
        Visibilidade::Protegido => "protegido ",
        Visibilidade::Privado => "privado ",
    }
}

fn assinatura_metodo(ctx: &Contexto, m: &InfoMetodo) -> String {
    let ps: Vec<String> = m
        .sig
        .params
        .iter()
        .map(|p| {
            format!(
                "{}: {}{}",
                p.nome,
                ctx.resolver(&p.tipo),
                if p.opcional { " = ..." } else { "" }
            )
        })
        .collect();
    if m.nome == "construtor" {
        return format!("construtor({})", ps.join(", "));
    }
    let r = ctx.resolver(&m.sig.retorno);
    format!("{}({}): {r}", m.nome, ps.join(", "))
}

fn doc_recuado(docs: &[Documentacao], pos: u32, espacos: usize) -> Option<String> {
    documentacao_em(docs, pos).map(|d| recuar(d, espacos))
}

/// Ajuda de uma classe ou função declarada no programa (depois da verificação).
pub fn do_programa(nome: &str, ctx: &Contexto, docs: &[Documentacao]) -> Option<String> {
    if let Some(info) = ctx
        .classes
        .iter()
        .rev()
        .find(|c| !c.embutida && sem_acentos(&c.nome) == sem_acentos(nome))
    {
        let mut s = format!("{} ({}", info.nome, info.tipo.nome());
        if info.abstrata && info.tipo == TipoClasse::Classe {
            s.push_str(" abstrata");
        }
        s.push_str(" do programa)\n");
        if let Some(d) = doc_recuado(docs, info.span.inicio, 2) {
            s.push_str(&d);
            s.push('\n');
        }
        if let Some(p) = &info.pai {
            s.push_str(&format!("  Herda de {}.\n", p.nome));
        }
        if !info.interfaces.is_empty() {
            let is: Vec<&str> = info.interfaces.iter().map(|i| &*i.nome).collect();
            s.push_str(&format!("  Implementa {}.\n", is.join(", ")));
        }
        let eu = info.global;
        let dono = |d: u32| {
            if d == eu {
                String::new()
            } else {
                ctx.classes
                    .iter()
                    .find(|c| c.global == d)
                    .map(|c| format!(" (de {})", c.nome))
                    .unwrap_or_default()
            }
        };
        if !info.variantes.is_empty() {
            s.push_str("  Variantes:\n");
            for v in &info.variantes {
                if v.campos.is_empty() {
                    s.push_str(&format!("    {}\n", v.nome));
                } else {
                    let cs: Vec<String> = v
                        .campos
                        .iter()
                        .map(|(n, t)| format!("{n}: {}", ctx.resolver(t)))
                        .collect();
                    s.push_str(&format!("    {}({})\n", v.nome, cs.join(", ")));
                }
            }
        }
        let campos: Vec<_> = info.campos.iter().chain(info.estaticos.iter()).collect();
        if !campos.is_empty() {
            s.push_str("  Campos:\n");
            for c in campos {
                let estatico = if info.estaticos.iter().any(|e| std::ptr::eq(e, c)) {
                    "estático "
                } else {
                    ""
                };
                s.push_str(&format!(
                    "    {}{estatico}{}{}: {}{}\n",
                    vis(c.vis),
                    if c.constante && info.tipo != TipoClasse::Registro {
                        "const "
                    } else {
                        ""
                    },
                    c.nome,
                    ctx.resolver(&c.tipo),
                    dono(c.dona)
                ));
                if let Some(d) = doc_recuado(docs, c.span.inicio, 6) {
                    s.push_str(&d);
                    s.push('\n');
                }
            }
        }
        let mut metodos: Vec<(&InfoMetodo, &str)> = Vec::new();
        if let Some(c) = &info.construtor {
            if c.dona == eu {
                metodos.push((c, ""));
            }
        }
        metodos.extend(info.metodos.iter().map(|m| (m, "")));
        metodos.extend(info.metodos_estaticos.iter().map(|m| (m, "estático ")));
        if !metodos.is_empty() {
            s.push_str("  Métodos:\n");
            for (m, est) in metodos {
                s.push_str(&format!(
                    "    {}{est}{}{}{}\n",
                    vis(m.vis),
                    if m.abstrato { "abstrato " } else { "" },
                    assinatura_metodo(ctx, m),
                    dono(m.dona)
                ));
                if let Some(d) = doc_recuado(docs, m.span.inicio, 6) {
                    s.push_str(&d);
                    s.push('\n');
                }
                for a in ctx
                    .anotacoes
                    .get(&(m.dona, m.nome.clone()))
                    .into_iter()
                    .flatten()
                {
                    s.push_str(&format!("      {a}\n"));
                }
            }
        }
        return Some(s.trim_end().to_string());
    }
    let (indice, g) = ctx
        .globais
        .iter()
        .enumerate()
        .rev()
        .find(|(_, g)| sem_acentos(&g.nome) == sem_acentos(nome) && g.assinatura.is_some())?;
    let sig = g.assinatura.as_ref()?;
    let ps: Vec<String> = sig
        .params
        .iter()
        .map(|p| format!("{}: {}", p.nome, ctx.resolver(&p.tipo)))
        .collect();
    let mut s = format!(
        "{}({}): {} (função do programa)",
        g.nome,
        ps.join(", "),
        ctx.resolver(&sig.retorno)
    );
    if let Some(d) = doc_recuado(docs, g.span.inicio, 2) {
        s.push('\n');
        s.push_str(&d);
    }
    for a in ctx
        .anotacoes
        .get(&(indice as u32, String::new()))
        .into_iter()
        .flatten()
    {
        s.push_str(&format!("\n  {a}"));
    }
    Some(s)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn explica_codigos_de_erro() {
        let t = explicar("e3007").unwrap();
        assert!(t.starts_with("E3007: índice fora dos limites"), "{t}");
        assert!(explicar("W0001").is_ok() || explicar("W0001") == Err(None));
        assert_eq!(explicar("E9999"), Err(None));
        assert!(
            eh_codigo_de_erro("E3012") && !eh_codigo_de_erro("E30") && !eh_codigo_de_erro("para")
        );
    }

    #[test]
    fn explica_cada_categoria() {
        assert!(explicar("para").unwrap().contains("palavra-chave"));
        assert!(explicar("senao").unwrap().starts_with("senão"));
        assert!(explicar("vetor").unwrap().contains("Métodos:"));
        assert!(explicar("vetor.ordenar")
            .unwrap()
            .contains("método de vetor"));
        assert!(explicar("texto.dividir").unwrap().contains("separador"));
        assert!(explicar("tamanho").unwrap().contains("(função)"));
        assert!(explicar("matemática").unwrap().contains("módulo padrão"));
        assert!(explicar("matemática.raiz").unwrap().contains("importar"));
        assert!(explicar("ErroDeValor").unwrap().contains("Herda de Erro"));
        assert!(explicar("Medição").unwrap().contains("comparacoes"));
        assert!(explicar("#dicas").unwrap().contains("desligar"));
    }

    #[test]
    fn sugere_nome_parecido() {
        assert_eq!(explicar("enquano"), Err(Some("enquanto".to_string())));
        assert_eq!(
            explicar("vetor.ordena"),
            Err(Some("vetor.ordenar".to_string()))
        );
        assert!(explicar_ou_sugerir("tamnho").contains("Você quis dizer `tamanho`?"));
    }

    #[test]
    fn exemplos_tem_sintaxe_valida() {
        let ruins: Vec<String> = PALAVRAS
            .iter()
            .map(|p| (p.palavra, p.exemplo))
            .chain(TIPOS.iter().map(|t| (t.nome, t.exemplo)))
            .filter_map(|(n, ex)| {
                let r = gandr_sintaxe::parser::analisar(ex);
                r.diagnosticos
                    .first()
                    .map(|d| format!("{n}: {}", d.mensagem))
            })
            .collect();
        assert!(ruins.is_empty(), "{ruins:#?}");
    }

    #[test]
    fn sem_travessao() {
        for p in PALAVRAS {
            assert!(!p.explicacao.contains('\u{2014}') && !p.exemplo.contains('\u{2014}'));
        }
        assert!(!geral().contains('\u{2014}'));
    }
}
