algoritmo "media-vetor"
var
media:vetor[1..10] de real
i:inteiro
n1,n2:real
inicio
para i de 1 ate 10 faca
     escreval ("Digite o par de notas do ",i,"º Aluno")
     leia (n1,n2)
     media[i]<-(n1+n2)/2
fimpara
escreval ("-")
para i de 1 ate 10 faça
       escreval ("Media do ",i,"º aluno: ", media[i])
fimpara
fimalgoritmo
