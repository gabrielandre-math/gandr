; Recuo no Zed: @indent marca o nó cujo conteúdo recua, @end o delimitador
; que fecha o recuo. Escrito à mão (o Zed não usa a convenção do
; nvim-treesitter).

(bloco "}" @end) @indent
(bloco_valor "}" @end) @indent
(corpo_classe "}" @end) @indent
(corpo_enumeracao "}" @end) @indent
(bloco_membros "}" @end) @indent
(instrucao_escolha "}" @end) @indent
(vetor "]" @end) @indent
(dicionario "}" @end) @indent
(conjunto "}" @end) @indent
(compreensao_vetor "]" @end) @indent
(compreensao_dicionario "}" @end) @indent
(compreensao_conjunto "}" @end) @indent
(argumentos ")" @end) @indent
(parametros ")" @end) @indent
(tupla ")" @end) @indent

(caso) @indent
(caso_padrao) @indent

; Blocos no estilo do VisuAlg: `faça ... fimpara`, `então ... fimse`.
(instrucao_para "fimpara" @end) @indent
(instrucao_para_cada "fimpara" @end) @indent
(instrucao_para_c "fimpara" @end) @indent
(instrucao_enquanto "fimenquanto" @end) @indent
(instrucao_se "fimse" @end) @indent
(instrucao_escolha "fimescolha" @end) @indent
(instrucao_repita (bloco_palavras) "até" @end) @indent
