; Gerado por editores/gerar-consultas.js a partir de
; editores/tree-sitter-gandr/queries/injections.scm. Não edite aqui: edite a fonte e rode
; `node editores/gerar-consultas.js`.

((comentario) @injection.content
  (#match? @injection.content "^/[*][*][^*]")
  (#set! injection.language "jsdoc"))

; Comentários comuns: marcações como TODO e FIXME.
((comentario) @injection.content
  (#set! injection.language "comment"))

; O corpo de um regex literal (r/.../): realce de expressão regular.
((padrao_regex) @injection.content
  (#set! injection.language "regex"))
