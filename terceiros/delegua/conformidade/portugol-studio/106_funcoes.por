programa
{
    funcao inicio()
    {
      mensagem("Bem Vindo")
      escreva("O resultado do primeiro cálculo é: ", calcula (3.0, 4.0))
      escreva("O resultado do segundo cálculo é: ", calcula (7.0, 2.0), "")
      mensagem("Tchau")
    }

    funcao mensagem (cadeia texto)
    {
        inteiro i
        
        para (i = 0; i < 50; i++)
        {
          escreva ("-")
        }
        
        escreva ("", texto, "")
        
        para (i = 0; i < 50; i++)
        {
          escreva ("-")
        }
        
        escreva("")
    }

    funcao real calcula (real a, real b)
    {
        real resultado
        resultado = a * a + b * b
        retorne resultado
    }
}
