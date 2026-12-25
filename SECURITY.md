# Segurança

## Como avisar de uma falha

Não abra uma issue: ela é pública, e a falha ficaria à vista antes da correção. Use o [aviso particular do GitHub](https://github.com/gabrielandre-math/gandr/security/advisories/new), que só o autor lê. Escreva em português ou em inglês, com:

- a versão (`gandr --versao`) e o sistema;
- um programa ou os passos que mostram a falha;
- o que alguém conseguiria fazer com ela.

O aviso é respondido no próprio GitHub. Quando a correção sair, a falha vai para as [notas das versões](CHANGELOG.md), com o crédito de quem avisou, se a pessoa quiser.

## O que interessa mais

- Uma resposta de aluno que sai do ambiente isolado do corretor ou do editor: lê ou grava no disco, usa a rede ou roda outro programa.
- Um jeito de ver os testes ocultos, mudar a nota ou entrar na conta de outra pessoa na plataforma de turmas.
- Um arquivo `.gandr`, `.alg` ou `.por` que faz algo no computador só de ser aberto no editor.
- Uma página, ou outro programa, que usa a sua conta de IA pelo app aberto sem você ter permitido.
- Uma chave da ajuda da IA que aparece onde não devia, ou uma pergunta à IA que sai no modo prova.
- Um pacote que passa pela conferência do `pacote.trava` com o conteúdo trocado.

`gandr executar`, no terminal, não é uma caixa fechada: o programa pode usar arquivos e a rede, como um programa em Python ou Java. Para rodar código que você não conhece, use o editor ou o corretor.

## Versões com correção

A correção sai na versão 1.x mais nova. Pela [regra de compatibilidade](docs/compatibilidade.md), atualizar não quebra os programas da turma.

## O que o Gandr manda pela rede

O Gandr não coleta dados: não há conta obrigatória, contagem de uso nem envio de código. Ele só usa a rede nestes casos:

| Quando | O que sai | Como desligar |
|---|---|---|
| O app de computador procura uma versão nova, uma vez por dia | um pedido à página de lançamentos do GitHub, sem nada do aluno | Preferências, Versão nova |
| Você liga a ajuda da IA e faz uma pergunta | o código e a pergunta, para o serviço que você escolheu | já vem desligada |
| Você entra numa turma | suas entregas, para o servidor da sua faculdade | não entrar em turma |
| Você instala um pacote | o pedido do pacote, para o endereço dele | não usar pacotes de fora |
| O seu programa usa o módulo `rede` ou busca um CEP | o que o programa pedir | não usar essas funções |

Como em qualquer acesso, o serviço do outro lado vê o endereço IP de quem pediu. No editor do navegador, os projetos ficam guardados no próprio navegador.
