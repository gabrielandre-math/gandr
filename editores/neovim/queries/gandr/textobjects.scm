; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/textobjects.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

(declaracao_funcao
  corpo: (bloco
    .
    "{"
    _+ @function.inner
    "}")) @function.outer

(declaracao_funcao) @function.outer

(metodo
  corpo: (bloco
    .
    "{"
    _+ @function.inner
    "}")) @function.outer

(metodo) @function.outer

(construtor
  corpo: (bloco
    .
    "{"
    _+ @function.inner
    "}")) @function.outer

(construtor) @function.outer

(acessor) @function.outer

(definicao_operador) @function.outer

(funcao_anonima
  corpo: (bloco
    .
    "{"
    _+ @function.inner
    "}")) @function.outer

(funcao_seta
  corpo: (_) @function.inner) @function.outer

; Classes e afins --------------------------------------------------------

[
  (declaracao_classe
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inner
      "}"))
  (declaracao_interface
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inner
      "}"))
  (declaracao_registro
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inner
      "}"))
  (declaracao_mescla
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inner
      "}"))
  (declaracao_enumeracao
    corpo: (corpo_enumeracao
      .
      "{"
      _+ @class.inner
      "}"))
  (declaracao_extensao
    corpo: (corpo_classe
      .
      "{"
      _+ @class.inner
      "}"))
] @class.outer

[
  (declaracao_classe)
  (declaracao_interface)
  (declaracao_registro)
  (declaracao_mescla)
  (declaracao_enumeracao)
  (declaracao_extensao)
] @class.outer

; Parâmetros e argumentos -----------------------------------------------

(parametros
  "," @parameter.outer
  .
  (parametro) @parameter.inner @parameter.outer)

(parametros
  .
  (parametro) @parameter.inner @parameter.outer
  .
  ","? @parameter.outer)

(argumentos
  "," @parameter.outer
  .
  (_) @parameter.inner @parameter.outer)

(argumentos
  .
  (_) @parameter.inner @parameter.outer
  .
  ","? @parameter.outer)

; Laços e condições -----------------------------------------------------

[
  (instrucao_enquanto
    corpo: (bloco) @loop.inner)
  (instrucao_fazer
    corpo: (bloco) @loop.inner)
  (instrucao_repita
    corpo: (bloco) @loop.inner)
  (instrucao_para
    corpo: (bloco) @loop.inner)
  (instrucao_para_cada
    corpo: (bloco) @loop.inner)
  (instrucao_para_c
    corpo: (bloco) @loop.inner)
  (instrucao_enquanto
    corpo: (bloco_palavras) @loop.inner)
  (instrucao_repita
    corpo: (bloco_palavras) @loop.inner)
  (instrucao_para
    corpo: (bloco_palavras) @loop.inner)
  (instrucao_para_cada
    corpo: (bloco_palavras) @loop.inner)
  (instrucao_para_c
    corpo: (bloco_palavras) @loop.inner)
] @loop.outer

(instrucao_se
  consequencia: (_) @conditional.inner) @conditional.outer

(instrucao_escolha) @conditional.outer

(caso) @conditional.inner

; Chamadas, blocos, atribuições e comentários ---------------------------

(chamada
  argumentos: (argumentos
    .
    "("
    _+ @call.inner
    ")")) @call.outer

(chamada) @call.outer

(bloco) @block.outer

(atribuicao
  alvo: (_) @assignment.lhs
  valor: (_) @assignment.rhs @assignment.inner) @assignment.outer

(declaracao_variavel
  nome: (_) @assignment.lhs
  valor: (_) @assignment.rhs @assignment.inner) @assignment.outer

(instrucao_retorna
  valor: (_)? @return.inner) @return.outer

(instrucao_produzir
  valor: (_) @return.inner) @return.outer

(comentario) @comment.outer

; Testes (arquivos *.teste.gandr): funções marcadas com @teste.
(declaracao_funcao
  (decorador
    nome: (identificador) @_teste
    (#eq? @_teste "teste"))) @test.outer
