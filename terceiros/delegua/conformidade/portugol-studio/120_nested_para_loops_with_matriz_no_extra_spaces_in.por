programa
{
    funcao inicio()
    {
        const inteiro TAMANHO = 5
        inteiro matriz[TAMANHO][TAMANHO]
        para (inteiro linha = 0; linha < TAMANHO; linha++)
        {
            para (inteiro coluna = 0; coluna < TAMANHO; coluna++)
            {
                matriz[linha][coluna] = linha + coluna
                escreva("[", matriz[linha][coluna], "]")
            }
            escreva ("\n")
        }
    }
}
