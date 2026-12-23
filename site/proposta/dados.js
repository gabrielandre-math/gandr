// Gerado por gerar-dados.mjs: respostas do próprio Gandr.
window.DADOS = {
  "passos": [
    {
      "linha": 10,
      "frase": "criou a variável `notas` com [7, 4, 9, 10, 6]"
    },
    {
      "linha": 11,
      "frase": "chamou `maior` com v = [7, 4, 9, 10, 6]"
    },
    {
      "linha": 3,
      "frase": "criou a variável `topo` com 7"
    },
    {
      "linha": 4,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 4,
      "frase": "criou a variável `x` com 7"
    },
    {
      "linha": 5,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 4,
      "frase": "criou a variável `x` com 4"
    },
    {
      "linha": 5,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 5,
      "frase": "a variável `topo` passou de 7 para 4"
    },
    {
      "linha": 4,
      "frase": "criou a variável `x` com 9"
    },
    {
      "linha": 5,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 4,
      "frase": "criou a variável `x` com 10"
    },
    {
      "linha": 5,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 4,
      "frase": "criou a variável `x` com 6"
    },
    {
      "linha": 5,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 4,
      "frase": "executada sem mudar a memória"
    }
  ],
  "saidaErrada": "Maior nota: 4",
  "saidaCerta": "Maior nota: 10",
  "aluno": "#nivel poo\n\nclasse Pessoa {\n    nome: texto;\n    construtor(nome: texto) {\n        isto.nome = nome;\n    }\n}\n\nclasse Aluno herda Pessoa {\n    privado notas: real[] = [];\n    receber(nota: real) {\n        isto.notas.adicionar(nota);\n    }\n    media(): real {\n        retorna isto.notas.media();\n    }\n}\n\nvar ana = novo Aluno(\"Ana\");\nana.receber(7.0);\nana.receber(9.0);\nvar bia = novo Aluno(\"Bia\");\nbia.receber(5.5);\nescreva(ana.media());",
  "classes": "classDiagram\n    class Pessoa[\"Pessoa\"] {\n        +nome: texto\n        +construtor(nome: texto)\n    }\n    class Aluno[\"Aluno\"] {\n        -notas: real[]\n        +receber(nota: real)\n        +media() real\n    }\n    Pessoa <|-- Aluno",
  "objetos": [
    {
      "nome": "ana",
      "classe": "Aluno",
      "campos": [
        [
          "nome",
          "\"Ana\""
        ],
        [
          "notas",
          "[7.0, 9.0]"
        ]
      ]
    },
    {
      "nome": "bia",
      "classe": "Aluno",
      "campos": [
        [
          "nome",
          "\"Bia\""
        ],
        [
          "notas",
          "[5.5]"
        ]
      ]
    }
  ],
  "idade": "var idade = 19;\nescreva(\"Idade: \" + idade);",
  "idadeErro": "erro[E2001]: o operador `+` não funciona entre texto e inteiro\n --> idade.gandr:2:9\n  |\n2 | escreva(\"Idade: \" + idade);\n  |         ^^^^^^^^^   ----- isto é inteiro\n  |         |\n  |         isto é texto\n  |\n  = sugestão: para juntar texto com outro valor, use interpolação: \"total: ${x}\", ou texto(x)\n  = saiba mais: gandr explicar E2001\n\n1 erro encontrado; o programa não foi executado.",
  "idadeCerta": "var idade = 19;\nescreva(\"Idade: ${idade}\");",
  "idadeSaida": "Idade: 19"
};
