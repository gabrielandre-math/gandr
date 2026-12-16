; Recuo no Helix (capturas @indent e @outdent). Escrito à mão: o Helix não
; usa a convenção @indent.begin do nvim-treesitter.

[
  (bloco)
  (bloco_valor)
  (corpo_classe)
  (corpo_enumeracao)
  (bloco_membros)
  (instrucao_escolha)
  (caso)
  (caso_padrao)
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
] @indent

[
  "}"
  "]"
  ")"
] @outdent

; Blocos no estilo do VisuAlg: `faça ... fimpara`, `então ... senão ... fimse`.
[
  (instrucao_para
    "fimpara")
  (instrucao_para_cada
    "fimpara")
  (instrucao_para_c
    "fimpara")
  (instrucao_enquanto
    "fimenquanto")
  (instrucao_se
    "fimse")
  (instrucao_escolha
    "fimescolha")
  (instrucao_repita
    (bloco_palavras))
] @indent

[
  "fimpara"
  "fimenquanto"
  "fimse"
  "fimescolha"
] @outdent

(instrucao_se
  (clausula_senao
    "senão" @outdent)
  "fimse")

(instrucao_repita
  (bloco_palavras)
  "até" @outdent)
