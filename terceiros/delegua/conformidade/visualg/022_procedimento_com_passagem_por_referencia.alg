algoritmo "Exemplo Parametros Referencia"
var
   m,n,res: inteiro
   procedimento soma (x,y: inteiro; var result: inteiro)
   inicio
       result <- x + y
   fimprocedimento
inicio
   n <- 4
   m <- -9
   soma(n,m,res)
   escreva(res)
fimalgoritmo
