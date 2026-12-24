// Gerado por gerar-dados.mjs: os programas da parte de assistir.
window.EXEMPLOS = [
 {
  "arq": "ordenacao",
  "nome": "Ordenação por troca",
  "codigo": "#nivel algoritmos2\nvar v = [5, 2, 8, 3];\n\npara i de 0 ate 2 {\n    para j de 0 ate 2 - i {\n        se v[j] > v[j + 1] {\n            var aux = v[j];\n            v[j] = v[j + 1];\n            v[j + 1] = aux;\n        }\n    }\n}\nescreva(v);",
  "link": "#p=dZc1disIwEAfwq_wZX1w2ilYWJKVewQOYPgxtkIpOSlqDUHKafdiDeLElFaXovMwwv_kYKJBeKxLStPe1Fb7_3X8dWufRe1cxKWpJkxutYrc8stSeFDHp4aOtaSZNsGfw-eh8019clxkJ7BFQ4PCjkClsFTZlbsRIy57RoLZYgXuLDIMRABjhNIUFmiem6CzC4VRilxK-sS6nmiI95esNxTiYv2HaLV67n_o4WaQLE4yPMhqJRmxXeRt4Hr5yIxTjPw"
 },
 {
  "arq": "busca",
  "nome": "Busca binária",
  "codigo": "#nivel algoritmos2\nvar v = [3, 8, 12, 17, 25, 31, 40];\nvar alvo = 31;\nvar inicio = 0;\nvar fim = 6;\n\nenquanto inicio <= fim {\n    var meio = (inicio + fim) / 2;\n    se v[meio] == alvo {\n        escreva(\"Achei na casa\", meio);\n        sustar;\n    }\n    se v[meio] < alvo { inicio = meio + 1; }\n    senao { fim = meio - 1; }\n}",
  "link": "#p=dZY9NTsMwEIWv8jRsWtVAk_CnpFnANeoupsEUS8kE4sSbKIfhLFwMOTGKEN75e988e0bylCeKhHJ6GVzFOFv5_uosk6IPyukc4M2F5bUjRUz5-AfldCXWmxpcX9rO9k3rUi2eO3iUOGYKTwpJqpA8KqT3ClmicLc_FYvEtW9RIkvi3YqtbCD7CN5sgxIPhRYtRj4Hlr79tQ7lHI9aACDYjZmHN1HYhXyLW6TF4jgDfwzSCWW5PB6nwzGu6oznjabn6t1YCKNix5rUXLwtVtUNrucugulf-SF2r_vMP9shKVZbOBjLgnN8HeNJC03TDw"
 },
 {
  "arq": "fatorial",
  "nome": "Recursão",
  "codigo": "#nivel algoritmos2\nfuncao fatorial(n: inteiro): inteiro {\n    se n <= 1 { retorna 1; }\n    retorna n * fatorial(n - 1);\n}\n\nescreva(fatorial(4));",
  "link": "#p=dXYxBCsIwEEWv8hk3rVQh4irqJVxnM9S0BOpEpmk3IafxKF5MRFrE3ee9x880kzUNCVm6-nbS8fWM1NCDLHWcogYe9j3LTakhJpv_qaWNhNkP4KGPGtI9jgcn3SQtRyxtJRZBkg8a63UhOwGA0UNwvsAgQ32KKgxzQvnahQi2P3fYwdQnJ8WJEz-26meuVn2sP45KeQM"
 },
 {
  "arq": "arvore",
  "nome": "Árvore de busca",
  "codigo": "#nivel estruturas\nclasse No {\n    valor: inteiro;\n    esquerda: No?;\n    direita: No?;\n\n    construtor(valor: inteiro, esquerda: No? = nulo, direita: No? = nulo) {\n        isto.valor = valor;\n        isto.esquerda = esquerda;\n        isto.direita = direita;\n    }\n}\n\nfuncao buscar(raiz: No?, alvo: inteiro): logico {\n    var atual: No? = raiz;\n    enquanto atual != nulo {\n        se alvo == atual.valor { retorna verdadeiro; }\n        se alvo < atual.valor { atual = atual.esquerda; }\n        senao { atual = atual.direita; }\n    }\n    retorna falso;\n}\n\nvar arvore = novo No(50,\n    novo No(30, novo No(20), novo No(40)),\n    novo No(70, novo No(60), novo No(80)));\nse buscar(arvore, 60) { escreva(\"Achei o 60\"); }",
  "link": "#p=dZVLbToQwFPyVY32hSbPB22pYifEH9gt4OUJdmzQ9blv6IOHBb_PHDC3FBXkBhjlzZqYMLLDqRjDDKvbzbQNZCZ2Et961yAT7ZBXDiO5OaDrLBENWDWusYtdGBalBOm9731t0jWk1OifhSDA0BgAgoCZbgTJeKkuHBEp37qXtsIIjvcxYp6xUfoES2JKJ4mSLtZBYa0ANptckViozyLOV6VLO0y5KQZ28HTYfsy7Uy4otZV4CdV43E8bGjJPz9960SKlNW1hUX9GPANSBlgi8Ak0n1V5UZQF9jzq7nyZzY-bco_GUCHCVol0mczLKQ10nzpxyACs9WYMQpihdPIXJ6XbueTOWFmWxpYr1qEH6R82dZOZ8yzbeUbvpP4hNxcjp96vBUCA4UvFQijSSgbtSLM-3Jf97uS8533AfL7j7S-5TyTk_NMbJfDBpsYB9yWEA6VorAxYNe20_pAKCfdkwHmOwcfwF"
 },
 {
  "arq": "grafo",
  "nome": "Grafo com fila",
  "codigo": "#nivel estruturas\nimportar { Grafo, Fila } de estruturas;\n\nvar bairro = novo Grafo<texto>();\nbairro.adicionarAresta(\"casa\", \"parque\");\nbairro.adicionarAresta(\"casa\", \"padaria\");\nbairro.adicionarAresta(\"parque\", \"escola\");\nbairro.adicionarAresta(\"padaria\", \"escola\");\nbairro.adicionarAresta(\"escola\", \"clube\");\n\nvar visitados = [\"casa\"];\nvar fila = novo Fila<texto>();\nfila.enfileirar(\"casa\");\n\nenquanto nao fila.vazio() {\n    var lugar = fila.desenfileirar();\n    para cada vizinho em bairro.vizinhos(lugar) {\n        se nao visitados.contem(vizinho) {\n            visitados.adicionar(vizinho);\n            fila.enfileirar(vizinho);\n        }\n    }\n}\nescreva(visitados);",
  "link": "#p=djZFNasMwEIWvMkw3DhhDt3ZT6KY9RNXFRFZSgT1yRrIoMb57kf9ISiHRRmLme0-apwEjls85Mpb4IXR0oF0LR9sQ5thhiadULE7EtWCOhOVwUyrxiW00DRgfpA-9kFds285JIIEBJs8c3m1DMEJtrrhKseJIAgeyIg72wC66WfESzE9wr9muUjy3C6qtto5J3sT4QJlCTZ4U5qCwIzn3RuHDeE1i6Q6_miaF8do19wWL7cOKFUoC3fSHZYQ5lmi9DVQ7D3v4XJ__Vc3N9ENrYinc68BSrzBpM1ZIttFna8Pnnjg4YHKTTRHpYl22g0ExAECyb_oTCeznfm38lVtySVhHQqCpJoj2YvnbgWmXryyWis8mn805LW-mi7fhCu04mDZbJDfs9JoN3OLb2OoW_Tv3P9g4H0fFo2LjtZhI2XZFInEcfwE"
 },
 {
  "arq": "pilha",
  "nome": "Pilha",
  "codigo": "#nivel estruturas\nimportar { Pilha } de estruturas;\n\nvar expressao = \"([])\";\nvar pilha = novo Pilha<caractere>();\nvar certo = verdadeiro;\n\npara cada letra em expressao {\n    se letra == `(` ou letra == `[` {\n        pilha.empilhar(letra);\n    } senao {\n        var topo = pilha.desempilhar();\n        se letra == `)` e topo != `(` { certo = falso; }\n        se letra == `]` e topo != `[` { certo = falso; }\n    }\n}\nescreva(\"Fecha certo?\", certo e pilha.vazio());",
  "link": "#p=ddY9Pa4QwEMW_ynR6UZBCr1rbW8-9mwUHnXYFTWQSQ6nku5cYd-tSdi75M-_35s2KHsvnAjWW-DGMZ8ICZyxxjvenL9K9YIGE5XrzVeKjHjyPwNbJ4hYhq_QwzUYcCaywWUGAng-KSmmlPQnw9yxsLRmoQWHWnHKFVWptQ6AGbbxJLi8dCXWOhV-zfFd1LC7CnqWnngcxm_dMQtBRTzCyEwKeDqNWpQEALO_NuoY2a8Esh3fTXmSx0sI8badkmywmiL0AlvWfa6wYzJk55kpkz_YKX7h_EfIWOGEPKdB63e6TRmsqCHfI0w3Z3CeD0kFptp2wp0zhO3dnSto3hcVO8Z7a089gsjwGxhB-AQ"
 },
 {
  "arq": "objetos",
  "nome": "Objetos",
  "codigo": "#nivel poo\nclasse Conta {\n    dono: texto;\n    privado saldo: inteiro = 0;\n\n    construtor(dono: texto) { isto.dono = dono; }\n\n    depositar(valor: inteiro) { isto.saldo += valor; }\n\n    transferir(destino: Conta, valor: inteiro) {\n        isto.saldo -= valor;\n        destino.depositar(valor);\n    }\n}\n\nvar ana = novo Conta(\"Ana\");\nvar bia = novo Conta(\"Bia\");\nana.depositar(50);\nana.transferir(bia, 20);\nescreva(\"Passei 20 para\", bia.dono);",
  "link": "#p=dZVHNasMwDH4VoV1SlpWusItDDt0eYHsAX5TGGx5BCrJnBiHvPuykXWh98_cr2RMmNM81Mhp8775dlIA1jmhQltv-i7hXrJHQTDegwQf2yQ0wilg-DxSCgzfhSDBZBgDohcVAdL9RmgUZ1SfqBQINvRjwHJ1XgRYOjeVFchYOUX-iaLXx72ACH6LsMwZtiW5gvph6N0rwkbRKNIhek6-2UgiPLRR-44xKHD6deq16F6LPjWWJGu6iFkc-m8ynS-Y_uwbtb6barZLZcqlPpEBM0AJLkqW1snhispi1me_8Hf_qV56YNhUvhwu2WanzVMOxMC6c1aUc8JF_ysPxACMpWaxzS3nYrMN5_gM"
 }
];
