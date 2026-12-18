# Site do Gandr

Página de apresentação do Gandr, separada do editor em `web/`. Vite, TypeScript, GSAP e Lenis, sem framework.

## Comandos

```sh
cd site
npm install
npm run dev        # compila o Gandr para WebAssembly e abre o servidor local
npm run build      # o mesmo WebAssembly, confere os tipos e monta em dist/
npm run wasm       # só compila o Gandr para WebAssembly
npm run verificar  # texto da página e trechos de código
```

`npm run dev` e `npm run build` rodam `scripts/preparar-wasm.mjs`, que compila `crates/gandr_web` com
`cargo build --target wasm32-unknown-unknown --profile web` e copia o resultado para `src/assets/gandr.wasm` (fora do
git). Na primeira vez: `rustup target add wasm32-unknown-unknown`.

`npm run verificar` precisa do Gandr compilado (`cargo build --release` na raiz) ou da variável `GANDR`.

Para a prévia do link (WhatsApp, LinkedIn) mostrar a imagem, monte com o endereço final do site:
`GANDR_SITE_URL=https://endereco-do-site npm run build`. Sem a variável, `og:image` fica com caminho relativo.

## De onde vem cada coisa

- `src/trechos/`: os programas mostrados na página. Cada `.gandr` tem ao lado a saída real (`.saida`) e, quando há
  diagrama, o Mermaid que `gandr diagrama` gera (`.classes.mmd`, `.fluxo.mmd`, `.sequencia.mmd`). O script `verificar-trechos.mjs`
  roda tudo de novo e acusa qualquer diferença. `Busca.java` e `Main.java` foram compilados com `javac` e dão a mesma
  saída; os arquivos C# não foram compilados aqui.
- `src/trechos/corretor.saida`: saída de `gandr corrigir exemplos/exercicios/soma`, com a linha do caminho das notas
  removida.
- Editor do topo: `src/motor.ts` fala com `src/gandr-trabalhador.ts`, um Web Worker que carrega o `gandr.wasm` e chama
  `executar` e `uml_gerar` (`src/gandr-wasm.ts`). As mensagens de erro saem no mesmo formato do terminal.
- `src/assets/capturas/`: capturas da IDE em WebP, 1440 de largura. UML 2.5 de `capturas-ide-fase-5/classes-largo-*`,
  ajuda para entender o erro de `capturas-ide-fase-6/erro-*`.
  Painel do professor (`painel-*`) recortado das telas da turma de exemplo, as mesmas de `docs/painel-do-professor/`.
- `src/assets/fontes/Onest-wght-latin.woff2`: subconjunto latino da Onest (`Onest-wght.ttf`, mantida como fonte),
  feito com `python3 scripts/subconjunto-fonte.py` (precisa de fonttools e brotli).
- `public/`: favicon, ícone da tela inicial e `og.png`, gerados por `python3 scripts/gerar-icones.py` (Pillow e
  fonttools).
- Seção 2.0 (Diagramas): classes e sequência de `conta.gandr` (`conta.classes.mmd`, `conta.sequencia.mmd`), fluxograma
  de `busca.gandr`, teste de mesa lido de `comandos/2-rastrear.resultado` e Big O lido de `insercao.saida` (as duas
  tabelas de `contar operacoes`). O desenho de cada um sai desses arquivos em `src/diagramas.ts` e em `montarOficina`
  (`src/main.ts`); a seção fica presa na tela e a rolagem passa pelas cinco cenas.
- Seção 6.0 (VisuAlg): os números são os de `benchmarks/visualg` (seção "Comparação com o VisuAlg 3.0.7" de
  `benchmarks/RESULTADOS.md`). Estão em `CONTRA` (`src/main.ts`) e na tabela da seção; ao medir de novo, trocar os dois.
  A rolagem anda o relógio do VisuAlg de 0 ao fim, com a seção presa na tela.
- Seção 7.0 (Linguagens do mercado): `python3 benchmarks/comparar.py --rodadas 5` de 18/12/2026 num Xeon 2,1 GHz com 4 núcleos
  (Linux x64, Python 3.13.18, OpenJDK 21). Os valores estão em `MEDIDAS` (`src/main.ts`), no placar e nas notas da
  seção; ao medir de novo, trocar os três. O tempo do `escreva("olá")` é o menor de 7 execuções e o tamanho é o do
  executável de `cargo build --release` depois de `strip`. A corrida do gráfico anda em tempo real, na mesma escala.
- `src/trechos/exemplos/`: os programas das abas do editor do topo, cada um com a sua `.saida`.
- `src/trechos/comandos/`: a seção Terminal. Cada `.cmd` tem os comandos de um cartão, e o `.resultado` ao lado é o que
  o terminal mostrou. `verificar-trechos.mjs` roda os comandos numa cópia da pasta e compara, sem contar tempos em ms
  e tamanhos em KiB; `node scripts/verificar-trechos.mjs --gravar` regrava os `.resultado`.
- Tabela da seção Recursos: VisuAlg pelo tutorial da UFPE e pela página da versão 3.0.7 no SourceForge, Portugol
  Studio pelo artigo do WEI 2014 (que diz que a linguagem não tem orientação a objetos), Python pela documentação do
  `pdb` e do `unittest`. As fontes ficam em "Fontes", abaixo da tabela.
- Marcas: C# e Java da biblioteca svgl, Rust e GitHub do Simple Icons, bandeira do flag-icons.

## Pontos de atualização

- Roteiro (`#roteiro` em `index.html`): UML 2.5, compilação nativa, paralelismo e ajuda para entender o erro estão como prontos; a
  máquina de registradores é o próximo passo descrito em `benchmarks/RESULTADOS.md`.
- Ainda não existem capturas do Aprender gandr. nem da tela do VisuAlg com erro no tema escuro; quando existirem,
  entram em `src/assets/capturas/` e na seção de ferramentas.
