programa
{
funcao inicio ()
{	
const real PRECO_PARAFUSO = 1.50
const real PRECO_ARRUELA  = 2.00
const real PRECO_PORCA    = 2.50
cadeia nome
inteiro quantidade_parafusos, quantidade_arruelas, quantidade_porcas
real total_parafusos, total_arruelas, total_porcas, total_pagar
escreva("Digite seu nome: ")
leia(nome)
escreva("\nDigite a quantidade de parafusos que deseja comprar: ")
leia(quantidade_parafusos)
escreva("Digite a quantidade de arruelas que deseja comprar: ")
leia(quantidade_arruelas)
escreva("Digite a quantidade de porcas que deseja comprar: ")
leia(quantidade_porcas)
total_parafusos = PRECO_PARAFUSO * quantidade_parafusos
total_arruelas = PRECO_ARRUELA * quantidade_arruelas
total_porcas = PRECO_PORCA * quantidade_porcas
total_pagar = total_parafusos + total_porcas + total_arruelas
escreva("Cliente: ", nome, "\n")
escreva("===============================\n")
escreva("Parafusos: ", quantidade_parafusos, "\n")
escreva("Arruelas: " , quantidade_arruelas, "\n")
escreva("Porcas: ", quantidade_porcas, "\n")
escreva("===============================\n")
escreva("Total a pagar:  R$ ", total_pagar, "\n")
}
}
