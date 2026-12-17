; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/textobjects.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

(declaracao_funcao
  corpo: (bloco
    .
    "{"
    _+ @function.inside
    "}")) @function.around

(declaracao_funcao) @function.around

(metodo
  corpo: (bloco
    .
    "{"
    _+ @function.inside
    "}")) @function.around

(metodo) @function.around

(construtor
  corpo: (bloco
    .
    "{"
    _+ @function.inside
    "}")) @function.around

(construtor) @function.around

(acessor) @function.around

(definicao_operador) @function.around

(funcao_anonima
  corpo: (bloco
    .
    "{"
    _+ @function.inside
    "}")) @function.around

(funcao_seta
  corpo: (_) @function.inside) @function.around

; Classes e afins --------------------------------------------------------

[
  (declaracao_classe
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inside
      "}"))
  (declaracao_interface
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inside
      "}"))
  (declaracao_registro
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inside
      "}"))
  (declaracao_mescla
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inside
      "}"))
  (declaracao_enumeracao
    corpo: (corpo_enumeracao
      .
      "{"
      _+ @class.inside
      "}"))
  (declaracao_extensao
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inside
      "}"))
] @class.around

[
  (declaracao_classe)
  (declaracao_interface)
  (declaracao_registro)
  (declaracao_mescla)
  (declaracao_enumeracao)
  (declaracao_extensao)
] @class.around

; Parâmetros e argumentos -----------------------------------------------

(parametros
  "," @parameter.around
  .
  (parametro) @parameter.inside @parameter.around)

(parametros
  .
  (parametro) @parameter.inside @parameter.around
  .
  ","? @parameter.around)

(argumentos
  "," @parameter.around
  .
  (_) @parameter.inside @parameter.around)

(argumentos
  .
  (_) @parameter.inside @parameter.around
  .
  ","? @parameter.around)

; Laços e condições -----------------------------------------------------

[
  (instrucao_enquanto
    corpo: (bloco) @loop.inside)
  (instrucao_fazer
    corpo: (bloco) @loop.inside)
  (instrucao_repita
    corpo: (bloco) @loop.inside)
  (instrucao_para
    corpo: (bloco) @loop.inside)
  (instrucao_para_cada
    corpo: (bloco) @loop.inside)
  (instrucao_para_c
    corpo: (bloco) @loop.inside)
  (instrucao_enquanto
    corpo: (bloco_palavras) @loop.inside)
  (instrucao_repita
    corpo: (bloco_palavras) @loop.inside)
  (instrucao_para
    corpo: (bloco_palavras) @loop.inside)
  (instrucao_para_cada
    corpo: (bloco_palavras) @loop.inside)
  (instrucao_para_c
    corpo: (bloco_palavras) @loop.inside)
] @loop.around

(instrucao_se
  consequencia: (_) @conditional.inside) @conditional.around

(instrucao_escolha) @conditional.around

(caso) @conditional.inside

; Chamadas, blocos, atribuições e comentários ---------------------------

(chamada
  argumentos: (argumentos
    .
    "("
    _+ @call.inside
    ")")) @call.around

(chamada) @call.around

(bloco) @block.around

(atribuicao
  alvo: (_) @assignment.lhs
  valor: (_) @assignment.rhs @assignment.inside) @assignment.around

(declaracao_variavel
  nome: (_) @assignment.lhs
  valor: (_) @assignment.rhs @assignment.inside) @assignment.around

(instrucao_retorna
  valor: (_)? @return.inside) @return.around

(instrucao_produzir
  valor: (_) @return.inside) @return.around

(comentario) @comment.around

; Testes (arquivos *.teste.gandr): funções marcadas com @teste.
(declaracao_funcao
  (decorador
    nome: (identificador) @_teste
    (#eq? @_teste "teste"))) @test.around
