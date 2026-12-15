; Escopos, definições e referências do Gandr.

; Escopos ---------------------------------------------------------------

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
] @local.scope

; Definições ------------------------------------------------------------

(declaracao_variavel
  nome: (identificador) @local.definition.var)

(declaracao_variavel
  nome: (padrao_tupla
    (identificador) @local.definition.var))

(declaracao_funcao
  nome: (identificador) @local.definition.function)

(parametro
  nome: (identificador) @local.definition.parameter)

(funcao_seta
  parametro: (identificador) @local.definition.parameter)

(instrucao_para
  variavel: (identificador) @local.definition.var)

(instrucao_para_cada
  padrao: (identificador) @local.definition.var)

(instrucao_para_cada
  padrao: (padrao_tupla
    (identificador) @local.definition.var))

(clausula_pegue
  nome: (identificador) @local.definition.var)

(instrucao_tendo
  nome: (identificador) @local.definition.var)

(item_importacao
  nome: (identificador) @local.definition.import
  !apelido)

(item_importacao
  apelido: (identificador) @local.definition.import)

(importacao
  apelido: (identificador) @local.definition.import)

(declaracao_classe
  nome: (identificador) @local.definition.type)

(declaracao_interface
  nome: (identificador) @local.definition.type)

(declaracao_mescla
  nome: (identificador) @local.definition.type)

(declaracao_registro
  nome: (identificador) @local.definition.type)

(declaracao_enumeracao
  nome: (identificador) @local.definition.type)

(parametro_generico
  nome: (identificador) @local.definition.type)

(campo
  nome: (identificador) @local.definition.field)

(metodo
  nome: (identificador) @local.definition.method)

; Referências -----------------------------------------------------------

(identificador) @local.reference
