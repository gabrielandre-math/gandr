# Site do Gandr

Página de apresentação do Gandr, separada do editor em `web/`. Vite, TypeScript, GSAP e Lenis, sem framework.

## Comandos

```sh
cd site
npm install
npm run dev        # servidor local
npm run build      # confere os tipos e monta em dist/
npm run verificar  # texto da página e trechos de código
```

`npm run verificar` precisa do Gandr compilado (`cargo build --release` na raiz) ou da variável `GANDR`.

## De onde vem cada coisa

- `src/trechos/`: os programas mostrados na página. Cada `.gandr` tem ao lado a saída real (`.saida`) e, quando há
  diagrama, o Mermaid que `gandr diagrama` gera (`.classes.mmd`, `.fluxo.mmd`). O script `verificar-trechos.mjs`
  roda tudo de novo e acusa qualquer diferença. `Busca.java` e `Main.java` foram compilados com `javac` e dão a mesma
  saída; os arquivos C# não foram compilados aqui.
- `src/trechos/corretor.saida`: saída de `gandr corrigir exemplos/exercicios/soma`, com a linha do caminho das notas
  removida.
- `src/assets/capturas/`: capturas da IDE das fases 1 a 4, em WebP.
- Números da seção de desempenho: `benchmarks/RESULTADOS.md` (tabela de 15/12/2026). O tempo do `escreva("olá")` e o
  tamanho do executável foram medidos em 16/12/2026.
- Marcas: C# e Java da biblioteca svgl, Rust e GitHub do Simple Icons, bandeira do flag-icons.

## Pontos de atualização

- Roteiro (`#roteiro` em `index.html`): o item do assistente de estudo está com `hidden` até o recurso existir.
- Quando a UML 2.5 completa entrar na IDE, trocar o texto do item "UML 2.5 completa" e incluir as capturas novas em
  `src/assets/capturas/` e na galeria.
