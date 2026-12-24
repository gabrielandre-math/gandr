# Proposta de landing

Página nova, ainda sem aprovação. A atual, em `site/`, continua como está. Abre sem montagem: qualquer servidor estático nesta pasta serve (`python3 -m http.server`).

- `index.html`, `estilo.css`, `cenas.js`, `ponto.js`: a página. O ponto verde é um elemento só, e cada cena diz onde ele deve estar (`alvos` em `cenas.js`).
- A câmera, em `cenas.js`: `viagem` move o que está dentro de cada `.mundo` por uma lista de poses; `passar` abre o ponto verde de uma cena para a outra na tela de rolagem que separa as duas; `#casa` volta para o quarto usando o mesmo palco da abertura. Os cantos do monitor na cena filmada ficam em `CENA`, no começo da tomada; a cena toda gira junto com a tela até ela ficar de frente. No fim de `#casa`, o ponto cresce até virar o fundo verde da parte seguinte.
- `marca.html`: folha de marca, com a logo animada.
- `trechos/`: os programas mostrados. `node gerar-dados.mjs` roda tudo no Gandr, grava `dados.js` (passos, saídas, diagrama e objetos na memória) e para se `programas.js` não bater com os arquivos. `Media.java` foi compilado e dá a mesma saída; `Media.cs` não foi compilado aqui.
- `telas/editor-4-*.webp` e `telas/editor-10-*.webp`: o editor de verdade em 1920 por 1080, escuro, com `maior-errado.gandr` e `maior.gandr` já executados. É o que aparece no monitor. Quando a câmera chega perto, o código da página (`#codigo-maior`) entra no lugar da captura; as medidas da captura estão em `EDITOR`, em `cenas.js`.
- `uso/` e `uso.js`: o editor de verdade em uso, gravado quadro a quadro no computador (`d-`) e no celular (`c-`): o passo a passo de `aluno.gandr`, um teste de mesa preenchido com um erro e corrigido, e um método novo que entra no diagrama. A rolagem passa os quadros, e `uso.js` guarda onde está a linha, a caixa ou o botão em uso. Só é baixado quando a cena está chegando.
- Os textos do quarto ficam na parte vazia da tela do monitor. `medir`, na tomada, calcula o lugar (`--mx`, `--my`, `--mw`, `--mh`).
- As frases do passo a passo são da página (`dizer`, em `cenas.js`); os valores vêm do `gandr rastrear`.
- `gerar-logo.py`: faz `logo.js` e os SVGs da logo a partir da Onest.
- `filme/`: a cena do quarto, em laço de 19,6 s, sem som, com o editor já composto no monitor. `quarto-1080.mp4` (3,6 MB) para telas largas e `quarto-720.mp4` (1,7 MB) para as estreitas; as fotos são o primeiro quadro. O vídeo só é baixado depois da página pronta e para quando sai da tela. Com internet lenta, economia de dados ou movimento reduzido fica a foto.
- `cartao.jpg`: a imagem que aparece quando alguém manda o link. Ao publicar, troque `og:image` pelo endereço completo.
- Se o GSAP não carregar, a classe `simples` mostra os textos e as telas do editor um embaixo do outro.
- 39,6 s, 11,6 ms e 3.410 vezes: `benchmarks/visualg`. Python e Java: `benchmarks/RESULTADOS.md`.
