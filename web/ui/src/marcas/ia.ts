// As marcas dos provedores de IA nas Preferências. Os SVGs são os oficiais do pacote @lobehub/icons-static-svg (MIT),
// copiados para marcas/ia/ e embutidos na montagem: nada é buscado de fora, nem no app nem no navegador.
// O desenho monocromático (OpenAI, Ollama, Grok, Groq) usa currentColor e acompanha o tema; o colorido fica com as cores da marca.

let arquivos: Record<string, string> = {};
try {
  arquivos = import.meta.glob('./ia/*.svg', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
} catch {
  /* fora do Vite (testes que montam a interface com o esbuild): sem as marcas, fica o plugue */
}

export const POR_PROVEDOR: Record<string, string> = {
  chatgpt: 'openai',
  'claude-plano': 'claude-color',
  ollama: 'ollama',
  anthropic: 'claude-color',
  openai: 'openai',
  gemini: 'gemini-color',
  mistral: 'mistral-color',
  deepseek: 'deepseek-color',
  grok: 'grok',
  groq: 'groq',
  openrouter: 'openrouter-color',
};

/** Um serviço compatível não tem marca: um plugue traçado aqui, na cor do texto. */
const PLUGUE =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">' +
  '<path d="M9 2.5v4.5M15 2.5v4.5"/><path d="M6.5 7h11v3.5a5.5 5.5 0 0 1-11 0z"/><path d="M12 16v2.5a3 3 0 0 0 3 3h3"/></svg>';

let copias = 0;

/**
 * O SVG da marca do provedor, pronto para entrar na página: sem título (o nome vai no texto ao lado), sem tamanho fixo e com
 * os identificadores dos degradês trocados a cada cópia, para uma não pintar com o degradê da outra.
 */
export function marcaDoProvedor(id: string): string {
  const arquivo = POR_PROVEDOR[id];
  const svg = arquivo ? arquivos[`./ia/${arquivo}.svg`] : undefined;
  if (!svg) return PLUGUE.replace('<svg ', '<svg aria-hidden="true" focusable="false" ');
  const n = ++copias;
  const abre = svg.indexOf('>');
  const tag = svg.slice(0, abre).replace(/\s(height|width|style)="[^"]*"/g, '').replace(/^<svg /, '<svg aria-hidden="true" focusable="false" ');
  return (tag + svg.slice(abre))
    .replace(/<title>[\s\S]*?<\/title>/g, '')
    .replace(/id="([^"]+)"/g, `id="$1-m${n}"`)
    .replace(/url\(#([^)]+)\)/g, `url(#$1-m${n})`);
}
