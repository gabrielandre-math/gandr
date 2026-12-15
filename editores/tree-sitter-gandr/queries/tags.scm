; Etiquetas de código (definições e referências), no formato do
; tree-sitter tags: navegação por símbolos e o "ir para definição" do GitHub.

(declaracao_funcao
  nome: (identificador) @name) @definition.function

(assinatura_externa
  nome: (identificador) @name) @definition.function

(metodo
  nome: (identificador) @name) @definition.method

(acessor
  nome: (identificador) @name) @definition.method

(declaracao_classe
  nome: (identificador) @name) @definition.class

(declaracao_registro
  nome: (identificador) @name) @definition.class

(declaracao_mescla
  nome: (identificador) @name) @definition.class

(declaracao_enumeracao
  nome: (identificador) @name) @definition.enum

(declaracao_interface
  nome: (identificador) @name) @definition.interface

(apelido_tipo
  nome: (identificador) @name) @definition.type

(declaracao_modulo
  nome: (identificador) @name) @definition.module

(variante
  nome: (identificador) @name) @definition.constant

(programa
  (declaracao_variavel
    nome: (identificador) @name) @definition.constant)

(chamada
  funcao: (identificador) @name) @reference.call

(chamada
  funcao: (acesso_membro
    propriedade: (identificador) @name)) @reference.call

(expressao_novo
  classe: (identificador) @name) @reference.class

(expressao_novo
  classe: (nome_pontuado
    (identificador) @name .)) @reference.class

(clausula_herda
  (tipo_simples
    nome: (identificador) @name)) @reference.class

(clausula_implementa
  (tipo_simples
    nome: (identificador) @name)) @reference.implementation
