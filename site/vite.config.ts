import { defineConfig } from 'vite';

// Caminhos relativos: o site abre de qualquer pasta, de um domínio próprio ou
// de um subcaminho, sem configurar nada.
export default defineConfig({
  base: './',
  build: {
    target: 'es2022',
    assetsInlineLimit: 0,
  },
});
