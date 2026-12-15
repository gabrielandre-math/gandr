; Botões de executar na margem do Zed. A etiqueta (tag) escolhe as tarefas
; de tasks.json; as capturas sem `_` viram variáveis ZED_CUSTOM_<nome>.

; O programa: um botão na primeira instrução do arquivo.
(
  (programa
    .
    (_) @run)
  (#set! tag gandr-programa)
)

; Testes marcados com @teste.
(
  (declaracao_funcao
    (decorador
      nome: (identificador) @_decorador
      (#eq? @_decorador "teste"))
    nome: (identificador) @run @nome_teste)
  (#set! tag gandr-teste)
)

; Testes na forma teste("nome", função() { ... }).
(
  (instrucao_expressao
    (chamada
      funcao: (identificador) @_teste @run
      argumentos: (argumentos
        .
        (texto
          (conteudo_texto) @nome_teste)))
    (#eq? @_teste "teste"))
  (#set! tag gandr-teste)
)
