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

((comentario) @comment.doc
  (#match? @comment.doc "^/[*][*][^*]"))

(comentario) @comment

(interpolacao
  "${" @punctuation.special
  "}" @punctuation.special)

(formato) @string.special

(sequencia_escape) @string.escape

(caractere) @string.special

(opcoes_regex) @string.special

(padrao_regex) @string.regex

(regex
  [
    "r/"
    "/"
  ] @string.regex)

(texto_cru) @string.special

[
  (texto)
  (texto_multilinha)
] @string

(real) @number

(inteiro) @number

(nulo) @constant

[
  (verdadeiro)
  (falso)
] @boolean

[
  (isto)
  (super)
] @variable.special

(definicao_operador
  operador: _ @operator)

(tipo_de
  [
    "tipo"
    "de"
  ] @keyword)

(expressao_binaria
  "em" @keyword)

[
  "e"
  "ou"
  "não"
  "contém"
  "é"
] @keyword

[
  (visibilidade)
  (modificador)
] @keyword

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
] @keyword

[
  "importar"
  "exportar"
  "tudo"
  "como"
] @keyword

(clausula_pegue
  "quando" @keyword)

[
  "tente"
  "pegue"
  "finalmente"
  "falhar"
  "asserção"
] @keyword

(importacao_dinamica
  "importar" @keyword)

(declaracao_externa
  "externo" @keyword)

(declaracao_modulo
  "módulo" @keyword)

(substituicao
  "substituir" @keyword)

(apelido_tipo
  "tipo" @keyword)

(expressao_medir
  "medir" @function)

(laco_valor
  "senão" @keyword)

(clausula_se
  "se" @keyword)

(contar_operacoes
  [
    "contar"
    "operações"
    "em"
  ] @keyword)

(clausula_para
  "em" @keyword)

(instrucao_para_cada
  "em" @keyword)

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
] @keyword

(caso_padrao
  "padrão" @keyword)

[
  "se"
  "senão"
  "então"
  "fimse"
  "escolha"
  "fimescolha"
  "caso"
] @keyword

[
  "retorna"
  "produzir"
] @keyword

"função" @keyword

[
  "var"
  "const"
] @keyword

(diretiva
  codigo: (identificador) @constant)

(diretiva
  valor: (valor_diretiva) @constant)

(diretiva
  "#" @preproc
  ["nível" "paradigma" "dicas" "formas"] @preproc)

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
  nome: (identificador) @type)

(importacao
  apelido: (identificador) @type)

(importacao
  modulo: (nome_pontuado) @type)

(importacao
  modulo: (identificador) @type)

(numero_negativo
  "-" @number)

(padrao_tipo
  tipo: (_) @type)

((padrao_tipo
  tipo: (identificador) @type)
  (#any-of? @type
    "inteiro" "inteiroGrande" "real" "decimal" "lógico" "logico"
    "caractere" "texto" "vetor" "dicionário" "dicionario" "conjunto"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(campo_padrao_registro
  campo: (identificador) @property)

(campo_padrao
  nome: (identificador) @property)

(padrao_construtor
  nome: (nome_pontuado
    (identificador) @constructor .))

(padrao_construtor
  nome: (identificador) @constructor)

((identificador) @variable.special
  (#eq? @variable.special "_"))

(apelido_tipo
  nome: (identificador) @type)

(expressao_novo
  classe: (nome_pontuado
    (identificador) @constructor .))

(expressao_novo
  classe: (identificador) @constructor)

(declaracao_enumeracao
  nome: (identificador) @type)

(declaracao_registro
  nome: (identificador) @type)

(declaracao_mescla
  nome: (identificador) @type)

(declaracao_interface
  nome: (identificador) @type)

(declaracao_classe
  nome: (identificador) @type)

(tipo_simples
  nome: (nome_pontuado
    (identificador) @type))

(tipo_simples
  nome: (identificador) @type)

((tipo_simples
  nome: (identificador) @type)
  (#any-of? @type
    "inteiro" "inteiroGrande" "longo" "real" "número" "numero" "decimal"
    "lógico" "logico" "caractere" "texto" "vetor" "dicionário"
    "dicionario" "conjunto" "intervalo" "qualquer" "vazio" "nunca"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

(par
  chave: (identificador) @property)

(variante
  nome: (identificador) @constant)

(acesso_membro
  propriedade: (inteiro) @property)

(acesso_membro
  propriedade: (identificador) @property)

(campo
  nome: (identificador) @property)

(parametro_generico
  nome: (identificador) @type)

(argumento_nomeado
  nome: (identificador) @variable)

(funcao_seta
  parametro: (identificador) @variable)

(parametro
  nome: (identificador) @variable)

(chamada
  funcao: (acesso_membro
    propriedade: (identificador) @function))

(chamada
  funcao: (identificador) @function)

((chamada
  funcao: (identificador) @type)
  (#any-of? @type
    "inteiro" "real" "texto" "lógico" "logico" "caractere" "vetor"
    "conjunto" "dicionário" "dicionario" "decimal" "inteiroGrande"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double"))

((chamada
  funcao: (identificador) @function)
  (#any-of? @function
    "escreva" "escrever" "leia" "ler" "ajuda" "tamanho" "intervalo"
    "clonar" "mesmo" "máximo" "mínimo" "somar" "ordenar" "ordenado"
    "mapear" "filtrar" "reduzir" "algum" "todos" "encontrar"
    "encontrarÍndice" "encontrarÚltimo" "encontrarÚltimoÍndice"
    "paraCada" "enumerar" "zipar" "inverter" "arredondar" "absoluto"
    "formatar" "refletir" "tupla"))

(construtor
  "construtor" @constructor)

(acessor
  nome: (identificador) @function)

(metodo
  nome: (identificador) @function)

(assinatura_externa
  nome: (identificador) @function)

(declaracao_funcao
  nome: (identificador) @function)
