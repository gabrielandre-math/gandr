; Linguagens embutidas no código Gandr.

; Comentários de documentação usam marcações no estilo JSDoc
; (@parametro, @retorna, @exemplo...).
((comentario) @injection.content
  (#match? @injection.content "^/[*][*][^*]")
  (#set! injection.language "jsdoc"))

; Comentários comuns: marcações como TODO e FIXME.
((comentario) @injection.content
  (#set! injection.language "comment"))

; O corpo de um regex literal (r/.../): realce de expressão regular.
((padrao_regex) @injection.content
  (#set! injection.language "regex"))
