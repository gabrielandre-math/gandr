; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/folds.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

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
