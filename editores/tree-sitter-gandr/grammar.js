/**
 * Gramática tree-sitter da linguagem Gandr.
 *
 * Cobre a linguagem descrita em docs/especificacao.md e aceita pelo parser de
 * crates/gandr_sintaxe: diretivas `#nível`, declarações, funções, funções de
 * seta, classes, interfaces, mesclas, registros, enumerações, extensões,
 * genéricos, decoradores, módulos, todas as instruções e as expressões com a
 * precedência da seção 2.5 da especificação.
 *
 * O fim de instrução é a quebra de linha (ou `;`). Quem decide se uma quebra
 * de linha encerra a instrução é o analisador externo (src/scanner.c): ele só
 * produz o fim de instrução quando a gramática aceita um naquele ponto, então
 * uma linha que termina em operador, vírgula ou parêntese aberto continua na
 * seguinte, e uma linha que começa com `.` ou `?.` continua a anterior.
 *
 * @file Gramática do Gandr para tree-sitter
 * @license SEE LICENSE IN LEIA-ME.md
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

// Precedência das expressões, da menor para a maior (seção 2.5).
const PREC = {
  seta: -1,
  atribuicao: 1,
  ternario: 2,
  coalescencia: 3,
  ou: 4,
  e: 5,
  nao: 6,
  comparacao: 7,
  bit_ou: 8,
  bit_xou: 9,
  bit_e: 10,
  deslocamento: 11,
  intervalo: 12,
  aditiva: 13,
  multiplicativa: 14,
  unaria: 15,
  potencia: 16,
  posfixa: 17,
  primaria: 18,
};

/**
 * Palavra reservada que aceita formas sem acento ou no infinitivo. Todas as
 * formas viram o mesmo nó anônimo, com o nome da forma canônica, para que as
 * consultas (queries) só precisem citar uma.
 *
 * @param {string} canonica
 * @param {...string} outras
 * @returns {RuleOrLiteral}
 */
function pr(canonica, ...outras) {
  const formas = comDecompostas([canonica, ...outras]);
  if (formas.length === 1) return canonica;
  return alias(choice(...formas), canonica);
}

/**
 * Acrescenta a cada palavra acentuada a forma decomposta (NFD), com a letra
 * seguida do acento combinante: o compilador normaliza os nomes antes de
 * comparar, então `função` digitado das duas maneiras é a mesma palavra.
 *
 * @param {string[]} palavras
 * @returns {string[]}
 */
function comDecompostas(palavras) {
  const saida = [];
  for (const p of palavras) {
    for (const f of [p, p.normalize('NFD')]) {
      if (!saida.includes(f)) saida.push(f);
    }
  }
  return saida;
}

const P = {
  var: () => pr('var', 'variável', 'variavel'),
  const: () => pr('const', 'constante', 'fixo'),
  funcao: () => pr('função', 'funcao'),
  retorna: () => pr('retorna', 'retornar'),
  se: () => 'se',
  senao: () => pr('senão', 'senao'),
  entao: () => pr('então', 'entao'),
  fimse: () => 'fimse',
  fimpara: () => 'fimpara',
  fimenquanto: () => 'fimenquanto',
  fimescolha: () => 'fimescolha',
  enquanto: () => 'enquanto',
  fazer: () => pr('fazer', 'faça', 'faca'),
  repita: () => pr('repita', 'repetir'),
  ate: () => pr('até', 'ate'),
  para: () => 'para',
  em: () => 'em',
  escolha: () => pr('escolha', 'escolher'),
  caso: () => 'caso',
  padrao: () => pr('padrão', 'padrao', 'outrocaso'),
  sustar: () => 'sustar',
  continua: () => pr('continua', 'continuar'),
  e: () => 'e',
  ou: () => 'ou',
  nao: () => pr('não', 'nao'),
  contem: () => pr('contém', 'contem'),
  assercao: () => pr('asserção', 'assercao'),
  classe: () => 'classe',
  interface: () => 'interface',
  enumeracao: () => pr('enumeração', 'enumeracao'),
  registro: () => 'registro',
  extensao: () => pr('extensão', 'extensao'),
  mescla: () => 'mescla',
  novo: () => 'novo',
  herda: () => 'herda',
  implementa: () => 'implementa',
  construtor: () => 'construtor',
  publico: () => pr('público', 'publico'),
  privado: () => 'privado',
  protegido: () => 'protegido',
  estatico: () => pr('estático', 'estatico'),
  abstrato: () => pr('abstrato', 'abstrata'),
  operador: () => 'operador',
  estrangeira: () => 'estrangeira',
  tente: () => pr('tente', 'tentar'),
  pegue: () => pr('pegue', 'pegar'),
  finalmente: () => 'finalmente',
  falhar: () => 'falhar',
  tendo: () => 'tendo',
  importar: () => 'importar',
  exportar: () => 'exportar',
  nivel: () => pr('nível', 'nivel'),
  modulo: () => pr('módulo', 'modulo'),
  operacoes: () => pr('operações', 'operacoes'),
};

// Palavras que só são especiais em certos lugares e continuam valendo como
// nomes no resto do código (`privado de: inteiro`, `var tipo = 1`).
const CONTEXTUAIS = [
  'de', 'cada', 'passo', 'como', 'tudo', 'final', 'obter', 'definir',
  'tipo', 'chamar', 'nível', 'nivel', 'substituir', 'medir', 'contar',
  'operações', 'operacoes', 'dicas', 'formas', 'paradigma', 'externo',
  'quando',
];

// Todas as palavras reservadas: depois de um ponto elas valem como nome de
// membro (`v.contém(x)`, `inteiro.de("3")`, `p.com(y: 1)`).
const RESERVADAS = [
  'var', 'variável', 'variavel', 'const', 'constante', 'fixo', 'função',
  'funcao', 'retorna', 'retornar', 'se', 'senão', 'senao', 'enquanto', 'fazer',
  'faça', 'faca', 'repita', 'repetir', 'até', 'ate', 'para', 'em', 'escolha',
  'escolher', 'caso', 'padrão', 'padrao', 'sustar', 'continua', 'continuar',
  'verdadeiro', 'falso', 'nulo', 'e', 'ou', 'não', 'nao', 'contém', 'contem',
  'asserção', 'assercao', 'classe', 'interface', 'enumeração', 'enumeracao',
  'registro', 'extensão', 'extensao', 'mescla', 'novo', 'isto', 'super',
  'herda', 'implementa', 'construtor', 'público', 'publico', 'privado',
  'protegido', 'estático', 'estatico', 'abstrata', 'abstrato', 'operador',
  'estrangeira', 'tente', 'tentar', 'pegue', 'pegar', 'finalmente', 'falhar',
  'tendo', 'importar', 'exportar', 'é', 'módulo', 'modulo', 'assíncrona',
  'assincrona', 'aguardar', 'produzir', 'tarefa', 'então', 'entao', 'fimse',
  'fimpara', 'fimenquanto', 'fimescolha', 'outrocaso',
];

/**
 * Corpo de um laço: `{ ... }` ou, no estilo do VisuAlg, `faça ... fimpara`
 * (com `fecho` sendo a palavra que fecha).
 *
 * @param {GrammarSymbols<string>} $
 * @param {RuleOrLiteral} fecho
 * @returns {ChoiceRule}
 */
function corpoLaco($, fecho) {
  return choice(
    field('corpo', $.bloco),
    seq(P.fazer(), optional(field('corpo', $.bloco_palavras)), fecho),
  );
}

/**
 * Uma ou mais ocorrências de `regra` separadas por `sep`.
 *
 * @param {RuleOrLiteral} regra
 * @param {RuleOrLiteral} sep
 * @returns {SeqRule}
 */
function sep1(regra, sep) {
  return seq(regra, repeat(seq(sep, regra)));
}

/**
 * Lista separada por vírgulas, com vírgula final opcional.
 *
 * @param {RuleOrLiteral} regra
 * @returns {ChoiceRule}
 */
function lista(regra) {
  return optional(seq(sep1(regra, ','), optional(',')));
}

module.exports = grammar({
  name: 'gandr',

  word: ($) => $.identificador,

  externals: ($) => [
    $._fim_automatico,
    $.comentario,
    $._conteudo_texto_duplo,
    $._conteudo_texto_simples,
    $.texto_multilinha,
    $._sentinela_erro,
  ],

  extras: ($) => [/\s/, $.comentario],

  supertypes: ($) => [
    $._expressao,
    $._tipo,
  ],

  inline: ($) => [
    $._fim,
  ],

  conflicts: ($) => [
    // `{` no começo de uma instrução: bloco ou dicionário.
    [$.bloco, $.dicionario],
    [$._nome_expressao, $.laco_rotulado, $._laco_rotulado_simples],
    // `se` no começo de uma instrução: instrução ou expressão.
    // `(a, b)`: tupla, parâmetros de uma função de seta ou padrão de laço.
    [$._nome_expressao, $.parametro],
    // variante de enumeração e método sem corpo: `Círculo(raio: real)`.
    [$.variante, $.metodo],
    // `obter`/`definir` como acessor ou como nome de método.
    [$._nome, $.acessor],
    // modificador `final` ou campo chamado `final`.
    [$._nome, $.modificador],
    // tipo entre parênteses: tupla ou parâmetros de um tipo de função.
    [$.tipo_tupla, $.tipo_funcao],
    // `para (` laço com tupla ou laço no estilo C.
    // `sustar f (1, 2)`: rótulo e valor, ou valor só.
    [$.instrucao_sustar, $._nome_expressao],
    [$._nome_expressao, $.padrao_tupla],
    [$._nome_expressao, $.parametro, $.padrao_tupla],
    // `senão` depois de um `se` ou `tente` com chaves dentro de `se ... então`:
    // do bloco de dentro ou do `se` de fora.
    [$.instrucao_tente],
    [$.instrucao_se],
  ],

  rules: {
    programa: ($) => seq(
      repeat($.diretiva),
      repeat(choice($._instrucao, $.substituicao)),
    ),

    // #nível algoritmos1    #nível sem-ordenar    #paradigma funcional
    // #dicas desligar D0003, W0101    #dicas erro    #formas imperativa
    diretiva: ($) => seq(
      '#',
      field('nome', choice(P.nivel(), 'paradigma', 'dicas', 'formas')),
      optional(seq(
        field('valor', $.valor_diretiva),
        optional(sep1(field('codigo', $.identificador), optional(','))),
      )),
      $._fim,
    ),

    // nome com hífens: `sem-ordenar`, `com-recursao`
    valor_diretiva: (_) => token(prec(1, /[\p{L}_][\p{L}\p{M}\p{N}_]*(-[\p{L}\p{M}\p{N}_]+)*/u)),

    // substituir função somar(...) { }    substituir var texto = "..."
    // (só no topo do arquivo: troca uma declaração do enunciado)
    substituicao: ($) => seq(
      'substituir',
      field('declaracao', choice(
        $.declaracao_funcao,
        seq($.declaracao_variavel, $._fim),
      )),
    ),

    _fim: ($) => choice(';', $._fim_automatico),

    // ------------------------------------------------------------------
    // Instruções

    _instrucao: ($) => choice(
      $._instrucao_composta,
      seq($._instrucao_simples, $._fim),
      ';',
    ),

    _instrucao_composta: ($) => choice(
      $.declaracao_funcao,
      $.declaracao_classe,
      $.declaracao_interface,
      $.declaracao_mescla,
      $.declaracao_registro,
      $.declaracao_enumeracao,
      $.declaracao_extensao,
      $.declaracao_externa,
      alias($._exportacao_composta, $.exportacao),
      $.instrucao_se,
      $.instrucao_enquanto,
      $.instrucao_para,
      $.instrucao_para_cada,
      $.instrucao_para_c,
      $.instrucao_escolha,
      $.instrucao_tente,
      $.instrucao_tendo,
      $.contar_operacoes,
      $.laco_rotulado,
      $.bloco,
    ),

    _instrucao_simples: ($) => choice(
      $.declaracao_variavel,
      alias($._exportacao_simples, $.exportacao),
      $.importacao,
      $.declaracao_modulo,
      $.apelido_tipo,
      $.instrucao_fazer,
      $.instrucao_repita,
      alias($._laco_rotulado_simples, $.laco_rotulado),
      $.instrucao_retorna,
      $.instrucao_produzir,
      $.instrucao_sustar,
      $.instrucao_continua,
      $.instrucao_assercao,
      $.instrucao_falhar,
      $.atribuicao,
      $.incremento,
      $.instrucao_expressao,
    ),

    bloco: ($) => prec.dynamic(1, seq('{', repeat($._instrucao), '}')),

    // As instruções de um bloco no estilo do VisuAlg, entre a palavra que
    // abre (`faça`, `então`, `senão`, `repita`) e a que fecha (`fimpara`...).
    bloco_palavras: ($) => repeat1($._instrucao),

    // var x: inteiro = 1    const PI = 3.14    var a, b = 1, 2    var (q, r) = f()
    declaracao_variavel: ($) => seq(
      field('modificador', choice(P.var(), P.const())),
      sep1(field('nome', $._padrao), ','),
      optional(seq(':', field('tipo', $._tipo))),
      optional(seq(
        choice('=', '<-'),
        sep1(field('valor', $._valor_atribuido), ','),
      )),
    ),

    // Padrões de declaração: `x`, `(a, b)`, `[primeiro, ...resto]`,
    // `{nome, idade: i}`.
    _padrao: ($) => choice(
      $._nome,
      $.padrao_tupla,
      $.padrao_vetor,
      $.padrao_registro,
    ),

    _padrao_laco: ($) => choice($.identificador, $.padrao_tupla, $.padrao_vetor, $.padrao_registro),

    // (a, b)   (x,)
    padrao_tupla: ($) => seq('(', lista(choice($._nome, $.padrao_tupla)), ')'),

    // [a, b, ...resto]   []
    padrao_vetor: ($) => seq('[', sep1(choice($._padrao, $.padrao_resto), ','), optional(','), ']'),

    // as mesmas formas no `caso`, com padrões completos dentro: (0, _)   [1, ...]
    _padrao_tupla_caso: ($) => seq('(', lista($._padrao_caso), ')'),

    _padrao_vetor_caso: ($) => seq('[', lista(choice($._padrao_caso, $.padrao_resto)), ']'),

    padrao_resto: ($) => seq('...', optional(field('nome', $._nome))),

    // {nome, endereço: {cidade}}
    padrao_registro: ($) => seq('{', sep1($.campo_padrao_registro, ','), optional(','), '}'),

    campo_padrao_registro: ($) => seq(
      field('campo', $._nome),
      optional(seq(':', field('padrao', $._padrao))),
    ),

    // Padrões do `caso`, de `se var` e de `enquanto var`: alternativas,
    // curinga `_`, literais, intervalos, tipos, construtores e campos.
    _padrao_caso: ($) => choice(
      $._padrao_caso_simples,
      $.padrao_alternativas,
    ),

    // 1 | 2 | 3    (0, _) | (_, 0)
    padrao_alternativas: ($) => prec.left(seq(
      $._padrao_caso_simples,
      repeat1(seq('|', $._padrao_caso_simples)),
    )),

    _padrao_caso_simples: ($) => choice(
      $._nome,
      $.nome_pontuado,
      alias($._padrao_tupla_caso, $.padrao_tupla),
      alias($._padrao_vetor_caso, $.padrao_vetor),
      $.padrao_construtor,
      $.padrao_tipo,
      $.padrao_intervalo,
      $._literal_padrao,
    ),

    _literal_padrao: ($) => choice(
      $.inteiro,
      $.real,
      $.texto,
      $.texto_cru,
      $.caractere,
      $.verdadeiro,
      $.falso,
      $.nulo,
      $.numero_negativo,
    ),

    numero_negativo: ($) => seq('-', choice($.inteiro, $.real)),

    // 4..=9   'a'..'z'
    padrao_intervalo: ($) => prec(1, seq(
      field('inicio', $._limite_intervalo),
      field('operador', choice('..', '..=')),
      field('fim', $._limite_intervalo),
    )),

    _limite_intervalo: ($) => choice(
      $.inteiro,
      $.real,
      $.caractere,
      $.texto,
      $.numero_negativo,
      $._nome,
      $.nome_pontuado,
    ),

    // Círculo(r)   Forma.Retângulo(_, 1)   Ponto(x: 0, y: py)
    padrao_construtor: ($) => seq(
      field('nome', choice($._nome, $.nome_pontuado)),
      '(',
      lista(choice($._padrao_caso, $.campo_padrao)),
      ')',
    ),

    campo_padrao: ($) => seq(
      field('nome', $._nome),
      ':',
      field('padrao', $._padrao_caso),
    ),

    // Gato g   texto t   inteiro _
    padrao_tipo: ($) => seq(
      field('tipo', choice($._nome, $.nome_pontuado)),
      field('nome', $._nome),
    ),

    // a = 1   a, b = b, a   v[i] += 2   x <- 3
    atribuicao: ($) => prec.right(PREC.atribuicao, seq(
      sep1(field('alvo', $._expressao), ','),
      field('operador', choice(
        '=', '<-', '+=', '-=', '*=', '/=', '\\=', '%=', '**=',
        '&=', '|=', '^=', '<<=', '>>=', '??=',
      )),
      sep1(field('valor', $._valor_atribuido), ','),
    )),

    // i++   v[0]--
    incremento: ($) => seq(
      field('alvo', $._expressao),
      field('operador', choice('++', '--')),
    ),

    instrucao_expressao: ($) => $._expressao,

    // se x > 0 { } senão { }    se x > 0 então ... senão ... fimse
    instrucao_se: ($) => seq(
      P.se(),
      choice(
        field('condicao', $._expressao),
        $._casamento_var,
      ),
      choice(
        seq(
          field('consequencia', $.bloco),
          optional(field('alternativa', $.clausula_senao)),
        ),
        seq(
          P.entao(),
          optional(field('consequencia', $.bloco_palavras)),
          optional(field('alternativa', alias($._senao_palavras, $.clausula_senao))),
          P.fimse(),
        ),
      ),
    ),

    clausula_senao: ($) => seq(
      P.senao(),
      choice($.instrucao_se, $.bloco),
    ),

    // O `senão` de `se ... então`: num `se` com chaves dentro dele, um
    // `senão` seguido de `se` ou `{` fica com o `se` de dentro.
    _senao_palavras: ($) => prec.dynamic(-1, seq(
      P.senao(),
      optional($.bloco_palavras),
    )),

    // enquanto x > 0 { }    enquanto x > 0 faça ... fimenquanto
    instrucao_enquanto: ($) => seq(
      P.enquanto(),
      choice(
        field('condicao', $._expressao),
        $._casamento_var,
      ),
      corpoLaco($, P.fimenquanto()),
    ),

    // se var Ok(v) = resultado { }    enquanto var nó = atual { }
    _casamento_var: ($) => seq(
      P.var(),
      field('padrao', $._padrao_caso),
      '=',
      field('valor', $._expressao),
    ),

    // fazer { ... } enquanto condição
    instrucao_fazer: ($) => seq(
      P.fazer(),
      field('corpo', $.bloco),
      P.enquanto(),
      field('condicao', $._expressao),
    ),

    // repita { ... } até condição    repita ... até condição
    instrucao_repita: ($) => seq(
      P.repita(),
      choice(
        // `{` logo depois de `repita` abre o bloco com chaves
        prec(1, seq(field('corpo', $.bloco), P.ate(), field('condicao', $._expressao))),
        seq(field('corpo', $.bloco_palavras), P.ate(), field('condicao', $._expressao)),
      ),
    ),

    // para i de 1 até 10 passo 2 { ... }
    instrucao_para: ($) => seq(
      P.para(),
      field('variavel', $.identificador),
      'de',
      field('inicio', $._expressao),
      P.ate(),
      field('fim', $._expressao),
      optional(seq('passo', field('passo', $._expressao))),
      corpoLaco($, P.fimpara()),
    ),

    // para x em v { }   para cada (k, v) em d { }   para cada x de v { }
    instrucao_para_cada: ($) => seq(
      P.para(),
      choice(
        seq('cada', field('padrao', $._padrao_laco), choice(P.em(), 'de')),
        seq(field('padrao', $._padrao_laco), P.em()),
      ),
      field('iteravel', $._expressao),
      corpoLaco($, P.fimpara()),
    ),

    // para (var i = 0; i < n; i++) { }
    instrucao_para_c: ($) => seq(
      P.para(),
      '(',
      optional(field('inicializacao', choice(
        $.declaracao_variavel,
        $.atribuicao,
        $.incremento,
        $._expressao,
      ))),
      ';',
      optional(field('condicao', $._expressao)),
      ';',
      optional(field('atualizacao', choice(
        $.atribuicao,
        $.incremento,
        $._expressao,
      ))),
      ')',
      corpoLaco($, P.fimpara()),
    ),

    // externo: para i de 1 até 3 { ... }
    laco_rotulado: ($) => seq(
      field('rotulo', $._nome),
      ':',
      field('laco', choice(
        $.instrucao_enquanto,
        $.instrucao_para,
        $.instrucao_para_cada,
        $.instrucao_para_c,
      )),
    ),

    _laco_rotulado_simples: ($) => seq(
      field('rotulo', $._nome),
      ':',
      field('laco', choice($.instrucao_fazer, $.instrucao_repita)),
    ),

    // escolha x { caso 1: ... }    escolha x  caso 1 ...  outrocaso ...  fimescolha
    instrucao_escolha: ($) => seq(
      P.escolha(),
      field('valor', $._expressao),
      choice(
        seq('{', repeat(choice($.caso, $.caso_padrao)), '}'),
        seq(repeat(choice($.caso, $.caso_padrao)), P.fimescolha()),
      ),
    ),

    // caso 1, 2: ...    caso Círculo(r): ...    caso 3..=5:
    // caso 1, 2: ...    caso Círculo(r) se r > 10: ...    caso [x, ...resto]:
    caso: ($) => seq(
      P.caso(),
      sep1(field('padrao', $._padrao_caso), ','),
      // no estilo do VisuAlg a quebra de linha faz o papel dos `:`
      choice(
        seq(optional(seq(P.se(), field('guarda', $._expressao))), ':'),
        $._fim,
      ),
      repeat($._instrucao),
    ),

    caso_padrao: ($) => seq(
      P.padrao(),
      choice(':', $._fim),
      repeat($._instrucao),
    ),

    instrucao_retorna: ($) => seq(
      P.retorna(),
      optional(field('valor', $._valor_atribuido)),
    ),

    // produzir x   (numa função que devolve Iterável<T>: entrega um item e pausa)
    instrucao_produzir: ($) => seq(
      'produzir',
      field('valor', $._expressao),
    ),

    // sustar   sustar x   sustar externo (a, b)
    // Um nome sozinho depois de `sustar` pode ser rótulo ou valor; só o
    // compilador sabe quais rótulos estão abertos. Aqui ele vira `valor`, o
    // caso mais comum (`sustar x` num laço usado como valor).
    instrucao_sustar: ($) => seq(
      P.sustar(),
      optional(choice(
        field('valor', $._expressao),
        prec.dynamic(-1, seq(field('rotulo', $._nome), field('valor', $._expressao))),
      )),
    ),

    instrucao_continua: ($) => seq(
      P.continua(),
      optional(field('rotulo', $._nome)),
    ),

    // asserção x > 0, "x deve ser positivo"
    instrucao_assercao: ($) => seq(
      P.assercao(),
      field('condicao', $._expressao),
      optional(seq(',', field('mensagem', $._expressao))),
    ),

    instrucao_falhar: ($) => seq(
      P.falhar(),
      field('valor', $._expressao),
    ),

    instrucao_tente: ($) => seq(
      P.tente(),
      field('corpo', $.bloco),
      repeat($.clausula_pegue),
      optional(alias($._senao_tente, $.clausula_senao)),
      optional($.clausula_finalmente),
    ),

    _senao_tente: ($) => seq(P.senao(), $.bloco),

    // pegue (erro: ErroDeValor) { ... }
    // pegue (erro: ErroDeRede) quando erro.codigo >= 500 { ... }
    clausula_pegue: ($) => seq(
      P.pegue(),
      optional(seq(
        '(',
        field('nome', $._nome),
        optional(seq(':', sep1(field('tipo', $._tipo), '|'))),
        ')',
      )),
      optional(seq('quando', field('filtro', $._expressao))),
      field('corpo', $.bloco),
    ),

    clausula_finalmente: ($) => seq(
      P.finalmente(),
      field('corpo', $.bloco),
    ),

    // tendo abrir("x") como f { ... }
    // tendo abrir("x") como f { }    tendo arquivo = novo Arquivo("x") como f { }
    instrucao_tendo: ($) => seq(
      P.tendo(),
      optional(seq(field('nome_valor', $._nome), '=')),
      field('valor', $._expressao),
      'como',
      field('nome', $._nome),
      field('corpo', $.bloco),
    ),

    // contar operações(n * n) para n em [10, 100, 1000] { ... }
    contar_operacoes: ($) => seq(
      'contar',
      P.operacoes(),
      optional(seq('(', field('tamanho', $._expressao), ')')),
      P.para(),
      field('variavel', $._nome),
      P.em(),
      field('tamanhos', $._expressao),
      field('corpo', $.bloco),
    ),

    // tipo Matriz = real[][]
    apelido_tipo: ($) => seq(
      'tipo',
      field('nome', $._nome),
      '=',
      field('tipo', $._tipo),
    ),

    // ------------------------------------------------------------------
    // Módulos

    // módulo geometria
    declaracao_modulo: ($) => seq(
      P.modulo(),
      field('nome', $._nome),
    ),

    // importar matemática   importar { a, b como c } de "x"   importar tudo como m de x
    importacao: ($) => seq(
      P.importar(),
      choice(
        seq(
          field('modulo', $._nome_modulo),
          optional(seq('como', field('apelido', $._nome))),
        ),
        seq(
          '{',
          lista($.item_importacao),
          '}',
          'de',
          field('modulo', $._nome_modulo),
        ),
        seq(
          'tudo',
          'como',
          field('apelido', $._nome),
          'de',
          field('modulo', $._nome_modulo),
        ),
      ),
    ),

    item_importacao: ($) => seq(
      field('nome', $._nome),
      optional(seq('como', field('apelido', $._nome))),
    ),

    _nome_modulo: ($) => choice(
      $.texto,
      $.nome_pontuado,
      $.identificador,
    ),

    _exportacao_composta: ($) => seq(
      repeat($.decorador),
      P.exportar(),
      choice(
        $.declaracao_funcao,
        $.declaracao_classe,
        $.declaracao_interface,
        $.declaracao_mescla,
        $.declaracao_registro,
        $.declaracao_enumeracao,
        $.declaracao_extensao,
      ),
    ),

    _exportacao_simples: ($) => seq(
      P.exportar(),
      choice(
        $.declaracao_variavel,
        seq('{', lista($.item_importacao), '}', optional(seq('de', field('modulo', $._nome_modulo)))),
      ),
    ),

    // ------------------------------------------------------------------
    // Funções

    decorador: ($) => seq(
      '@',
      field('nome', choice($._nome, $.nome_pontuado)),
      optional(field('argumentos', $.argumentos_decorador)),
    ),

    argumentos_decorador: ($) => seq(
      '(',
      lista(choice($._expressao, $.argumento_nomeado, alias($._argumento_igual, $.argumento_nomeado))),
      ')',
    ),

    _argumento_igual: ($) => seq(
      field('nome', $._nome),
      '=',
      field('valor', $._expressao),
    ),

    declaracao_funcao: ($) => seq(
      repeat($.decorador),
      P.funcao(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      field('parametros', $.parametros),
      optional(seq(':', field('retorno', $._tipo))),
      field('corpo', $.bloco),
    ),

    // externo "m" { função cos(x: real): real }
    // (`externo` só é palavra reservada antes de um texto)
    declaracao_externa: ($) => seq(
      'externo',
      field('biblioteca', $.texto),
      '{',
      repeat(seq($.assinatura_externa, optional($._separador_membro))),
      '}',
    ),

    assinatura_externa: ($) => seq(
      P.funcao(),
      field('nome', $._nome),
      field('parametros', $.parametros),
      optional(seq(':', field('retorno', $._tipo))),
    ),

    parametros: ($) => seq('(', lista($.parametro), ')'),

    parametro: ($) => seq(
      optional('...'),
      field('nome', $._nome),
      optional(seq(':', field('tipo', $._tipo))),
      optional(seq('=', field('padrao', $._expressao))),
    ),

    // <T, U: Comparável<U> + Imprimível>
    parametros_genericos: ($) => seq(
      '<',
      sep1($.parametro_generico, ','),
      '>',
    ),

    parametro_generico: ($) => seq(
      field('nome', $._nome),
      optional(seq(':', sep1(field('restricao', $._tipo), '+'))),
    ),

    // ------------------------------------------------------------------
    // Classes e afins

    // `estático classe Util { }`
    declaracao_classe: ($) => seq(
      repeat($.decorador),
      repeat(choice(
        alias(P.abstrato(), $.modificador),
        alias(P.estatico(), $.modificador),
        alias(P.estrangeira(), $.modificador),
      )),
      P.classe(),
      repeat(choice(alias(P.abstrato(), $.modificador), alias('final', $.modificador))),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    declaracao_interface: ($) => seq(
      repeat($.decorador),
      P.interface(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    declaracao_mescla: ($) => seq(
      repeat($.decorador),
      P.mescla(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    declaracao_registro: ($) => seq(
      repeat($.decorador),
      P.registro(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    declaracao_enumeracao: ($) => seq(
      repeat($.decorador),
      P.enumeracao(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_enumeracao),
    ),

    // extensão texto { ... }   extensão inteiro[] { ... }
    declaracao_extensao: ($) => seq(
      P.extensao(),
      field('alvo', $._tipo),
      field('corpo', $.corpo_classe),
    ),

    _clausula_classe: ($) => choice(
      $.clausula_herda,
      $.clausula_implementa,
      $.clausula_mescla,
    ),

    clausula_herda: ($) => seq(P.herda(), sep1($._tipo, ',')),
    clausula_implementa: ($) => seq(P.implementa(), sep1($._tipo, ',')),
    clausula_mescla: ($) => seq(P.mescla(), sep1($._tipo, ',')),

    corpo_classe: ($) => seq(
      '{',
      repeat(seq($._membro, optional($._separador_membro))),
      '}',
    ),

    corpo_enumeracao: ($) => seq(
      '{',
      repeat(seq(choice($.variante, $._membro), optional($._separador_membro))),
      '}',
    ),

    _separador_membro: ($) => choice(',', ';', $._fim_automatico),

    // Círculo(raio: real)   Ponto
    variante: ($) => prec.dynamic(2, seq(
      field('nome', $._nome_membro),
      optional(field('campos', $.parametros)),
    )),

    _membro: ($) => choice(
      alias($.classe_aninhada, $.declaracao_classe),
      alias($.interface_aninhada, $.declaracao_interface),
      alias($.registro_aninhado, $.declaracao_registro),
      alias($.enumeracao_aninhada, $.declaracao_enumeracao),
      $.campo,
      $.metodo,
      $.construtor,
      $.definicao_operador,
      $.acessor,
      $.bloco_membros,
    ),

    _modificadores: ($) => repeat1(choice(
      $.decorador,
      $.visibilidade,
      $.modificador,
    )),

    visibilidade: ($) => choice(P.publico(), P.privado(), P.protegido()),

    modificador: ($) => choice(P.estatico(), P.abstrato(), 'final', P.padrao()),

    // dentro de outra classe: `privado classe No { }`, `público enumeração Cor { }`
    classe_aninhada: ($) => seq(
      optional($._modificadores),
      P.classe(),
      repeat(choice(alias(P.abstrato(), $.modificador), alias('final', $.modificador))),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    interface_aninhada: ($) => seq(
      optional($._modificadores),
      P.interface(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    registro_aninhado: ($) => seq(
      optional($._modificadores),
      P.registro(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_classe),
    ),

    enumeracao_aninhada: ($) => seq(
      optional($._modificadores),
      P.enumeracao(),
      field('nome', $._nome),
      optional(field('genericos', $.parametros_genericos)),
      repeat($._clausula_classe),
      field('corpo', $.corpo_enumeracao),
    ),

    // privado { ... }    estático { ... }    abstrato { ... }
    bloco_membros: ($) => seq(
      $._modificadores,
      '{',
      repeat(seq($._membro, optional($._separador_membro))),
      '}',
    ),

    // `contém(x)` também vale como nome de método
    _nome_membro: ($) => choice(
      $._nome,
      alias(P.contem(), $.identificador),
    ),

    // nome: texto    privado saldo: real = 0    const LIMITE: inteiro = 3
    campo: ($) => seq(
      optional($._modificadores),
      optional(choice(P.var(), P.const())),
      field('nome', $._nome_membro),
      choice(
        seq(
          ':',
          field('tipo', $._tipo),
          optional(field('acessores', $.acessores_automaticos)),
          optional(seq('=', field('valor', $._expressao))),
        ),
        seq('=', field('valor', $._expressao)),
      ),
    ),

    // saldo: real { obter; privado definir; }   x: inteiro { obter; }
    acessores_automaticos: ($) => seq(
      '{',
      alias('obter', $.acessor_automatico),
      ';',
      optional(seq(optional($.visibilidade), alias('definir', $.acessor_automatico), ';')),
      '}',
    ),

    metodo: ($) => seq(
      optional($._modificadores),
      field('nome', $._nome_membro),
      optional(field('genericos', $.parametros_genericos)),
      field('parametros', $.parametros),
      optional(seq(':', field('retorno', $._tipo))),
      optional(field('corpo', $.bloco)),
    ),

    construtor: ($) => seq(
      optional($._modificadores),
      P.construtor(),
      field('parametros', $.parametros),
      field('corpo', $.bloco),
    ),

    // operador +(outro: Vetor): Vetor { ... }   operador []=(i: inteiro, v: T) { ... }
    definicao_operador: ($) => seq(
      optional($._modificadores),
      P.operador(),
      field('operador', choice(
        '==', '+', '-', '*', '/', '\\', '%', '**', '<',
        seq('[', ']'), seq('[', ']', '='),
        'chamar',
      )),
      field('parametros', $.parametros),
      optional(seq(':', field('retorno', $._tipo))),
      optional(field('corpo', $.bloco)),
    ),

    // obter saldo: real { ... }   definir limite(v: real) { ... }
    acessor: ($) => seq(
      optional($._modificadores),
      field('tipo_acessor', choice('obter', 'definir')),
      field('nome', $._nome),
      optional(field('parametros', $.parametros)),
      optional(seq(':', field('retorno', $._tipo))),
      field('corpo', $.bloco),
    ),

    // ------------------------------------------------------------------
    // Tipos

    _tipo: ($) => choice(
      $.tipo_simples,
      $.tipo_vetor,
      $.tipo_opcional,
      $.tipo_tupla,
      $.tipo_funcao,
    ),

    tipo_simples: ($) => prec.right(seq(
      field('nome', choice($._nome, $.nome_pontuado)),
      optional(field('argumentos', $.argumentos_tipo)),
    )),

    argumentos_tipo: ($) => seq('<', sep1($._tipo, ','), '>'),

    tipo_vetor: ($) => seq(field('elemento', $._tipo), '[', ']'),

    tipo_opcional: ($) => seq(field('tipo', $._tipo), '?'),

    tipo_tupla: ($) => seq('(', lista($._tipo), ')'),

    // (inteiro, inteiro) => inteiro    função(real): real
    tipo_funcao: ($) => choice(
      prec.right(seq('(', lista($._tipo), ')', '=>', field('retorno', $._tipo))),
      prec.right(seq(P.funcao(), '(', lista($._tipo), ')', optional(seq(':', field('retorno', $._tipo))))),
    ),

    nome_pontuado: ($) => prec.left(seq(
      $._nome,
      repeat1(seq('.', $._nome)),
    )),

    // ------------------------------------------------------------------
    // Expressões

    _expressao: ($) => choice(
      $.funcao_seta,
      $.expressao_ternaria,
      $.expressao_binaria,
      $.intervalo,
      $.expressao_unaria,
      $.teste_tipo,
      $._posfixa,
    ),

    expressao_ternaria: ($) => prec.right(PREC.ternario, seq(
      field('condicao', $._expressao),
      '?',
      field('consequencia', $._expressao),
      ':',
      field('alternativa', $._expressao),
    )),

    expressao_binaria: ($) => {
      const tabela = [
        [prec.right, PREC.coalescencia, choice('??', '?:')],
        [prec.left, PREC.ou, P.ou()],
        [prec.left, PREC.e, P.e()],
        [prec.left, PREC.comparacao, choice(
          '==', '!=', '<', '<=', '>', '>=', P.em(), P.contem(),
          seq(P.nao(), P.em()), seq(P.nao(), P.contem()),
        )],
        [prec.left, PREC.bit_ou, '|'],
        [prec.left, PREC.bit_xou, '^'],
        [prec.left, PREC.bit_e, '&'],
        [prec.left, PREC.deslocamento, choice('<<', '>>')],
        [prec.left, PREC.aditiva, choice('+', '-')],
        [prec.left, PREC.multiplicativa, choice('*', '/', '\\', '%')],
        [prec.right, PREC.potencia, '**'],
      ];
      return choice(...tabela.map(([assoc, p, op]) =>
        // @ts-ignore
        assoc(p, seq(
          field('esquerda', $._expressao),
          field('operador', op),
          field('direita', $._expressao),
        )),
      ));
    },

    // 1..10   0..=n   1..10 passo 2
    intervalo: ($) => prec.left(PREC.intervalo, seq(
      field('inicio', $._expressao),
      field('operador', choice('..', '..=')),
      field('fim', $._expressao),
      optional(seq('passo', field('passo', $._expressao))),
    )),

    expressao_unaria: ($) => choice(
      prec(PREC.nao, seq(field('operador', P.nao()), field('operando', $._expressao))),
      prec(PREC.unaria, seq(field('operador', choice('-', '+', '~', '!')), field('operando', $._expressao))),
    ),

    // x é Gato    x não é Gato
    teste_tipo: ($) => prec.left(PREC.comparacao, seq(
      field('valor', $._expressao),
      optional(P.nao()),
      pr('é'),
      field('tipo', $._tipo),
    )),

    _posfixa: ($) => choice(
      $.chamada,
      $.acesso_membro,
      $.acesso_indice,
      $.fatia,
      $.desembrulhar,
      $._primaria,
    ),

    chamada: ($) => prec(PREC.posfixa, seq(
      field('funcao', $._posfixa),
      field('argumentos', $.argumentos),
    )),

    argumentos: ($) => seq(
      '(',
      lista(choice($._expressao, $.argumento_espalhado, $.argumento_nomeado, $.laco_valor)),
      ')',
    ),

    // soma(...valores): a lista entra no parâmetro com `...`
    argumento_espalhado: ($) => seq('...', field('valor', $._expressao)),

    // formatar(x, casas: 2)
    argumento_nomeado: ($) => seq(
      field('nome', $._nome),
      ':',
      field('valor', $._expressao),
    ),

    // a.b   a?.b   t.0
    acesso_membro: ($) => prec(PREC.posfixa, seq(
      field('objeto', $._posfixa),
      choice('.', '?.'),
      field('propriedade', choice(
        $._nome,
        alias(choice(...comDecompostas(RESERVADAS)), $.identificador),
        $.inteiro,
      )),
    )),

    acesso_indice: ($) => prec(PREC.posfixa, seq(
      field('objeto', $._posfixa),
      '[',
      field('indice', $._expressao),
      ']',
    )),

    // v[1:3]   v[:2]   v[3:]   v[:]   v[::-1]
    fatia: ($) => prec(PREC.posfixa, seq(
      field('objeto', $._posfixa),
      '[',
      optional(field('inicio', $._expressao)),
      ':',
      optional(field('fim', $._expressao)),
      optional(seq(':', optional(field('passo', $._expressao)))),
      ']',
    )),

    // opcional!
    desembrulhar: ($) => prec(PREC.posfixa, seq(field('valor', $._posfixa), '!')),

    _primaria: ($) => choice(
      $.inteiro,
      $.real,
      $.texto,
      $.texto_multilinha,
      $.texto_cru,
      $.caractere,
      $.verdadeiro,
      $.falso,
      $.nulo,
      $.isto,
      $.super,
      $._nome_expressao,
      $.expressao_parentizada,
      $.tupla,
      $.vetor,
      $.dicionario,
      $.conjunto,
      $.funcao_anonima,
      $.tipo_de,
      $.se_expressao,
      $.expressao_medir,
      $.importacao_dinamica,
      $.expressao_novo,
      $.regex,
      $.compreensao_vetor,
      $.compreensao_dicionario,
      $.compreensao_conjunto,
    ),

    _nome_expressao: ($) => $._nome,

    expressao_parentizada: ($) => seq('(', $._expressao, ')'),

    // (1, "a")   (x,)
    tupla: ($) => seq(
      '(',
      $._expressao,
      ',',
      optional(seq(sep1($._expressao, ','), optional(','))),
      ')',
    ),

    vetor: ($) => seq('[', lista($._expressao), ']'),

    // {"a": 1}   {:}   {}
    dicionario: ($) => seq(
      '{',
      choice(
        ':',
        lista($.par),
      ),
      '}',
    ),

    par: ($) => seq(
      field('chave', $._expressao),
      ':',
      field('valor', $._expressao),
    ),

    // #{1, 2, 3}
    conjunto: ($) => seq('#', '{', lista($._expressao), '}'),

    // x => x * 2    (a, b) => a + b    (x: inteiro): inteiro => { ... }
    funcao_seta: ($) => prec.right(PREC.seta, seq(
      choice(
        field('parametro', $._nome),
        seq(
          field('parametros', $.parametros),
          optional(seq(':', field('retorno', $._tipo))),
        ),
      ),
      '=>',
      field('corpo', choice($.bloco, $._expressao)),
    )),

    // função(x: inteiro): inteiro { retorna x }
    funcao_anonima: ($) => seq(
      P.funcao(),
      optional(field('genericos', $.parametros_genericos)),
      field('parametros', $.parametros),
      optional(seq(':', field('retorno', $._tipo))),
      field('corpo', $.bloco),
    ),

    // tipo de x
    tipo_de: ($) => prec(PREC.unaria, seq('tipo', 'de', field('valor', $._expressao))),

    // se a > b { a } senão { b }
    se_expressao: ($) => prec.dynamic(-1, seq(
      P.se(),
      field('condicao', $._expressao),
      field('consequencia', $.bloco_valor),
      P.senao(),
      field('alternativa', choice($.bloco_valor, $.se_expressao)),
    )),

    bloco_valor: ($) => seq('{', $._expressao, '}'),

    // var achou = para cada x em v { se x > 10 { sustar x } } senão { -1 }
    laco_valor: ($) => prec.dynamic(-1, prec.right(seq(
      field('laco', choice(
        $.instrucao_para,
        $.instrucao_para_cada,
        $.instrucao_para_c,
        $.instrucao_enquanto,
        $.instrucao_fazer,
        $.instrucao_repita,
      )),
      optional(seq(P.senao(), field('alternativa', $.bloco_valor))),
    ))),

    // var par = externo: para cada a em v { ... } senão { nulo }
    // (com rótulo, só depois de `=` e de `retorna`)
    _laco_valor_rotulado: ($) => prec.right(seq(
      field('rotulo', $._nome),
      ':',
      field('laco', choice(
        $.instrucao_para,
        $.instrucao_para_cada,
        $.instrucao_para_c,
        $.instrucao_enquanto,
        $.instrucao_fazer,
        $.instrucao_repita,
      )),
      optional(seq(P.senao(), field('alternativa', $.bloco_valor))),
    )),

    // O laço só vale como valor depois de `=`, de `retorna` e como argumento
    // (no começo de uma linha ele é sempre instrução).
    _valor_atribuido: ($) => choice(
      $._expressao,
      $.laco_valor,
      alias($._laco_valor_rotulado, $.laco_valor),
    ),

    // medir { ordenar(v) }
    expressao_medir: ($) => prec(1, seq('medir', field('corpo', $.bloco))),

    // importar("_modulos/saudacao")
    importacao_dinamica: ($) => seq(
      P.importar(),
      '(',
      field('modulo', $._expressao),
      ')',
    ),

    // [x * x para cada x em v se x > 0]
    compreensao_vetor: ($) => seq(
      '[',
      field('elemento', $._expressao),
      repeat1($._clausula_compreensao),
      ']',
    ),

    // {n: n.tamanho() para cada n em nomes}
    compreensao_dicionario: ($) => seq(
      '{',
      field('chave', $._expressao),
      ':',
      field('valor', $._expressao),
      repeat1($._clausula_compreensao),
      '}',
    ),

    // #{c para cada c em "banana"}
    compreensao_conjunto: ($) => seq(
      '#',
      '{',
      field('elemento', $._expressao),
      repeat1($._clausula_compreensao),
      '}',
    ),

    _clausula_compreensao: ($) => choice(
      $.clausula_para,
      $.clausula_se,
    ),

    clausula_para: ($) => seq(
      P.para(),
      'cada',
      field('padrao', $._padrao_laco),
      P.em(),
      field('iteravel', $._expressao),
    ),

    clausula_se: ($) => seq(P.se(), field('condicao', $._expressao)),

    // novo Conta("Ana")   novo Pilha<inteiro>()   novo geo.Ponto(1, 2)
    expressao_novo: ($) => seq(
      P.novo(),
      field('classe', choice($._nome, $.nome_pontuado)),
      optional(field('argumentos_tipo', $.argumentos_tipo)),
      field('argumentos', $.argumentos),
    ),

    isto: (_) => 'isto',
    super: (_) => 'super',
    verdadeiro: (_) => 'verdadeiro',
    falso: (_) => 'falso',
    nulo: (_) => 'nulo',

    // ------------------------------------------------------------------
    // Literais

    inteiro: (_) => token(choice(
      /0[xX][0-9a-fA-F_]+/,
      /0[bB][01_]+/,
      /0[oO][0-7_]+/,
      /[0-9][0-9_]*g?/,
    )),

    real: (_) => token(choice(
      /[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9]+)?/,
      /[0-9][0-9_]*[eE][+-]?[0-9]+/,
    )),

    texto: ($) => choice(
      seq(
        '"',
        repeat(choice(
          alias($._conteudo_texto_duplo, $.conteudo_texto),
          $.sequencia_escape,
          $.interpolacao,
        )),
        token.immediate('"'),
      ),
      seq(
        '\'',
        repeat(choice(
          alias($._conteudo_texto_simples, $.conteudo_texto),
          $.sequencia_escape,
          $.interpolacao,
        )),
        token.immediate('\''),
      ),
    ),

    sequencia_escape: (_) => token.immediate(seq(
      '\\',
      choice(
        /u\{[0-9a-fA-F]+\}/,
        /x[0-9a-fA-F]{2}/,
        /[^\n]/,
      ),
    )),

    // r/\d{5}-\d{3}/   r/^[a-z]+$/i
    regex: ($) => seq(
      token(prec(1, 'r/')),
      field('padrao', $.padrao_regex),
      token.immediate('/'),
      optional(field('opcoes', $.opcoes_regex)),
    ),

    padrao_regex: (_) => token.immediate(prec(1, repeat1(choice(
      /[^\/\\\[\n]/,
      /\\[^\n]/,
      seq('[', repeat(choice(/[^\]\\\n]/, /\\[^\n]/)), ']'),
    )))),

    opcoes_regex: (_) => token.immediate(/[a-zA-Z]+/),

    // ${expressão}   ${valor:.2}
    interpolacao: ($) => seq(
      token.immediate('${'),
      field('expressao', $._expressao),
      optional(field('formato', $.formato)),
      '}',
    ),

    formato: (_) => token(/:\.[0-9]+/),

    // c"C:\pasta\arquivo"
    texto_cru: (_) => token(seq('c"', /[^"\n]*/, '"')),

    // `a`
    caractere: (_) => token(seq(
      '`',
      choice(/[^`\\\n]/, /\\u\{[0-9a-fA-F]+\}/, /\\x[0-9a-fA-F]{2}/, /\\[^\n]/),
      '`',
    )),

    _nome: ($) => choice(
      $.identificador,
      alias(choice(...comDecompostas(CONTEXTUAIS)), $.identificador),
    ),

    // As marcas combinantes (\p{M}) valem dentro do nome: `média` escrito
    // como `e` seguido do acento é o mesmo nome que `média` composto.
    identificador: (_) => /[\p{L}_][\p{L}\p{M}\p{N}_]*/u,
  },
});
