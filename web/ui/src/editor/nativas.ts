// Gerado de crates/gandr_semantica/src/nativas.rs (funções globais e módulos do padrão).
export const NATIVAS: { nome: string; assinatura: string; doc: string }[] = [
 {
  "nome": "escreva",
  "assinatura": "(valores: qualquer, separador: texto = nulo, fim: texto = nulo): vazio",
  "doc": "Mostra os valores separados por espaço e quebra a linha. `fim:` troca a quebra de linha e `separador:` troca o espaço."
 },
 {
  "nome": "leia",
  "assinatura": "(mensagem: texto = nulo): texto",
  "doc": "Lê uma linha digitada. Se receber uma mensagem, mostra antes de ler."
 },
 {
  "nome": "tamanho",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Quantidade de elementos de um texto, vetor, dicionário, conjunto, tupla ou intervalo. Num texto, conta grafemas (o que a pessoa vê como uma letra): tamanho(\"👍🏽\") é 1."
 },
 {
  "nome": "texto",
  "assinatura": "(valor: qualquer): texto",
  "doc": "Representação em texto de qualquer valor, em português: verdadeiro, [1, 2], {\"a\": 1}."
 },
 {
  "nome": "inteiro",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para inteiro: de real, trunca; de texto, falha com E3003 se não for um número; de caractere, devolve o código Unicode."
 },
 {
  "nome": "real",
  "assinatura": "(valor: qualquer): real",
  "doc": "Converte para real: de inteiro, sem perda até 2^53; de texto, aceita vírgula ou ponto."
 },
 {
  "nome": "caractere",
  "assinatura": "(codigo: inteiro): caractere",
  "doc": "Caractere com o código Unicode dado: caractere(65) é `A`."
 },
 {
  "nome": "formatar",
  "assinatura": "(valor: real, casas: inteiro = nulo, largura: inteiro = nulo): texto",
  "doc": "Número em texto no formato brasileiro, com vírgula: formatar(3.14159, casas: 2) dá \"3,14\"."
 },
 {
  "nome": "maximo",
  "assinatura": "(valores: T): T",
  "doc": "Maior entre os valores, ou maior elemento de um vetor. Com `chave:`, compara pelo resultado da função: máximo(nomes, chave: n => n.tamanho())."
 },
 {
  "nome": "minimo",
  "assinatura": "(valores: T): T",
  "doc": "Menor entre os valores, ou menor elemento de um vetor. Com `chave:`, compara pelo resultado da função: mínimo(nomes, chave: n => n.tamanho())."
 },
 {
  "nome": "somar",
  "assinatura": "(valores: T[]): T",
  "doc": "Soma dos elementos de um vetor de números."
 },
 {
  "nome": "absoluto",
  "assinatura": "(x: T): T",
  "doc": "Valor absoluto de um número."
 },
 {
  "nome": "arredondar",
  "assinatura": "(x: real, casas: inteiro = nulo): real",
  "doc": "Arredonda para o número de casas pedido (0 se omitido). Metade vai para longe do zero: 2.5 vira 3."
 },
 {
  "nome": "raiz",
  "assinatura": "(x: real): real",
  "doc": "Raiz quadrada. Falha com E3003 para números negativos."
 },
 {
  "nome": "potencia",
  "assinatura": "(base: real, expoente: real): real",
  "doc": "base elevada ao expoente, como real."
 },
 {
  "nome": "vetor",
  "assinatura": "(tamanho: inteiro, valor: T): T[]",
  "doc": "Vetor com `tamanho` cópias de `valor`: vetor(3, 0) dá [0, 0, 0]."
 },
 {
  "nome": "intervalo",
  "assinatura": "(inicio: inteiro, fim: inteiro): intervalo",
  "doc": "O mesmo que início..fim (sem incluir o fim)."
 },
 {
  "nome": "ordenado",
  "assinatura": "(valores: T[], chave: funcao(T): U = nulo): T[]",
  "doc": "Cópia ordenada do vetor, sem alterar o original. Com `chave:`, ordena pelo resultado da função (estável)."
 },
 {
  "nome": "mapear",
  "assinatura": "(valores: T[], f: funcao(T): U): U[]",
  "doc": "Vetor com f aplicada a cada elemento."
 },
 {
  "nome": "filtrar",
  "assinatura": "(valores: T[], f: funcao(T): logico): T[]",
  "doc": "Elementos para os quais f devolve verdadeiro."
 },
 {
  "nome": "reduzir",
  "assinatura": "(valores: T[], f: funcao(U, T): U, inicial: U): U",
  "doc": "Combina os elementos da esquerda para a direita, começando por `inicial`."
 },
 {
  "nome": "algum",
  "assinatura": "(valores: T[], f: funcao(T): logico): logico",
  "doc": "Verdadeiro se f vale para algum elemento."
 },
 {
  "nome": "todos",
  "assinatura": "(valores: T[], f: funcao(T): logico): logico",
  "doc": "Verdadeiro se f vale para todos os elementos."
 },
 {
  "nome": "enumerar",
  "assinatura": "(valores: T[]): (inteiro, T)[]",
  "doc": "Pares (posição, elemento)."
 },
 {
  "nome": "zipar",
  "assinatura": "(a: T[], b: U[]): (T, U)[]",
  "doc": "Pares formados pelos elementos de mesma posição."
 },
 {
  "nome": "clonar",
  "assinatura": "(valor: T): T",
  "doc": "Cópia profunda: vetores e dicionários dentro dele também são copiados."
 },
 {
  "nome": "mesmo",
  "assinatura": "(a: qualquer, b: qualquer): logico",
  "doc": "Verdadeiro se a e b são o mesmo objeto na memória (não apenas iguais)."
 },
 {
  "nome": "refletir",
  "assinatura": "(valor: qualquer): qualquer",
  "doc": "Descrição da classe de um objeto (ou da própria classe): nome, campos, métodos e decoradores, num registro Reflexão."
 },
 {
  "nome": "conjunto",
  "assinatura": "(valores: T[]): conjunto<T>",
  "doc": "Conjunto com os elementos do vetor, sem repetições."
 },
 {
  "nome": "logico",
  "assinatura": "(valor: qualquer): logico",
  "doc": "Converte para lógico: de inteiro, zero é falso; de texto, aceita \"verdadeiro\", \"falso\", \"sim\" e \"não\"."
 },
 {
  "nome": "tupla",
  "assinatura": "(valores: T[] = nulo): qualquer",
  "doc": "Tupla com os elementos do vetor: tupla([1, 2]) dá (1, 2)."
 },
 {
  "nome": "dicionario",
  "assinatura": "(pares: (K, V)[] = nulo): dicionario<K, V>",
  "doc": "Dicionário com os pares (chave, valor) do vetor, ou vazio: dicionário([(\"a\", 1)])."
 },
 {
  "nome": "ordenar",
  "assinatura": "(valores: T[], comparador: funcao(T, T): inteiro = nulo): T[]",
  "doc": "Ordena o próprio vetor (merge sort, estável) e o devolve. O comparador devolve negativo, zero ou positivo."
 },
 {
  "nome": "encontrar",
  "assinatura": "(valores: T[], f: funcao(T): logico): T?",
  "doc": "O primeiro elemento para o qual f devolve verdadeiro, ou nulo."
 },
 {
  "nome": "encontrarIndice",
  "assinatura": "(valores: T[], f: funcao(T): logico): inteiro?",
  "doc": "A posição do primeiro elemento para o qual f devolve verdadeiro, ou nulo."
 },
 {
  "nome": "encontrarUltimo",
  "assinatura": "(valores: T[], f: funcao(T): logico): T?",
  "doc": "O último elemento para o qual f devolve verdadeiro, ou nulo."
 },
 {
  "nome": "encontrarUltimoIndice",
  "assinatura": "(valores: T[], f: funcao(T): logico): inteiro?",
  "doc": "A posição do último elemento para o qual f devolve verdadeiro, ou nulo."
 },
 {
  "nome": "paraCada",
  "assinatura": "(valores: T[], f: funcao(T): U): vazio",
  "doc": "Chama f com cada elemento, em ordem."
 },
 {
  "nome": "inverter",
  "assinatura": "(valores: T): T",
  "doc": "Cópia de trás para frente de um vetor, texto (por grafemas) ou tupla."
 },
 {
  "nome": "filtrarPor",
  "assinatura": "(valores: T[], f: funcao(T): logico): T[]",
  "doc": "O mesmo que filtrar (nome da outra linguagem)."
 },
 {
  "nome": "incluido",
  "assinatura": "(valores: T[], item: T): logico",
  "doc": "Verdadeiro se o vetor tem o elemento (nome da outra linguagem)."
 },
 {
  "nome": "primeiroEmCondicao",
  "assinatura": "(valores: T[], f: funcao(T): logico): T?",
  "doc": "O mesmo que encontrar (nome da outra linguagem)."
 },
 {
  "nome": "todosEmCondicao",
  "assinatura": "(valores: T[], f: funcao(T): logico): logico",
  "doc": "O mesmo que todos (nome da outra linguagem)."
 },
 {
  "nome": "aleatorioEntre",
  "assinatura": "(minimo: inteiro, maximo: inteiro): inteiro",
  "doc": "Inteiro sorteado entre mínimo e máximo, incluindo os dois (nome da outra linguagem para aleatório.inteiro)."
 },
 {
  "nome": "longo",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "O mesmo que inteiro (nome da outra linguagem)."
 },
 {
  "nome": "numero",
  "assinatura": "(valor: qualquer): real",
  "doc": "O mesmo que real (nome da outra linguagem)."
 },
 {
  "nome": "regex",
  "assinatura": "(expressao: texto, opcoes: texto = nulo): qualquer",
  "doc": "Expressão regular. Opções: i (ignora maiúsculas), m (^ e $ em cada linha), s (o ponto pega quebra de linha). Aceita classes [a-z], \\d \\w \\s \\b, quantificadores gulosos e preguiçosos (*?), grupos (...), grupos nomeados (?<nome>...) e alternativas a|b. regex(\"a+\", \"i\") é o mesmo valor que o literal r/a+/i."
 },
 {
  "nome": "inteiroGrande",
  "assinatura": "(valor: qualquer): inteiroGrande",
  "doc": "Converte para inteiroGrande, o inteiro sem limite de tamanho: de inteiro, sem perda; de real e decimal, trunca; de texto, lê os dígitos. O literal 10g já é um inteiroGrande."
 },
 {
  "nome": "longo",
  "assinatura": "(valor: qualquer): inteiroGrande",
  "doc": "O mesmo que inteiroGrande(valor), com o nome usado na outra linguagem."
 },
 {
  "nome": "decimal",
  "assinatura": "(valor: qualquer): decimal",
  "doc": "Converte para decimal, o número exato de até 28 dígitos (bom para dinheiro): decimal(\"19.90\"), decimal(5), decimal(0.1). De real, usa o texto mais curto do número, então decimal(0.1) é exatamente 0.1."
 },
 {
  "nome": "int",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para int, o inteiro de 32 bits do C# (-2147483648 a 2147483647): converte como inteiro(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "long",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para long, o inteiro de 64 bits do C# (a mesma faixa do inteiro): o mesmo que inteiro(valor)."
 },
 {
  "nome": "short",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para short, o inteiro de 16 bits do C# (-32768 a 32767): converte como inteiro(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "byte",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para byte, o inteiro de 8 bits sem sinal do C# (0 a 255): converte como inteiro(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "sbyte",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para sbyte, o inteiro de 8 bits com sinal do C# (-128 a 127): converte como inteiro(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "ushort",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para ushort, o inteiro de 16 bits sem sinal do C# (0 a 65535): converte como inteiro(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "uint",
  "assinatura": "(valor: qualquer): inteiro",
  "doc": "Converte para uint, o inteiro de 32 bits sem sinal do C# (0 a 4294967295): converte como inteiro(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "float",
  "assinatura": "(valor: qualquer): real",
  "doc": "Converte para float, o real de 32 bits do C# (até cerca de 3.4e38): converte como real(valor) e para com E3026 se o resultado não couber."
 },
 {
  "nome": "double",
  "assinatura": "(valor: qualquer): real",
  "doc": "Converte para double, o real de 64 bits do C# (a mesma faixa do real): o mesmo que real(valor)."
 },
 {
  "nome": "medir",
  "assinatura": "(bloco: funcao(): T): Medicao",
  "doc": "Roda o bloco e conta o que ele fez: comparações, trocas, atribuições, acessos, chamadas, alocações, passos e tempo (ms). A forma `medir { ... }` é o mesmo que medir(função() { ... })."
 },
 {
  "nome": "complexidade",
  "assinatura": "(f: funcao(inteiro): T, tamanhos: inteiro[] = nulo): texto",
  "doc": "Roda f(n) para cada tamanho (10, 100 e 1000 se omitidos), conta as operações e devolve a ordem de crescimento estimada: O(1), O(log n), O(n), O(n log n), O(n²), O(n³) ou O(2ⁿ)."
 },
 {
  "nome": "contarOperacoes",
  "assinatura": "(tamanhos: inteiro[], bloco: funcao(inteiro): T, tamanho: funcao(inteiro): inteiro = nulo): vazio",
  "doc": "Roda o bloco para cada tamanho e escreve a tabela n x operações, um gráfico de barras e a ordem de crescimento estimada. É o que a instrução `contar operações(n) para n em [...] { ... }` faz."
 },
 {
  "nome": "memoria",
  "assinatura": "(): vazio",
  "doc": "Escreve o estado atual da memória: a pilha de chamadas com as variáveis de cada função, as globais e os objetos do montão."
 },
 {
  "nome": "coletarCiclos",
  "assinatura": "(): inteiro",
  "doc": "Roda agora o coletor de ciclos e devolve quantos valores ele liberou: vetores, objetos e dicionários que só seguravam uns aos outros (a.outro = b, b.outro = a) e que nenhuma variável alcança mais. O coletor também roda automaticamente de tempos em tempos."
 },
 {
  "nome": "desenhar",
  "assinatura": "(valor: qualquer, formato: texto = nulo): texto?",
  "doc": "Desenha a estrutura: vetores com índices, e objetos de classes marcadas com @visualizar (lista como caixas e setas, árvore, grafo, heap, tabela hash, pilha, fila). Sem formato, escreve o desenho em texto; com formato: \"svg\", devolve o SVG."
 },
 {
  "nome": "destacar",
  "assinatura": "(estrutura: qualquer, rotulo: texto, valor: qualquer): vazio",
  "doc": "Guarda um destaque para o próximo desenho da estrutura: destacar(v, \"i\", 2) pinta a posição 2 do vetor; destacar(árvore, \"atual\", nó) pinta o nó. Valor nulo apaga o rótulo."
 },
 {
  "nome": "pausar",
  "assinatura": "(): vazio",
  "doc": "Ponto de parada: no depurador e no editor a execução para aqui; no terminal, mostra a memória e espera Enter; sem terminal, não faz nada."
 },
 {
  "nome": "ajuda",
  "assinatura": "(assunto: qualquer = nulo): vazio",
  "doc": "Explica uma palavra-chave, tipo, função, método (\"vetor.ordenar\"), módulo ou classe: ajuda(\"para\"), ajuda(escreva), ajuda(MinhaClasse)."
 }
];

export const MODULOS: string[] = ["matemática","tempo","arquivos","sistema","formatos","aleatório","testes","rede","estatística","cripto","brasil","dados","imagens","gráfico"];
