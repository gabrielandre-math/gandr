// Interface do editor web do Gandr (React + CodeMirror + Motion).
//
// `npm run build` grava em ../dist/ o index.html, o app.js e o estilo.css; o
// montar.sh, antes, apaga a pasta e, depois, copia o gandr.wasm, o
// trabalhador, os módulos de apoio (projeto.js, compartilhar.js...), os
// exemplos e as fontes. No `npm run dev` esses arquivos vêm de ../dist/ (rode
// o montar.sh uma vez antes) e de ../.
import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { join, extname } from 'node:path';

const web = join(import.meta.dirname, '..');
const TIPOS: Record<string, string> = {
  '.js': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.gandr': 'text/plain; charset=utf-8',
  '.ttf': 'font/ttf',
  '.png': 'image/png',
  '.html': 'text/html; charset=utf-8',
};

function arquivosDoNucleo(): Plugin {
  return {
    name: 'gandr-arquivos-do-nucleo',
    configureServer(servidor) {
      servidor.middlewares.use((req, res, proximo) => {
        const caminho = decodeURIComponent((req.url || '/').split('?')[0]);
        if (caminho === '/' || caminho.startsWith('/@') || caminho.startsWith('/src/') || caminho.startsWith('/node_modules/')) return proximo();
        for (const base of [join(web, 'dist'), web]) {
          const p = join(base, caminho);
          if (p.startsWith(base) && existsSync(p) && statSync(p).isFile() && !p.endsWith('index.html') && !p.endsWith('painel.html') && !p.endsWith('turmas.html') && !p.endsWith('pecas.html')) {
            res.setHeader('Content-Type', TIPOS[extname(p)] || 'application/octet-stream');
            res.setHeader('Cross-Origin-Opener-Policy', 'same-origin');
            res.setHeader('Cross-Origin-Embedder-Policy', 'require-corp');
            res.end(readFileSync(p));
            return;
          }
        }
        proximo();
      });
    },
  };
}

/** O CodeMirror escreve o tema dele com uma classe gerada na frente (`.x1 .cm-activeLine`), que vence um
 *  `.cm-activeLine` da nossa folha. Cada regra `.cm-` daqui ganha peso para valer sempre, na mesma ordem
 *  entre elas. `:root` repetido, e não `:is(#id)`, por causa dos WebKit antigos. */
const PESO = ':root'.repeat(6);
const estiloDoEditor = {
  postcssPlugin: 'gandr-estilo-do-editor',
  Rule(regra: { selectors: string[] }) {
    if (!regra.selectors.some((s) => s.includes('.cm-') && !s.startsWith(PESO))) return;
    regra.selectors = regra.selectors.map((s) => (!s.includes('.cm-') || s.startsWith(PESO) ? s : s.startsWith('[data-') ? PESO + s : `${PESO} ${s}`));
  },
};

// Duas montagens na mesma pasta: o editor (index.html, app.js, estilo.css) e, com `--mode painel`, o
// painel do professor, a entrada das turmas e a vitrine das peças (painel.html, turmas.html e pecas.html,
// com painel.js, turmas.js, pecas.js e um painel.css só). Separadas, o código do editor fica todo no app.js, sem um pedaço comum com o painel.
// `--mode imersivo` monta o modo de assistir para outras páginas, num imersivo.js e num imersivo.css.
// `--mode mascotes` monta só os mascotes, num mascotes.js que põe `Mascotes` na página.
export default defineConfig(({ mode }) => {
  const painel = mode === 'painel';
  const imersivo = mode === 'imersivo';
  const mascotes = mode === 'mascotes';
  return {
    base: './',
    plugins: [react(), arquivosDoNucleo()],
    publicDir: false,
    css: { postcss: { plugins: [estiloDoEditor] } },
    server: {
      headers: { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' },
      // o Aprender lê docs/aprender e docs/livro no `npm run dev`
      fs: { allow: [import.meta.dirname, join(web, '..', 'docs')] },
    },
    build: {
      outDir: '../dist',
      emptyOutDir: false,
      assetsDir: 'assets',
      cssCodeSplit: false,
      // O app de computador usa o WebKit do sistema, e o Tauri aceita macOS 10.15 (Safari 13): com este
      // alvo o CSS final mantém os prefixos (como -webkit-appearance) de que esse WebKit precisa.
      // os telefones que pararam de receber versões novas do sistema (iPhone 7, Android 7) também abrem
      target: ['chrome87', 'edge88', 'firefox78', 'safari14'],
      cssTarget: ['chrome87', 'edge88', 'firefox78', 'safari13'],
      chunkSizeWarningLimit: 2000,
      rollupOptions: {
        ...(imersivo ? { preserveEntrySignatures: 'strict' as const } : {}),
        input: mascotes
          ? { mascotes: join(import.meta.dirname, 'src/explicar/mascotes/solto.ts') }
          : imersivo
          ? { imersivo: join(import.meta.dirname, 'src/imersivo/pagina.ts') }
          : painel
          ? { painel: join(import.meta.dirname, 'painel.html'), turmas: join(import.meta.dirname, 'turmas.html'), pecas: join(import.meta.dirname, 'pecas.html') }
          : join(import.meta.dirname, 'index.html'),
        output: {
          ...(mascotes ? { format: 'iife' as const } : {}),
          entryFileNames: painel || imersivo || mascotes ? '[name].js' : 'app.js',
          chunkFileNames: painel ? 'assets/painel-[name]-[hash].js' : 'assets/[name]-[hash].js',
          assetFileNames: (a) => (a.names?.some((n) => n.endsWith('.css')) ? (imersivo ? 'imersivo.css' : painel ? 'painel.css' : 'estilo.css') : 'assets/[name]-[hash][extname]'),
        },
      },
    },
  };
});
