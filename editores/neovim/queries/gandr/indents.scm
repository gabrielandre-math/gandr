; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/indents.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

[
  (bloco)
  (bloco_valor)
  (corpo_classe)
  (corpo_enumeracao)
  (bloco_membros)
  (instrucao_escolha)
  (vetor)
  (dicionario)
  (conjunto)
  (compreensao_vetor)
  (compreensao_dicionario)
  (compreensao_conjunto)
  (padrao_tupla)
  (padrao_vetor)
  (padrao_construtor)
  (argumentos)
  (argumentos_decorador)
  (parametros)
  (tupla)
] @indent.begin

(caso) @indent.begin

; Blocos no estilo do VisuAlg: `faça ... fimpara`, `então ... fimse`.
(instrucao_para
  "fimpara") @indent.begin

(instrucao_para_cada
  "fimpara") @indent.begin

(instrucao_para_c
  "fimpara") @indent.begin

(instrucao_enquanto
  "fimenquanto") @indent.begin

(instrucao_se
  "fimse") @indent.begin

(instrucao_escolha
  "fimescolha") @indent.begin

(instrucao_repita
  (bloco_palavras)) @indent.begin

[
  "fimpara"
  "fimenquanto"
  "fimse"
  "fimescolha"
] @indent.end @indent.branch

(instrucao_repita
  (bloco_palavras)
  "até" @indent.branch)

(caso_padrao) @indent.begin

[
  "}"
  "]"
  ")"
] @indent.end @indent.branch

(caso
  "caso" @indent.branch)

(caso_padrao
  "padrão" @indent.branch)

(clausula_senao
  "senão" @indent.branch)

[
  (comentario)
  (texto_multilinha)
] @indent.auto
