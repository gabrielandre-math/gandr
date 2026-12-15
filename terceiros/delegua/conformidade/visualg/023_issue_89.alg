Algoritmo "ex04_procSomaReferencia_1.0"
var
    X, Y: inteiro
//==================
Procedimento Soma (A, B: inteiro)
    inicio
        A <- A + 1
        B <- B + 2
        escreval ("Valor de A = ", A)
        escreval ("Valor de A = ", B)
        escreval ("Valor de A + B = ", A + B)
    fimProcedimento
//==================
inicio
    X <- 4
    Y <- 8
    Soma (X, Y)
    escreval ("valor de X = ", X)
    escreval ("valor de Y = ", Y)
fimAlgoritmo
