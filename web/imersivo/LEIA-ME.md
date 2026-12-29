# O modo de assistir

No editor é o botão Assistir (F7): grava a execução e mostra o algoritmo acontecendo em tela cheia. O motor fica em `web/ui/src/imersivo`. A cena sai só do que a execução gravou, então vale para qualquer programa.

## Em outra página

`sh web/montar.sh` deixa em `web/dist` o `imersivo.js` (43 KB comprimido) e o `imersivo.css`. Carregue só quando a pessoa pedir:

```html
<link rel="stylesheet" href="imersivo.css">
<div id="cena" style="height: 560px"></div>
<script type="module">
  const { assistir } = await import('./imersivo.js');
  const cena = await assistir(document.getElementById('cena'), codigo, { tema: 'escuro' });
  // cena.fechar() tira a cena da página
</script>
```

- **O código roda no navegador.** Ponha na mesma pasta o `trabalhador.js` e o `gandr.wasm`, ou diga onde estão em `base`. O `gandr.wasm` só baixa nessa hora.
- **Opções:** `nome`, `tema` (`claro` ou `escuro`), `entrada` (as respostas do `leia()`), `base`, `telaCheia` e `aoSair`.
- **Erro no código:** `assistir` falha com a linha e a mensagem, para a página mostrar.
- **Sem baixar o Gandr:** `node web/imersivo/gravar.mjs programa.gandr gravacao.json` grava a execução, e `assistirGravacao(elemento, gravacao, opcoes)` mostra.
- **Letras:** a página precisa ter `Onest` e `JetBrains Mono Variable`. Sem elas a cena usa as do sistema.

## Os testes

- `node web/testes/cenas.mjs`: 26 programas que o motor nunca viu e os de `exemplos/`, no computador e no telefone.
- `node web/testes/alcance.mjs`: os 1.035 programas de `web/testes/catalogo`; todos têm de virar cena.
- `node web/testes/verdade.mjs`: compara cada momento desses programas com a memória gravada: valores, frases, e o lugar de cada nome e número.
- `node web/testes/qualidade.mjs`: conta letra pequena, texto cortado e estrutura que muda de lugar. Falha se passar do teto de `qualidade.json`.
- `node web/testes/assistir.mjs`: o botão, o teclado e a página de fora, num navegador de verdade.

Os gestos de cada ação estão em [gramatica-visual.md](gramatica-visual.md).
