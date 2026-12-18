algoritmo "laco"
var
   i, soma: inteiro
inicio
   soma <- 0
   para i de 1 ate 1000000 faca
      soma <- (soma + i) mod 1000
   fimpara
   escreval(soma)
fimalgoritmo
