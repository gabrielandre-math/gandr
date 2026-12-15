; Estrutura do arquivo (painel de estrutura e busca de símbolos do Zed).

(declaracao_funcao
  "função" @context
  nome: (_) @name) @item

(declaracao_classe
  "classe" @context
  nome: (_) @name) @item

(declaracao_interface
  nome: (_) @name) @item

(declaracao_registro
  nome: (_) @name) @item

(declaracao_mescla
  nome: (_) @name) @item

(declaracao_enumeracao
  nome: (_) @name) @item

(declaracao_extensao
  alvo: (_) @name) @item

(apelido_tipo
  nome: (_) @name) @item

(declaracao_modulo
  nome: (_) @name) @item

(metodo
  nome: (_) @name) @item

(construtor
  "construtor" @name) @item

(acessor
  tipo_acessor: _ @context
  nome: (_) @name) @item

(definicao_operador
  "operador" @context
  operador: _ @name) @item

(campo
  nome: (_) @name) @item

(variante
  nome: (_) @name) @item

(programa
  (declaracao_variavel
    nome: (identificador) @name) @item)
