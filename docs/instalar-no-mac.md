# Instalar no Mac

## Pelo Terminal

Abra o Terminal, cole esta linha e aperte Enter:

```sh
curl -fsSL https://raw.githubusercontent.com/gabrielandre-math/gandr/main/instalar.sh | sh
```

Ela descobre se o seu Mac tem chip da Apple ou Intel, baixa os arquivos da [página de lançamentos](https://github.com/gabrielandre-math/gandr/releases), confere se chegaram inteiros, põe o Gandr em Aplicativos e deixa o comando `gandr` no terminal. Não pede senha. Para atualizar, feche o Gandr e rode a mesma linha.

Para tirar o Gandr do Mac:

```sh
curl -fsSL https://raw.githubusercontent.com/gabrielandre-math/gandr/main/instalar.sh | sh -s -- --desinstalar
```

Os seus programas e as preferências do editor continuam no computador.

## Pelo arquivo

O app do Gandr ainda não tem a assinatura paga da Apple. Por isso, na primeira vez, o macOS pede que você confirme que quer abri-lo. São cinco passos, e só na primeira vez.

1. Baixe o arquivo do seu Mac na [página de lançamentos](https://github.com/gabrielandre-math/gandr/releases): `macOS-Apple-Silicon.dmg` para Macs com chip M1 ou mais novo, `macOS-Intel.dmg` para os mais antigos. O menu da maçã, em **Sobre Este Mac**, diz qual é o seu.
2. Abra o arquivo e arraste o **Gandr** para a pasta **Aplicativos**.
3. Abra o Gandr. O macOS mostra este aviso. Clique em **OK**, e não em Mover para o Lixo.

   <img src="imagens/mac-1-aviso.png" alt="Aviso do macOS: O item Gandr não foi aberto, com os botões Mover para o Lixo e OK" width="210">

4. Abra **Ajustes do Sistema**, entre em **Privacidade e Segurança** e role até **Segurança**. Ao lado de "O app Gandr foi bloqueado para proteger o Mac", clique em **Abrir Mesmo Assim**.

   <img src="imagens/mac-2-ajustes.png" alt="Ajustes do Sistema, Privacidade e Segurança, com o botão Abrir Mesmo Assim ao lado do Gandr" width="446">

5. Confirme em **Abrir Mesmo Assim** e digite a senha do Mac, a mesma de quando você liga o computador.

O Gandr abre, e das próximas vezes é só clicar nele. O botão do passo 4 some depois de uma hora; se ele não aparecer, abra o Gandr de novo e volte aos Ajustes.

Num Mac da faculdade, sem a senha, use o editor no navegador: ele roda o Gandr sem instalar nada.

## O comando `gandr` no terminal

A instalação pelo Terminal já deixa o comando pronto. Quem instalou pelo arquivo precisa baixar também o pacote `gandr-macos` na mesma página. As telas acima são do macOS 26; nas versões 13 e 14 os nomes mudam pouco.
