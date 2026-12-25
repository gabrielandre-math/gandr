// O editor sem internet, do lado da página: liga o offline.js e cuida da troca
// de versão (as regras estão no começo de web/offline.js).
import { NATIVO } from './nativo';
import { definir, ler, useEstado } from './estado';

let registro: ServiceWorkerRegistration | null = null;
/** A página já respondeu a um toque ou a uma tecla: não dá mais para recarregar sem pedir. */
let emUso = false;
let recarregando = false;

const local = /^(localhost|127\.|\[::1\])/.test(location.host);
/** Em localhost só com ?offline: quem mexe no editor quer ver o arquivo que acabou de montar. */
const vale = () => !NATIVO && 'serviceWorker' in navigator && 'caches' in window && (!local || new URLSearchParams(location.search).has('offline'));

const esperar = (ms: number) => new Promise<void>((pronto) => setTimeout(pronto, ms));

/** O pedido terminou antes do prazo? Um que falhou também terminou. */
const terminou = (pedido: Promise<unknown>, ms: number) => Promise.race([pedido.then(() => true, () => true), esperar(ms).then(() => false)]);

/**
 * No WebKit, recarregar a página nos poucos milissegundos entre o offline.js
 * chegar e o registro responder prende a fila: registrar, conferir e sair não
 * respondem mais, em nenhuma aba, até o navegador fechar. Este prazo só conta
 * a chegada do offline.js (7 KB), nunca a da cópia inteira.
 */
const PRAZO = 30000;

function recarregar() {
  if (recarregando) return;
  recarregando = true;
  location.reload();
}

/** Outra aba já trocou de versão: a daqui só precisa recarregar. */
let trocouFora = false;

/** Há uma versão nova: troca na hora se ninguém começou a usar a página; senão, avisa. */
function versaoPronta() {
  if (emUso) definir({ versaoNova: true });
  else atualizarEditor();
}

/** Passa para a versão nova. O código fica no navegador e volta igual. */
export function atualizarEditor() {
  if (trocouFora) return recarregar();
  const espera = registro?.waiting;
  if (!espera) return void recomecar();
  pediuTroca = true;
  espera.postMessage('trocar'); // controllerchange recarrega a página
}
let pediuTroca = false;

/** A cópia velha que a fila presa deixou respondendo (conferirPreso). */
let copiaPresa = '';

/** Sem o offline.js e sem as cópias, a próxima abertura vem inteira da rede. */
async function recomecar() {
  // com a fila presa não dá para sair do offline.js; só a cópia velha vai embora, porque a nova pode já estar guardada
  if (copiaPresa) await caches.delete(copiaPresa);
  else {
    await registro?.unregister();
    for (const nome of await caches.keys()) if (nome.startsWith('gandr-editor-')) await caches.delete(nome);
  }
  recarregar();
}

function acompanhar(novo: ServiceWorker | null) {
  novo?.addEventListener('statechange', () => {
    if (novo.state === 'installed' && navigator.serviceWorker.controller) versaoPronta();
  });
}

async function lerVersao(arquivo: string): Promise<string | null> {
  try {
    const r = await fetch(`${arquivo}?${Date.now()}`, { cache: 'no-store' });
    return r.ok ? (await r.json()).versao : null;
  } catch {
    return null; // sem internet
  }
}

async function conferirVersao() {
  if (!registro || !navigator.serviceWorker.controller) return;
  if (!(await terminou(registro.update(), PRAZO))) return conferirPreso();
  if (registro.waiting) return versaoPronta();
  if (registro.installing) return;
  // o offline.js não viu nada de novo, mas a rede diz que há: sai dele (uma vez por aba, para não rodar em círculo)
  const [noAr, aqui] = await Promise.all([lerVersao('versao.json'), lerVersao('versao-guardada.json')]);
  if (!noAr || !aqui || noAr === aqui) return navigator.serviceWorker.controller.postMessage('limpar');
  if (sessionStorage.getItem('gandr.recomecou') === noAr) return;
  sessionStorage.setItem('gandr.recomecou', noAr);
  versaoPronta();
}

/**
 * Com a fila presa, a cópia velha continuaria respondendo. Sem ela, a
 * página volta a vir da rede, já na versão nova, e a próxima vez que o
 * navegador abrir guarda tudo de novo.
 */
async function conferirPreso() {
  if (!navigator.serviceWorker.controller) return; // a primeira visita: a página já vem da rede
  const [noAr, aqui] = await Promise.all([lerVersao('versao.json'), lerVersao('versao-guardada.json')]);
  if (!noAr || !aqui || noAr === aqui) return;
  const caixa = `gandr-editor-${aqui}`;
  if (!(await caches.has(caixa)) || !(await (await caches.open(caixa)).keys()).length) return; // já vem da rede
  copiaPresa = caixa;
  versaoPronta();
}

/** O Gandr terminou de carregar (ou desistiu). */
const carregou = () =>
  new Promise<void>((pronto) => {
    if (ler().carga !== 'carregando') return pronto();
    const parar = useEstado.subscribe((s) => {
      if (s.carga === 'carregando') return;
      parar();
      pronto();
    });
  });

export function ligarSemInternet() {
  const rede = () => {
    const caiu = !navigator.onLine;
    if (caiu === ler().semInternet) return;
    definir({ semInternet: caiu });
  };
  addEventListener('online', rede);
  addEventListener('offline', rede);
  rede();
  if (!vale()) return;
  for (const t of ['pointerdown', 'keydown'] as const) addEventListener(t, () => (emUso = true), { once: true, capture: true });
  const tinha = !!navigator.serviceWorker.controller;
  navigator.serviceWorker.addEventListener('controllerchange', () => {
    if (!tinha) return; // a primeira visita só passou a ter a cópia
    if (pediuTroca || !emUso) return recarregar();
    trocouFora = true;
    definir({ versaoNova: true });
  });
  // a primeira cópia espera o Gandr carregar: na internet lenta ela dobrava o tempo até poder rodar.
  // E mais um pouco: quem recarrega, recarrega logo que a página abre, e isso não pode cair no meio do registro (PRAZO)
  void (tinha ? Promise.resolve() : carregou().then(() => esperar(3000)))
    .then(async () => {
      const pedido = navigator.serviceWorker.register('offline.js', { updateViaCache: 'none' });
      if (!(await terminou(pedido, PRAZO))) void conferirPreso();
      return pedido;
    })
    .then((r) => {
      registro = r;
      if (r.waiting && navigator.serviceWorker.controller) return versaoPronta();
      acompanhar(r.installing);
      r.addEventListener('updatefound', () => acompanhar(r.installing));
      void conferirVersao();
      // uma aba aberta o dia todo também fica sabendo
      setInterval(() => void conferirVersao(), 60 * 60 * 1000);
      return undefined;
    })
    .catch(() => undefined); // sem o offline.js, o editor funciona como sempre com internet
}
