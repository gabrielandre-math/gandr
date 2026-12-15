algoritmo "teste registro"
Tipo deposito = registro
    codigo: inteiro
    descricao: caractere
Fimregistro
Var
    testeProduto: deposito
    produto: vetor[1..3] de deposito
    i: inteiro
Inicio
    leia(testeProduto.codigo)
    leia(testeProduto.descricao)
    para i de 1 ate 3 faca
        escreva("CODIGO DO PRODUTO: ")
        leia(produto[i].codigo)
        escreva("DESCRIÇÃO DO PRODUTO: ")
        leia(produto[i].descricao)
    fimpara
Fimalgoritmo
