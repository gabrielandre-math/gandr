; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/locals.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

[
  (programa)
  (bloco)
  (declaracao_funcao)
  (funcao_anonima)
  (funcao_seta)
  (metodo)
  (construtor)
  (acessor)
  (definicao_operador)
  (declaracao_classe)
  (declaracao_interface)
  (declaracao_mescla)
  (declaracao_registro)
  (declaracao_enumeracao)
  (declaracao_extensao)
  (instrucao_para)
  (instrucao_para_cada)
  (instrucao_para_c)
  (clausula_pegue)
  (instrucao_tendo)
  (instrucao_se)
  (instrucao_enquanto)
  (caso)
  (contar_operacoes)
  (compreensao_vetor)
  (compreensao_dicionario)
  (compreensao_conjunto)
] @local.scope

; Definições ------------------------------------------------------------

(declaracao_variavel
  nome: (identificador) @local.definition)

(declaracao_variavel
  nome: (padrao_tupla
    (identificador) @local.definition))

(declaracao_variavel
  nome: (padrao_vetor
    (identificador) @local.definition))

(declaracao_variavel
  nome: (padrao_registro
    (campo_padrao_registro
      campo: (identificador) @local.definition
      !padrao)))

(campo_padrao_registro
  padrao: (identificador) @local.definition)

(padrao_resto
  nome: (identificador) @local.definition)

; nomes ligados por um padrão do `caso`, de `se var` e de `enquanto var`
(caso
  padrao: (identificador) @local.definition)

(instrucao_se
  padrao: (identificador) @local.definition)

(instrucao_enquanto
  padrao: (identificador) @local.definition)

(padrao_tupla
  (identificador) @local.definition)

(padrao_vetor
  (identificador) @local.definition)

(padrao_construtor
  (identificador) @local.definition)

(campo_padrao
  padrao: (identificador) @local.definition)

(padrao_tipo
  nome: (identificador) @local.definition)

(clausula_para
  padrao: (identificador) @local.definition)

(clausula_para
  padrao: (padrao_tupla
    (identificador) @local.definition))

(contar_operacoes
  variavel: (identificador) @local.definition)

(instrucao_tendo
  nome_valor: (identificador) @local.definition)

(apelido_tipo
  nome: (identificador) @local.definition)

(declaracao_funcao
  nome: (identificador) @local.definition)

(assinatura_externa
  nome: (identificador) @local.definition)

(parametro
  nome: (identificador) @local.definition)

(funcao_seta
  parametro: (identificador) @local.definition)

(instrucao_para
  variavel: (identificador) @local.definition)

(instrucao_para_cada
  padrao: (identificador) @local.definition)

(instrucao_para_cada
  padrao: (padrao_tupla
    (identificador) @local.definition))

(clausula_pegue
  nome: (identificador) @local.definition)

(instrucao_tendo
  nome: (identificador) @local.definition)

(item_importacao
  nome: (identificador) @local.definition
  !apelido)

(item_importacao
  apelido: (identificador) @local.definition)

(importacao
  apelido: (identificador) @local.definition)

(declaracao_classe
  nome: (identificador) @local.definition)

(declaracao_interface
  nome: (identificador) @local.definition)

(declaracao_mescla
  nome: (identificador) @local.definition)

(declaracao_registro
  nome: (identificador) @local.definition)

(declaracao_enumeracao
  nome: (identificador) @local.definition)

(parametro_generico
  nome: (identificador) @local.definition)

(campo
  nome: (identificador) @local.definition)

(metodo
  nome: (identificador) @local.definition)

; Referências -----------------------------------------------------------

(identificador) @local.reference
