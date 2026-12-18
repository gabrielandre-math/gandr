algoritmo "fibonacci"
funcao fib(n: inteiro): inteiro
inicio
   se n < 2 entao
      retorne n
   senao
      retorne fib(n - 1) + fib(n - 2)
   fimse
fimfuncao
inicio
   escreval(fib(25))
fimalgoritmo
