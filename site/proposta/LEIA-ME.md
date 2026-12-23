# Proposta de landing

Página nova, ainda sem aprovação. A atual, em `site/`, continua como está. Abre sem montagem: qualquer servidor estático nesta pasta serve (`python3 -m http.server`).

- `index.html`, `estilo.css`, `cenas.js`, `ponto.js`: a página. O ponto verde é um elemento só, e cada cena diz onde ele deve estar (`alvos` em `cenas.js`).
- A câmera, em `cenas.js`: `viagem` move o que está dentro de cada `.mundo` por uma lista de poses; `passar` abre o ponto verde de uma cena para a outra na tela de rolagem que separa as duas; `#casa` volta para o quarto usando o mesmo palco da abertura. Trocando a foto ou pondo o vídeo, os cantos do monitor ficam em `TELA` e o contorno do ombro em `borda`, no começo da tomada.
- `marca.html`: folha de marca, com a logo animada.
- `trechos/`: os programas mostrados. `node gerar-dados.mjs` roda tudo no Gandr, grava `dados.js` (passos, saídas, diagrama e objetos na memória) e para se `programas.js` não bater com os arquivos. `Media.java` foi compilado e dá a mesma saída; `Media.cs` não foi compilado aqui.
- `telas/editor-4-*.webp` e `telas/editor-10-*.webp`: o editor de verdade em 1920 por 1080, escuro, com `maior-errado.gandr` e `maior.gandr` já executados. É o que aparece no monitor. Quando a câmera chega perto, o código da página (`#codigo-maior`) entra no lugar da captura; as medidas da captura estão em `EDITOR`, em `cenas.js`.
- `gerar-logo.py`: faz `logo.js` e os SVGs da logo a partir da Onest.
- `filme/`: a foto do quarto. O ombro que fica na frente do monitor é recortado dela na hora. Para pôr um vídeo em laço no lugar, copie o arquivo para a pasta e escreva `<html lang="pt-BR" data-filme="filme/quarto.mp4">`. A câmera do vídeo precisa ser parada e igual à da foto, e o editor já vem composto na tela do monitor. Em internet lenta e com movimento reduzido fica a foto.
- 39,6 s, 11,6 ms e 3.410 vezes: `benchmarks/visualg`. Python e Java: `benchmarks/RESULTADOS.md`.
