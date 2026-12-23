# Proposta de landing

Página nova, ainda sem aprovação. A atual, em `site/`, continua como está. Abre sem montagem: qualquer servidor estático nesta pasta serve (`python3 -m http.server`).

- `index.html`, `estilo.css`, `cenas.js`, `ponto.js`: a página. O ponto verde é um elemento só, e cada cena diz onde ele deve estar (`alvos` em `cenas.js`).
- `marca.html`: folha de marca, com a logo animada.
- `trechos/`: os programas mostrados. `node gerar-dados.mjs` roda tudo no Gandr, grava `dados.js` e para se `programas.js` não bater com os arquivos. `Media.java` foi compilado e dá a mesma saída; `Media.cs` não foi compilado aqui.
- `gerar-logo.py`: faz `logo.js` e os SVGs da logo a partir da Onest.
- `filme/`: a foto do quarto e o ombro recortado, que fica na frente do código. Para trocar a foto pelo vídeo em loop, ponha o arquivo na pasta e escreva `<html lang="pt-BR" data-filme="filme/quarto.mp4">`. A câmera do vídeo tem que ser parada e igual à da foto. No celular, em internet lenta e com movimento reduzido fica a foto.
- 39,6 s, 11,6 ms e 3.410 vezes: `benchmarks/visualg`. Python e Java: `benchmarks/RESULTADOS.md`.
