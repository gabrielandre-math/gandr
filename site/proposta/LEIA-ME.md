# Landing

É a página de https://gabrielandre-math.github.io/gandr/. Quem publica é o fluxo `paginas.yml`, rodado à mão, com `web/pagina.sh`. O site antigo, em `site/`, continua no repositório e não vai para o ar. Abre sem montagem: qualquer servidor estático nesta pasta serve (`python3 -m http.server`).

- `index.html`, `estilo.css`, `cenas.js`, `ponto.js`: a página. O ponto verde é um elemento só, e cada cena diz onde ele deve estar (`alvos` em `cenas.js`).
- A câmera, em `cenas.js`: `viagem` move o que está dentro de cada `.mundo` por uma lista de poses; `passar` abre o ponto verde de uma cena para a outra na tela de rolagem que separa as duas; `#casa` volta para o quarto usando o mesmo palco da abertura. Os cantos do monitor na cena filmada ficam em `CENA`, no começo da tomada; a cena toda gira junto com a tela até ela ficar de frente. No fim de `#casa`, o ponto cresce até virar o fundo verde da parte seguinte.
- `marca.html`: folha de marca, com a logo animada.
- `trechos/`: os programas mostrados. `node gerar-dados.mjs` roda tudo no Gandr, grava `dados.js` (passos, saídas e diagrama) e para se `programas.js` não bater com os arquivos. `Media.java` foi compilado e dá a mesma saída; `Media.cs` não foi compilado aqui.
- `telas/editor-diagonal-*.webp`: o editor de verdade em 1200 por 675, escuro, com `trechos/diagonal.gandr` no passo a passo e a aba Memória aberta. O código, a matriz e os números do passo foram apagados da captura, e a página põe tudo no mesmo lugar (as medidas estão em `EDITOR`, em `cenas.js`, e em `.ed`, em `estilo.css`).
- `assistir/`: os sete programas da parte de assistir e a execução de cada um, gravada por `web/imersivo/gravar.mjs`. `exemplos.js` leva o código e o link para o editor. `gerar-dados.mjs` refaz os dois, e precisa de `web/dist` (`sh web/montar.sh`).
- `editor/`: não fica no repositório. A página usa de lá o desenho do botão Assistir (`imersivo.js`, `imersivo.css`) e, quando a pessoa roda o próprio código, o Gandr (`trabalhador.js`, `chamadas.js`, `nucleo.js`, `gandr.wasm`) e o link para o editor (`compartilhar.js`). No site, é a pasta do editor web. Para ver aqui: `ln -s ../../web/dist editor`. Sem ela, as cenas mostram só o código.
- Nas cenas que andam com a rolagem, `assistir`, em `cenas.js`, liga a hora da cena à execução. Cada programa pessoal roda até 20 mil passos.
- `#mascotes`: os dez mascotes que explicam o código no editor. O desenho é o `editor/mascotes.js`, o mesmo do editor; aqui ficam só os lugares, as horas e os textos. Cada um nasce de um pedaço de `trechos/ponderada.gandr`: o contorno da letra vira uma forma a mais em `Mascotes.FICHAS`, e o próprio motor faz a passagem para o corpo. Quem lê pode escolher outro e trocar o nome. **Só publique esta cena junto com um editor que já tenha os mascotes.** Sem o arquivo, fica só o texto do fim.
- `dados.js`, parte `diagonal`: os passos do `gandr rastrear`. O gerador para se a soma, as casas ou a frase não baterem com o que o Gandr respondeu.
- `telas/editor-saida-*.webp`: o editor em 1920 por 1080 com `trechos/diagonal.gandr` já executado, a mesma tela do vídeo do quarto. Só aparece na volta ao quarto.
- `uso/` e `uso.js`: o editor de verdade em uso, gravado quadro a quadro no computador (`d-`) e no celular (`c-`): um teste de mesa preenchido com um erro e corrigido, e um método novo que entra no diagrama de `aluno.gandr`. A rolagem passa os quadros, e `uso.js` guarda onde está a linha, a caixa ou o botão em uso. Só é baixado quando a cena está chegando.
- `turma/` e `turma.js`: a plataforma de turmas em uso, gravada no computador (`d-`, 1440 por 900) e no celular (`c-`) com a turma de `gandr turmas demonstracao`, sem "(demonstração)" no título. Onde só um pedaço da tela mudou, a foto é só o pedaço, e `turma.js` diz em cima de qual ela vai. Cada quadro tem também a caixa em uso, a parte que a câmera mostra e a cor da turma, que vira o fundo da cena. Escola, professora e alunos são inventados. Só é baixado quando a cena está chegando.
- Os textos do quarto ficam na parte vazia da tela do monitor. `medir`, na tomada, calcula o lugar (`--mx`, `--my`, `--mw`, `--mh`).
- `gerar-logo.py`: faz `logo.js` e os SVGs da logo a partir da Onest.
- `filme/`: a cena do quarto, em laço de 19,6 s, sem som, com o editor já composto no monitor. `quarto-1080.mp4` (4 MB) para telas largas e `quarto-720.mp4` (1,9 MB) para as estreitas; as fotos são o primeiro quadro. O vídeo só é baixado depois da página pronta e para quando sai da tela. Com internet lenta, economia de dados ou movimento reduzido fica a foto.
- `cartao.jpg`: a imagem que aparece quando alguém manda o link. O endereço em `og:image` é o completo, porque os aplicativos de conversa não aceitam caminho relativo.
- Se o GSAP não carregar, a classe `simples` mostra os textos e as telas do editor um embaixo do outro.
- 39,6 s, 11,6 ms e 3.410 vezes: `benchmarks/visualg`. Python e Java: `benchmarks/RESULTADOS.md`.

## Baixar

A parte `#baixar` mostra os instaladores que o fluxo `binarios.yml` põe no lançamento da `v1.0.0`. Enquanto a etiqueta não sai, os arquivos aparecem sem link e com o aviso de que a versão ainda não saiu. Quando o lançamento estiver no ar com os arquivos, troque `SAIU` para `true` em `baixar.js` e publique de novo. Para ver como fica antes disso, abra a página com `?saiu`.

Os tamanhos são os da execução 51250855097. As telas do Windows vêm do teste do instalador. A saída nas janelas de terminal foi gravada em instalações de verdade no Ubuntu 24.04, no Fedora 45 e no macOS, com as linhas principais. O comando do Mac roda o `instalar.sh` da raiz, que só funciona depois que a 1.0 sair. As logos (`marcas/windows.svg`, `mac.svg` e `linux.svg`) são as do Simple Icons, sem mudança: a do Windows é da versão 11.15.0, a última que tinha a marca.
