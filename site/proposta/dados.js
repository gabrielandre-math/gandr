// Gerado por gerar-dados.mjs: respostas do próprio Gandr.
window.DADOS = {
  "passos": [
    {
      "linha": 1,
      "frase": "criou a variável `notas` com [7.0, 8.5, 5.5]"
    },
    {
      "linha": 2,
      "frase": "criou a variável `soma` com 0.0"
    },
    {
      "linha": 3,
      "frase": "executada sem mudar a memória"
    },
    {
      "linha": 3,
      "frase": "criou a variável `nota` com 7.0"
    },
    {
      "linha": 4,
      "frase": "a variável `soma` passou de 0.0 para 7.0"
    },
    {
      "linha": 3,
      "frase": "criou a variável `nota` com 8.5"
    },
    {
      "linha": 4,
      "frase": "a variável `soma` passou de 7.0 para 15.5"
    },
    {
      "linha": 3,
      "frase": "criou a variável `nota` com 5.5"
    },
    {
      "linha": 4,
      "frase": "a variável `soma` passou de 15.5 para 21.0"
    },
    {
      "linha": 3,
      "frase": "executada sem mudar a memória"
    }
  ],
  "saida": "Média: 7.0",
  "conta": "#nivel poo\n\nclasse Conta {\n    titular: texto;\n    protegido saldo: real = 0.0;\n\n    construtor(titular: texto) {\n        isto.titular = titular;\n    }\n    depositar(valor: real) {\n        isto.saldo += valor;\n    }\n}\n\nclasse Poupanca herda Conta {\n    taxa: real = 0.01;\n\n    renderJuros() {\n        isto.saldo += isto.saldo * isto.taxa;\n    }\n}",
  "classes": "classDiagram\n    class Conta[\"Conta\"] {\n        +titular: texto\n        #saldo: real\n        +construtor(titular: texto)\n        +depositar(valor: real)\n    }\n    class Poupanca[\"Poupanca\"] {\n        +taxa: real\n        +renderJuros()\n    }\n    Conta <|-- Poupanca",
  "idade": "var idade = 19;\nescreva(\"Idade: \" + idade);",
  "idadeErro": "erro[E2001]: o operador `+` não funciona entre texto e inteiro\n --> idade.gandr:2:9\n  |\n2 | escreva(\"Idade: \" + idade);\n  |         ^^^^^^^^^   ----- isto é inteiro\n  |         |\n  |         isto é texto\n  |\n  = sugestão: para juntar texto com outro valor, use interpolação: \"total: ${x}\", ou texto(x)\n  = saiba mais: gandr explicar E2001\n\n1 erro encontrado; o programa não foi executado.",
  "idadeCerta": "var idade = 19;\nescreva(\"Idade: ${idade}\");",
  "idadeSaida": "Idade: 19"
};
