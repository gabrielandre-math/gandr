; Indentação automática (convenção do nvim-treesitter e do Helix).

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
