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
- Números da seção de desempenho: `python3 benchmarks/comparar.py --rodadas 5 --interpretado` rodado em 16/12/2026
  num Xeon 2,3 GHz com 4 núcleos (Python 3.13), com o Gandr da main daquele dia. O tempo do `escreva("olá")` é o
  menor de 7 execuções e o tamanho é o do executável de `cargo build --release` depois de `strip`. Os valores estão em
  `MEDIDAS` (`src/main.ts`) e no texto da seção; ao medir de novo, trocar os dois.
- Marcas: C# e Java da biblioteca svgl, Rust e GitHub do Simple Icons, bandeira do flag-icons.

## Pontos de atualização

- Roteiro (`#roteiro` em `index.html`): UML 2.5, compilação nativa e ajuda para entender o erro estão como prontos; a
  máquina de registradores é o próximo passo descrito em `benchmarks/RESULTADOS.md`.
- As capturas da galeria são das fases 1 a 4 da IDE. Faltam capturas do editor de UML 2.5 e da ajuda para entender o
  erro; quando existirem, entram em `src/assets/capturas/` e na seção de ferramentas.
