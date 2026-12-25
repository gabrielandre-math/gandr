//! Palavras de outras linguagens (e formas que o Gandr não usa) com a
//! palavra do Gandr que faz o mesmo papel. O parser usa a tabela quando uma
//! instrução começa com uma delas e não pôde ser lida; a verificação, quando
//! um nome não definido é uma delas.

/// Uma palavra conhecida de outra linguagem.
pub struct Estrangeira {
    /// A palavra do Gandr que faz o mesmo papel, quando é uma palavra só.
    pub gandr: Option<&'static str>,
    /// Sugestão completa, com exemplo.
    pub sugestao: &'static str,
    /// Começa uma instrução de controle (`while`, `return`...).
    pub controle: bool,
}

const fn c(gandr: &'static str, sugestao: &'static str) -> Estrangeira {
    Estrangeira {
        gandr: Some(gandr),
        sugestao,
        controle: true,
    }
}

const fn v(sugestao: &'static str) -> Estrangeira {
    Estrangeira {
        gandr: None,
        sugestao,
        controle: false,
    }
}

/// Procura a palavra (sem acentos, em minúsculas) na tabela.
pub fn estrangeira(palavra: &str) -> Option<Estrangeira> {
    let p = gandr_diagnosticos::sem_acentos(palavra).to_lowercase();
    Some(match p.as_str() {
        "while" => c("enquanto", "em Gandr o laço com condição é `enquanto`: `enquanto x < 10 { ... }`"),
        "for" | "foreach" => c("para", "em Gandr o laço contado é `para`: `para i de 1 ate 10 { ... }` ou `para cada x em v { ... }`"),
        "if" => c("se", "em Gandr a condição é `se`: `se x > 0 { ... } senao { ... }`"),
        "else" => c("senao", "em Gandr é `senao`: `se x > 0 { ... } senao { ... }`"),
        "elif" | "elseif" | "elsif" | "senaose" => c("senao se", "em Gandr é `senao se`: `se x > 0 { ... } senao se x < 0 { ... }`"),
        "return" | "retorne" | "retornar" | "retorno" => c("retorna", "em Gandr a função devolve o valor com `retorna`: `retorna x * 2`"),
        "break" | "quebrar" | "quebra" | "pare" | "parar" | "interromper" | "interrompa" => {
            c("sustar", "em Gandr o laço é interrompido com `sustar`; no `escolha`, cada `caso` já termina automaticamente")
        }
        "continue" => c("continua", "em Gandr a próxima volta do laço começa com `continua`"),
        "yield" => c("produzir", "em Gandr o gerador entrega cada item com `produzir`: `produzir x;` numa função que devolve `Iteravel<T>`"),
        "function" | "func" | "def" | "fn" | "fun" => {
            c("funcao", "em Gandr a função é declarada com `funcao`: `funcao dobro(x: inteiro): inteiro { retorna x * 2 }`")
        }
        "procedimento" | "procedure" | "subrotina" => {
            c("funcao", "em Gandr o procedimento também é uma `funcao`: `funcao mostrar() { ... }`")
        }
        "switch" | "match" | "when" => c("escolha", "em Gandr é `escolha`: `escolha x { caso 1: ... padrao: ... }`"),
        "case" => c("caso", "em Gandr cada opção do `escolha` é um `caso`"),
        "default" => c("padrao", "em Gandr a opção que sobra no `escolha` é `padrao`"),
        "do" => c("faca", "em Gandr é `faca { ... } enquanto condicao`"),
        "try" => c("tente", "em Gandr é `tente { ... } pegue (erro: Erro) { ... }`"),
        "catch" | "except" | "rescue" => c("pegue", "em Gandr o erro é tratado em `pegue (erro: Erro) { ... }`"),
        "finally" | "ensure" => c("finalmente", "em Gandr é `finalmente { ... }`"),
        "throw" | "raise" => c("falhar", "em Gandr o erro é lançado com `falhar`: `falhar ErroDeValor(\"mensagem\")`"),
        "class" => c("classe", "em Gandr é `classe`: `classe Ponto { x: real }`"),
        "new" => c("novo", "em Gandr o objeto é criado com `novo`: `novo Ponto(1, 2)`"),
        "import" | "require" | "include" | "using" => c("importar", "em Gandr é `importar`: `importar matematica`"),
        "export" => c("exportar", "em Gandr é `exportar`: `exportar funcao area(...) { ... }`"),
        "let" | "dim" => c("var", "em Gandr a variável é declarada com `var`: `var x = 0`"),
        "print" | "println" | "printf" | "console" | "system" | "cout" | "echo" | "puts" | "escrevamesmalinha" | "imprima" | "imprimir" => {
            v("para mostrar algo na tela use escreva(...); sem quebrar linha: escreva(..., fim: \"\")")
        }
        "escreval" | "writeln" => {
            v("o `escreva` já quebra a linha no fim: `escreva(\"oi\")`; para continuar na mesma linha, `escreva(\"oi\", fim: \"\")`")
        }
        "range" | "intervalo" => v("para contar use `para i de 0 ate 9 { ... }`, que vai do primeiro ao último número"),
        "math" => v("as contas estão no módulo matemática: `importar matematica` e use `matematica.raiz(x)`"),
        "input" | "scanf" | "cin" | "scanner" | "ler" => v("para ler do teclado use leia(), leia.inteiro() ou leia.real()"),
        "len" | "length" | "size" => v("para o tamanho use tamanho(x) ou x.tamanho()"),
        "true" => v("em Gandr é `verdadeiro`"),
        "false" => v("em Gandr é `falso`"),
        "null" | "none" | "nil" | "undefined" => v("em Gandr é `nulo`"),
        "pi" => v("a constante está no módulo matemática: `importar matematica` e use `matematica.pi`"),
        "this" | "self" => v("em Gandr o objeto atual se chama `isto`"),
        "and" => v("em Gandr o \"e\" lógico é a palavra `e`: `x > 0 e x < 10`"),
        "or" => v("em Gandr o \"ou\" lógico é a palavra `ou`: `x < 0 ou x > 10`"),
        "not" => v("em Gandr a negação é a palavra `nao`: `nao achou`"),
        _ => return None,
    })
}

/// Nome de método de outra linguagem (LINQ do C#, streams do Java, Python e
/// JavaScript) com o método do Gandr que faz o mesmo. A verificação usa a
/// tabela quando um método não existe: `v.Where(...)` sugere `v.filtrar(...)`.
pub fn metodo_estrangeiro(nome: &str) -> Option<&'static str> {
    Some(match nome.to_lowercase().as_str() {
        "where" | "filter" => "filtrar",
        "select" | "map" => "mapear",
        "selectmany" | "flatmap" => "mapearEAchatar",
        "flat" | "flatten" => "achatar",
        "orderby" | "sorted" | "sortedby" | "tosorted" => "ordenadoPor",
        "orderbydescending" => "ordenadoPorDecrescente",
        "sort" | "sortby" => "ordenar",
        "groupby" | "groupingby" => "agruparPor",
        "distinct" | "unique" => "distintos",
        "distinctby" => "distintosPor",
        "take" | "limit" => "pegar",
        "skip" | "drop" => "pular",
        "takewhile" => "pegarEnquanto",
        "skipwhile" | "dropwhile" => "pularEnquanto",
        "maxby" => "maximoPor",
        "minby" => "minimoPor",
        "count" => "contarQuando",
        "union" => "uniao",
        "intersect" | "intersection" => "intersecao",
        "except" | "difference" => "exceto",
        "todictionary" | "tomap" => "paraDicionario",
        "any" | "some" | "anymatch" => "algum",
        "all" | "every" | "allmatch" => "todos",
        "aggregate" | "reduce" | "fold" => "reduzir",
        "sum" => "somar",
        "max" => "maximo",
        "min" => "minimo",
        "average" => "media",
        "first" => "primeiro",
        "last" => "ultimo",
        "firstordefault" | "find" | "findfirst" => "encontrar",
        "findindex" => "encontrarIndice",
        "contains" | "includes" => "contem",
        "indexof" => "indice",
        "reverse" | "reversed" => "inverter",
        "zip" => "zipar",
        "chunk" => "pedacos",
        "concat" => "concatenar",
        "tolist" | "toarray" | "copy" => "copiar",
        "foreach" => "paraCada",
        "add" | "push" | "append" => "adicionar",
        "join" | "joining" => "juntar",
        _ => return None,
    })
}
