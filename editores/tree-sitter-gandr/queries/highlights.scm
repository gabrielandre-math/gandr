; Realce de sintaxe do Gandr.
; Os nomes das capturas seguem a convenção usada pelos editores
; (nvim-treesitter, Helix, Zed): @keyword, @function, @type...
; Como no tree-sitter, o primeiro padrão que casa vale: os padrões
; específicos vêm antes e os nomes em geral ficam no fim do arquivo.

; Funções e métodos -----------------------------------------------------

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
  funcao: (identificador) @function.call)

(chamada
  funcao: (acesso_membro
    propriedade: (identificador) @function.method.call))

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
  nome: (identificador) @variable.member)

(acesso_membro
  propriedade: (identificador) @variable.member)

(acesso_membro
  propriedade: (inteiro) @variable.member)

(variante
  nome: (identificador) @constant)

(par
  chave: (identificador) @variable.member)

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
  nome: (identificador) @type.definition)

(declaracao_interface
  nome: (identificador) @type.definition)

(declaracao_mescla
  nome: (identificador) @type.definition)

(declaracao_registro
  nome: (identificador) @type.definition)

(declaracao_enumeracao
  nome: (identificador) @type.definition)

(expressao_novo
  classe: (identificador) @constructor)

(expressao_novo
  classe: (nome_pontuado
    (identificador) @constructor .))

(apelido_tipo
  nome: (identificador) @type.definition)

; Padrões ---------------------------------------------------------------

((identificador) @variable.builtin
  (#eq? @variable.builtin "_"))

(padrao_construtor
  nome: (identificador) @constructor)

(padrao_construtor
  nome: (nome_pontuado
    (identificador) @constructor .))

(campo_padrao
  nome: (identificador) @variable.member)

(campo_padrao_registro
  campo: (identificador) @variable.member)

((padrao_tipo
  tipo: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "inteiroGrande" "real" "decimal" "lógico" "logico"
    "caractere" "texto" "vetor" "dicionário" "dicionario" "conjunto"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(padrao_tipo
  tipo: (_) @type)

(numero_negativo
  "-" @number)

; Módulos ---------------------------------------------------------------

(importacao
  modulo: (identificador) @module)

(importacao
  modulo: (nome_pontuado) @module)

(importacao
  apelido: (identificador) @module)

(declaracao_modulo
  nome: (identificador) @module)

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
] @keyword.return

[
  "se"
  "senão"
  "então"
  "fimse"
  "escolha"
  "fimescolha"
  "caso"
] @keyword.conditional

(caso_padrao
  "padrão" @keyword.conditional)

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
] @keyword.repeat

(instrucao_para_cada
  "em" @keyword.repeat)

(clausula_para
  "em" @keyword.repeat)

(contar_operacoes
  [
    "contar"
    "operações"
    "em"
  ] @keyword.repeat)

(clausula_se
  "se" @keyword.conditional)

(laco_valor
  "senão" @keyword.conditional)

(expressao_medir
  "medir" @function.builtin)

(apelido_tipo
  "tipo" @keyword.type)

(substituicao
  "substituir" @keyword.modifier)

(declaracao_modulo
  "módulo" @keyword.import)

(declaracao_externa
  "externo" @keyword.import)

(importacao_dinamica
  "importar" @keyword.import)

[
  "tente"
  "pegue"
  "finalmente"
  "falhar"
  "asserção"
] @keyword.exception

(clausula_pegue
  "quando" @keyword.exception)

[
  "importar"
  "exportar"
  "tudo"
  "como"
] @keyword.import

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
] @keyword.type

[
  "novo"
  "tendo"
  "de"
] @keyword

[
  (visibilidade)
  (modificador)
] @keyword.modifier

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
] @boolean

(nulo) @constant.builtin

(inteiro) @number

(real) @number.float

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

(opcoes_regex) @character.special

(caractere) @character

(sequencia_escape) @string.escape

(formato) @string.special

(interpolacao
  "${" @punctuation.special
  "}" @punctuation.special)

; Comentários -----------------------------------------------------------

(comentario) @comment

((comentario) @comment.documentation
  (#match? @comment.documentation "^/[*][*][^*]"))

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
