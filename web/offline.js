// O editor sem internet. Depois da primeira visita, este arquivo guarda uma
// cópia do editor inteiro no navegador e responde com ela.
//
// Ninguém fica preso numa versão antiga:
// - VERSAO e ARQUIVOS são escritos pela montagem (web/offline.mjs). Uma versão
//   publicada muda este arquivo, e o navegador confere se ele mudou a cada
//   visita, sem usar a cópia guardada;
// - cada versão tem a sua cópia, completa ou nenhuma: se um arquivo falha, a
//   nova não entra e a que funciona continua;
// - o que o editor acabou de baixar não desce de novo: cada arquivo tem a sua
//   soma, e serve a cópia da versão anterior, a que a página deixou ou a do
//   próprio navegador, quando a soma bate;
// - uma página só usa arquivos da mesma versão. A troca acontece ao abrir o
//   editor ou quando a pessoa aceita o aviso (web/ui/src/offline.ts);
// - `versao.json` sempre vem da rede: é por ele que a página descobre que está
//   atrasada, mesmo se este arquivo der defeito.
//
// O código do aluno não passa por aqui: ele fica no localStorage.

const VERSAO = 'desenvolvimento';
const ARQUIVOS = {}; // endereço: soma SHA-256

const PREFIXO = 'gandr-editor-';
const CAIXA = PREFIXO + VERSAO;
const raiz = new URL('./', self.location.href);
const guardados = new Map(Object.entries(ARQUIVOS).map(([a, soma]) => [new URL(a, raiz).href, soma]));

/** O arquivo com a soma certa: das cópias daqui, da cópia do navegador e, se as duas forem de outra versão, da rede. */
async function buscar(url, soma) {
  for (const cache of ['daqui', 'default', 'reload']) {
    const r = cache === 'daqui' ? await caches.match(url) : await fetch(new Request(url, { cache }));
    if (!r) continue;
    if (!r.ok) throw new Error(`${url}: HTTP ${r.status}`);
    const bytes = await r.arrayBuffer();
    const daqui = [...new Uint8Array(await crypto.subtle.digest('SHA-256', bytes))].map((b) => b.toString(16).padStart(2, '0')).join('');
    if (daqui !== soma) continue;
    const cabecalhos = new Headers(r.headers);
    // o corpo já está aberto: o tamanho e a compressão do caminho não valem mais
    cabecalhos.delete('content-encoding');
    cabecalhos.delete('content-length');
    return new Response(bytes, { headers: cabecalhos });
  }
  throw new Error(`${url}: a rede entregou outra versão`);
}

self.addEventListener('install', (e) => {
  e.waitUntil(
    (async () => {
      const caixa = await caches.open(CAIXA);
      try {
        // quatro por vez, para não disputar a internet com quem está usando o editor
        const fila = [...guardados];
        const puxar = async () => {
          for (let x = fila.shift(); x; x = fila.shift()) await caixa.put(x[0], await buscar(...x));
        };
        await Promise.all([puxar(), puxar(), puxar(), puxar()]);
      } catch (erro) {
        await caches.delete(CAIXA);
        throw erro;
      }
    })(),
  );
});

/** Apaga as cópias velhas, menos com outra aba aberta: ela pode ser da versão anterior. */
async function limpar() {
  if ((await self.clients.matchAll({ type: 'window', includeUncontrolled: true })).length > 1) return;
  for (const nome of await caches.keys()) if (nome.startsWith(PREFIXO) && nome !== CAIXA) await caches.delete(nome);
}

self.addEventListener('activate', (e) => {
  e.waitUntil(limpar().then(() => self.clients.claim()));
});

self.addEventListener('message', (e) => {
  if (e.data === 'trocar') self.skipWaiting();
  // com uma versão nova esperando, a cópia dela fica
  if (e.data === 'limpar' && !self.registration.waiting && !self.registration.installing) e.waitUntil(limpar());
});

self.addEventListener('fetch', (e) => {
  if (e.request.method !== 'GET') return;
  const url = new URL(e.request.url);
  url.search = '';
  url.hash = '';
  if (url.href === raiz.href) url.pathname += 'index.html';
  // a página pergunta de que versão é a cópia que ela está usando
  if (url.href === new URL('versao-guardada.json', raiz).href) {
    e.respondWith(new Response(JSON.stringify({ versao: VERSAO })));
    return;
  }
  // o que não é do editor (a IA, a turma, versao.json) vai direto para a rede
  const daAnterior = url.href.startsWith(new URL('assets/', raiz).href); // um pedaço que uma aba velha ainda pede
  if (!guardados.has(url.href) && !daAnterior) return;
  e.respondWith(
    (async () => {
      const caixa = await caches.open(CAIXA);
      return (await caixa.match(url.href)) || (await caches.match(url.href)) || fetch(e.request);
    })(),
  );
});
