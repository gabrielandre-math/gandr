; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/highlights.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

(identificador) @variable

((identificador) @type
  (#match? @type "^[A-ZÁÉÍÓÚÂÊÔÃÕÇ][a-záéíóúâêôãõç]"))

((identificador) @constant
  (#match? @constant "^[A-ZÁÉÍÓÚÂÊÔÃÕÇ][A-ZÁÉÍÓÚÂÊÔÃÕÇ0-9_]+$"))

[
  ","
  "."
  ":"
  ";"
] @punctuation.delimiter

[
  (conjunto
    "#" @punctuation.special)
  (compreensao_conjunto
    "#" @punctuation.special)
]

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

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

((comentario) @comment.documentation
  (#match? @comment.documentation "^/[*][*][^*]"))

(comentario) @comment

(interpolacao
  "${" @punctuation.special
  "}" @punctuation.special)

(formato) @string.special

(sequencia_escape) @string.escape

(caractere) @character

(opcoes_regex) @character.special

(padrao_regex) @string.regexp

(regex
  [
    "r/"
    "/"
  ] @string.regexp)

(texto_cru) @string.special

[
  (texto)
  (texto_multilinha)
] @string

(real) @number.float

(inteiro) @number

(nulo) @constant.builtin

[
  (verdadeiro)
  (falso)
] @boolean

[
  (isto)
  (super)
] @variable.builtin

(definicao_operador
  operador: _ @operator)

(tipo_de
  [
    "tipo"
    "de"
  ] @keyword.operator)

(expressao_binaria
  "em" @keyword.operator)

[
  "e"
  "ou"
  "não"
  "contém"
  "é"
] @keyword.operator

[
  (visibilidade)
  (modificador)
] @keyword.modifier

[
  "novo"
  "tendo"
  "de"
] @keyword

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
  "importar"
  "exportar"
  "tudo"
  "como"
] @keyword.import

(clausula_pegue
  "quando" @keyword.exception)

[
  "tente"
  "pegue"
  "finalmente"
  "falhar"
  "asserção"
] @keyword.exception

(importacao_dinamica
  "importar" @keyword.import)

(declaracao_externa
  "externo" @keyword.import)

(declaracao_modulo
  "módulo" @keyword.import)

(substituicao
  "substituir" @keyword.modifier)

(apelido_tipo
  "tipo" @keyword.type)

(expressao_medir
  "medir" @function.builtin)

(laco_valor
  "senão" @keyword.conditional)

(clausula_se
  "se" @keyword.conditional)

(contar_operacoes
  [
    "contar"
    "operações"
    "em"
  ] @keyword.repeat)

(clausula_para
  "em" @keyword.repeat)

(instrucao_para_cada
  "em" @keyword.repeat)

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

(caso_padrao
  "padrão" @keyword.conditional)

[
  "se"
  "senão"
  "então"
  "fimse"
  "escolha"
  "fimescolha"
  "caso"
] @keyword.conditional

[
  "retorna"
  "produzir"
] @keyword.return

"função" @keyword.function

[
  "var"
  "const"
] @keyword

(diretiva
  codigo: (identificador) @constant)

(diretiva
  valor: (valor_diretiva) @constant.builtin)

(diretiva
  "#" @keyword.directive
  ["nível" "paradigma" "dicas" "formas"] @keyword.directive)

(instrucao_continua
  rotulo: (identificador) @label)

(laco_valor
  rotulo: (identificador) @label)

(instrucao_sustar
  rotulo: (identificador) @label)

(laco_rotulado
  rotulo: (identificador) @label)

(decorador
  "@" @attribute
  nome: (_) @attribute)

(declaracao_modulo
  nome: (identificador) @module)

(importacao
  apelido: (identificador) @module)

(importacao
  modulo: (nome_pontuado) @module)

(importacao
  modulo: (identificador) @module)

(numero_negativo
  "-" @number)

(padrao_tipo
  tipo: (_) @type)

((padrao_tipo
  tipo: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "inteiroGrande" "real" "decimal" "lógico" "logico"
    "caractere" "texto" "vetor" "dicionário" "dicionario" "conjunto"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(campo_padrao_registro
  campo: (identificador) @variable.member)

(campo_padrao
  nome: (identificador) @variable.member)

(padrao_construtor
  nome: (nome_pontuado
    (identificador) @constructor .))

(padrao_construtor
  nome: (identificador) @constructor)

((identificador) @variable.builtin
  (#eq? @variable.builtin "_"))

(apelido_tipo
  nome: (identificador) @type.definition)

(expressao_novo
  classe: (nome_pontuado
    (identificador) @constructor .))

(expressao_novo
  classe: (identificador) @constructor)

(declaracao_enumeracao
  nome: (identificador) @type.definition)

(declaracao_registro
  nome: (identificador) @type.definition)

(declaracao_mescla
  nome: (identificador) @type.definition)

(declaracao_interface
  nome: (identificador) @type.definition)

(declaracao_classe
  nome: (identificador) @type.definition)

(tipo_simples
  nome: (nome_pontuado
    (identificador) @type))

(tipo_simples
  nome: (identificador) @type)

((tipo_simples
  nome: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "inteiroGrande" "longo" "real" "número" "numero" "decimal"
    "lógico" "logico" "caractere" "texto" "vetor" "dicionário"
    "dicionario" "conjunto" "intervalo" "qualquer" "vazio" "nunca"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(par
  chave: (identificador) @variable.member)

(variante
  nome: (identificador) @constant)

(acesso_membro
  propriedade: (inteiro) @variable.member)

(acesso_membro
  propriedade: (identificador) @variable.member)

(campo
  nome: (identificador) @variable.member)

(parametro_generico
  nome: (identificador) @type)

(argumento_nomeado
  nome: (identificador) @variable.parameter)

(funcao_seta
  parametro: (identificador) @variable.parameter)

(parametro
  nome: (identificador) @variable.parameter)

(chamada
  funcao: (acesso_membro
    propriedade: (identificador) @function.method.call))

(chamada
  funcao: (identificador) @function.call)

((chamada
  funcao: (identificador) @type.builtin)
  (#any-of? @type.builtin
    "inteiro" "real" "texto" "lógico" "logico" "caractere" "vetor"
    "conjunto" "dicionário" "dicionario" "decimal" "inteiroGrande"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

((chamada
  funcao: (identificador) @function.builtin)
  (#any-of? @function.builtin
    "escreva" "escrever" "leia" "ler" "ajuda" "tamanho" "intervalo"
    "clonar" "mesmo" "máximo" "mínimo" "somar" "ordenar" "ordenado"
    "mapear" "filtrar" "reduzir" "algum" "todos" "encontrar"
    "encontrarÍndice" "encontrarÚltimo" "encontrarÚltimoÍndice"
    "paraCada" "enumerar" "zipar" "inverter" "arredondar" "absoluto"
    "formatar" "refletir" "tupla"))

(construtor
  "construtor" @constructor)

(acessor
  nome: (identificador) @function.method)

(metodo
  nome: (identificador) @function.method)

(assinatura_externa
  nome: (identificador) @function)

(declaracao_funcao
  nome: (identificador) @function)
