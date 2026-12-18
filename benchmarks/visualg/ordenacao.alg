algoritmo "ordenacao"
var
   v: vetor[1..10000] de inteiro
   i, x, n: inteiro
   ok: logico

procedimento rapida(ini, fim: inteiro)
var
   a, b, pivo, t: inteiro
inicio
   a <- ini
   b <- fim
   pivo <- v[(ini + fim) div 2]
   enquanto a <= b faca
      enquanto v[a] < pivo faca
         a <- a + 1
      fimenquanto
      enquanto v[b] > pivo faca
         b <- b - 1
      fimenquanto
      se a <= b entao
         t <- v[a]
         v[a] <- v[b]
         v[b] <- t
         a <- a + 1
         b <- b - 1
      fimse
   fimenquanto
   se ini < b entao
      rapida(ini, b)
   fimse
   se a < fim entao
      rapida(a, fim)
   fimse
fimprocedimento

inicio
   n <- 10000
   x <- 12345
   para i de 1 ate n faca
      x <- (x * 75 + 74) mod 65537
      v[i] <- x mod 1000
   fimpara
   rapida(1, n)
   ok <- verdadeiro
   para i de 2 ate n faca
      se v[i - 1] > v[i] entao
         ok <- falso
      fimse
   fimpara
   escreval(ok, " ", v[1], " ", v[n div 2], " ", v[n])
fimalgoritmo
