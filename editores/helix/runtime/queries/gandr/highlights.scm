; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/highlights.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

(declaracao_funcao
  nome: (identificador) @function)

(assinatura_externa
  nome: (identificador) @function)

(metodo
  nome: (identificador) @function.method)

(acessor
  nome: (identificador) @function.method)

(construtor
  "construtor" @constructor)

((chamada
  funcao: (identificador) @function.builtin)
  (#any-of? @function.builtin
    "escreva" "escrever" "leia" "ler" "ajuda" "tamanho" "intervalo"
    "clonar" "mesmo" "máximo" "mínimo" "somar" "ordenar" "ordenado"
    "mapear" "filtrar" "reduzir" "algum" "todos" "encontrar"
    "encontrarÍndice" "encontrarÚltimo" "encontrarÚltimoÍndice"
    "paraCada" "enumerar" "zipar" "inverter" "arredondar" "absoluto"
    "formatar" "refletir" "tupla"))

((chamada
  funcao: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "real" "texto" "lógico" "logico" "caractere" "vetor"
    "conjunto" "dicionário" "dicionario" "decimal" "inteiroGrande"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(chamada
  funcao: (identificador) @function)

(chamada
  funcao: (acesso_membro
    propriedade: (identificador) @function.method))

; Parâmetros ------------------------------------------------------------

(parametro
  nome: (identificador) @variable.parameter)

(funcao_seta
  parametro: (identificador) @variable.parameter)

(argumento_nomeado
  nome: (identificador) @variable.parameter)

(parametro_generico
  nome: (identificador) @type)

; Membros ---------------------------------------------------------------

(campo
  nome: (identificador) @variable.other.member)

(acesso_membro
  propriedade: (identificador) @variable.other.member)

(acesso_membro
  propriedade: (inteiro) @variable.other.member)

(variante
  nome: (identificador) @constant)

(par
  chave: (identificador) @variable.other.member)

; Tipos -----------------------------------------------------------------

((tipo_simples
  nome: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "inteiroGrande" "longo" "real" "número" "numero" "decimal"
    "lógico" "logico" "caractere" "texto" "vetor" "dicionário"
    "dicionario" "conjunto" "intervalo" "qualquer" "vazio" "nunca"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(tipo_simples
  nome: (identificador) @type)

(tipo_simples
  nome: (nome_pontuado
    (identificador) @type))

(declaracao_classe
  nome: (identificador) @type)

(declaracao_interface
  nome: (identificador) @type)

(declaracao_mescla
  nome: (identificador) @type)

(declaracao_registro
  nome: (identificador) @type)

(declaracao_enumeracao
  nome: (identificador) @type)

(expressao_novo
  classe: (identificador) @constructor)

(expressao_novo
  classe: (nome_pontuado
    (identificador) @constructor .))

(apelido_tipo
  nome: (identificador) @type)

; Padrões ---------------------------------------------------------------

((identificador) @variable.builtin
  (#eq? @variable.builtin "_"))

(padrao_construtor
  nome: (identificador) @constructor)

(padrao_construtor
  nome: (nome_pontuado
    (identificador) @constructor .))

(campo_padrao
  nome: (identificador) @variable.other.member)

(campo_padrao_registro
  campo: (identificador) @variable.other.member)

((padrao_tipo
  tipo: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "inteiroGrande" "real" "decimal" "lógico" "logico"
    "caractere" "texto" "vetor" "dicionário" "dicionario" "conjunto"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(padrao_tipo
  tipo: (_) @type)

(numero_negativo
  "-" @constant.numeric.integer)

; Módulos ---------------------------------------------------------------

(importacao
  modulo: (identificador) @namespace)

(importacao
  modulo: (nome_pontuado) @namespace)

(importacao
  apelido: (identificador) @namespace)

(declaracao_modulo
  nome: (identificador) @namespace)

; Decoradores e rótulos ------------------------------------------------

(decorador
  "@" @attribute
  nome: (_) @attribute)

(laco_rotulado
  rotulo: (identificador) @label)

(instrucao_sustar
  rotulo: (identificador) @label)

(laco_valor
  rotulo: (identificador) @label)

(instrucao_continua
  rotulo: (identificador) @label)

; Diretiva ---------------------------------------------------------------

(diretiva
  "#" @keyword.directive
  ["nível" "paradigma" "dicas" "formas"] @keyword.directive)

(diretiva
  valor: (valor_diretiva) @constant.builtin)

(diretiva
  codigo: (identificador) @constant)

; Palavras reservadas ---------------------------------------------------

[
  "var"
  "const"
] @keyword

"função" @keyword.function

[
  "retorna"
  "produzir"
] @keyword.control.return

[
  "se"
  "senão"
  "então"
  "fimse"
  "escolha"
  "fimescolha"
  "caso"
] @keyword.control.conditional

(caso_padrao
  "padrão" @keyword.control.conditional)

[
  "enquanto"
  "fazer"
  "repita"
  "até"
  "para"
  "fimpara"
  "fimenquanto"
  "cada"
  "passo"
  "sustar"
  "continua"
] @keyword.control.repeat

(instrucao_para_cada
  "em" @keyword.control.repeat)

(clausula_para
  "em" @keyword.control.repeat)

(contar_operacoes
  [
    "contar"
    "operações"
    "em"
  ] @keyword.control.repeat)

(clausula_se
  "se" @keyword.control.conditional)

(laco_valor
  "senão" @keyword.control.conditional)

(expressao_medir
  "medir" @function.builtin)

(apelido_tipo
  "tipo" @keyword.storage.type)

(substituicao
  "substituir" @keyword.storage.modifier)

(declaracao_modulo
  "módulo" @keyword.control.import)

(declaracao_externa
  "externo" @keyword.control.import)

(importacao_dinamica
  "importar" @keyword.control.import)

[
  "tente"
  "pegue"
  "finalmente"
  "falhar"
  "asserção"
] @keyword.control.exception

(clausula_pegue
  "quando" @keyword.control.exception)

[
  "importar"
  "exportar"
  "tudo"
  "como"
] @keyword.control.import

[
  "classe"
  "interface"
  "enumeração"
  "registro"
  "extensão"
  "mescla"
  "herda"
  "implementa"
  "operador"
  "obter"
  "definir"
  (acessor_automatico)
] @keyword.storage.type

[
  "novo"
  "tendo"
  "de"
] @keyword

[
  (visibilidade)
  (modificador)
] @keyword.storage.modifier

[
  "e"
  "ou"
  "não"
  "contém"
  "é"
] @keyword.operator

(expressao_binaria
  "em" @keyword.operator)

(tipo_de
  [
    "tipo"
    "de"
  ] @keyword.operator)

(definicao_operador
  operador: _ @operator)

; Literais ---------------------------------------------------------------

[
  (isto)
  (super)
] @variable.builtin

[
  (verdadeiro)
  (falso)
] @constant.builtin.boolean

(nulo) @constant.builtin

(inteiro) @constant.numeric.integer

(real) @constant.numeric.float

[
  (texto)
  (texto_multilinha)
] @string

(texto_cru) @string.special

(regex
  [
    "r/"
    "/"
  ] @string.regexp)

(padrao_regex) @string.regexp

(opcoes_regex) @constant.character

(caractere) @constant.character

(sequencia_escape) @constant.character.escape

(formato) @string.special

(interpolacao
  "${" @punctuation.special
  "}" @punctuation.special)

; Comentários -----------------------------------------------------------

(comentario) @comment

((comentario) @comment.block.documentation
  (#match? @comment.block.documentation "^/[*][*][^*]"))

; Operadores e pontuação ------------------------------------------------

[
  "="
  "<-"
  "+="
  "-="
  "*="
  "/="
  "\\="
  "%="
  "**="
  "&="
  "|="
  "^="
  "<<="
  ">>="
  "??="
  "+"
  "-"
  "*"
  "/"
  "\\"
  "%"
  "**"
  "++"
  "--"
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&"
  "|"
  "^"
  "~"
  "<<"
  ">>"
  ".."
  "..="
  "??"
  "?:"
  "?"
  "!"
  "=>"
  "?."
  "..."
] @operator

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

[
  (conjunto
    "#" @punctuation.special)
  (compreensao_conjunto
    "#" @punctuation.special)
]

[
  ","
  "."
  ":"
  ";"
] @punctuation.delimiter

; Nomes em geral ---------------------------------------------------------

((identificador) @constant
  (#match? @constant "^[A-ZÁÉÍÓÚÂÊÔÃÕÇ][A-ZÁÉÍÓÚÂÊÔÃÕÇ0-9_]+$"))

((identificador) @type
  (#match? @type "^[A-ZÁÉÍÓÚÂÊÔÃÕÇ][a-záéíóúâêôãõç]"))

(identificador) @variable
