; Regiões que podem ser dobradas no editor.

[
  (bloco)
  (corpo_classe)
  (corpo_enumeracao)
  (bloco_membros)
  (declaracao_externa)
  (instrucao_escolha)
  (caso)
  (caso_padrao)
  (vetor)
  (dicionario)
  (conjunto)
  (compreensao_vetor)
  (compreensao_dicionario)
  (compreensao_conjunto)
  (argumentos)
  (parametros)
  (texto_multilinha)
  (comentario)
] @fold

(programa
  (importacao)+ @fold)

; Blocos no estilo do VisuAlg, da linha que abre até a palavra que fecha.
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
  (instrucao_repita
    (bloco_palavras))
] @fold
