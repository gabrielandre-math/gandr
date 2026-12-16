import { defineConfig, type Plugin } from 'vite';

declare const process: { env: Record<string, string | undefined> };

// Endereço público do site, para a prévia do link (og:image e og:url pedem
// endereço absoluto). Sem ele, a imagem fica com caminho relativo.
const enderecoDoSite = (process.env.GANDR_SITE_URL ?? '').replace(/\/+$/, '');

const previaDoLink: Plugin = {
  name: 'gandr-previa-do-link',
  transformIndexHtml(html) {
    let r = html.replaceAll('%GANDR_SITE_URL%/', enderecoDoSite ? `${enderecoDoSite}/` : './');
    if (enderecoDoSite) {
      r = r.replace('<meta property="og:type"', `<meta property="og:url" content="${enderecoDoSite}/" />\n    <meta property="og:type"`);
    }
    return r;
  },
};

// Caminhos relativos: o site abre de qualquer pasta, de um domínio próprio ou
// de um subcaminho, sem configurar nada.
export default defineConfig({
  base: './',
  plugins: [previaDoLink],
  build: {
    target: 'es2022',
    assetsInlineLimit: 0,
  },
});
