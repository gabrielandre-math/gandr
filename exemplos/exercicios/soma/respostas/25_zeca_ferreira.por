// aluno: Zeca Ferreira
programa {
    funcao inicio() {
        inteiro n, x, soma = 0
        leia(n)
        para (inteiro i = 0; i < n; i++) {
            leia(x)
            soma = soma + x
        }
        escreva(soma, "\n")
    }
}
