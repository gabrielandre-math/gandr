programa
{
    funcao inicio()
    {
        cadeia nome[] = { "João", "Ana" , "Tiago", "Luiz", "Carlos" }
        real altura[] = { 5.7, 8.8, 9.75, 1.32, 9.93 }
        // Cria o cabeçalho da tabela
        escreva ("--------------------\n")
        escreva ("       TABELA       \n")
        escreva ("--------------------\n")
        para (inteiro posicao = 0; posicao < 5; posicao++)
        {
            escreva (nome[posicao], "\t\t", altura [posicao], "\n")
        }
    }
}
