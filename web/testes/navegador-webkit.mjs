// Cliente WebDriver mínimo para os testes num navegador de verdade (WebKitGTK,
// o mesmo motor do app no Linux): sem dependência nova, só o `fetch` do Node.
//
// Precisa do WebKitWebDriver e do MiniBrowser (pacote webkit2gtk-driver no
// Ubuntu e no Debian) e, sem tela, do xvfb.
import { spawn } from 'node:child_process';
import { existsSync, readdirSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
export const esperar = (ms) => new Promise((r) => setTimeout(r, ms));

function acharMiniBrowser() {
  for (const base of ['/usr/lib', '/usr/libexec']) {
    if (!existsSync(base)) continue;
    const pastas = [base, ...readdirSync(base).map((p) => join(base, p))];
    for (const p of pastas) {
      const c = join(p, 'webkit2gtk-4.1', 'MiniBrowser');
      if (existsSync(c)) return c;
    }
  }
  throw new Error('não achei o MiniBrowser; instale o pacote webkit2gtk-driver');
}

/** Sobe o site de web/dist (ou usa o que já está no ar em `site`) e um navegador. Devolve as ações usadas nos testes. */
export async function abrirNavegador({ porta = 8123, largura = 1440, altura = 900, capturas = '', pasta = join(web, 'dist'), site = '' } = {}) {
  // duas cópias do repositório testando ao mesmo tempo não podem usar a mesma porta
  porta = Number(process.env.PORTA) || porta;
  const processos = [];
  const subir = (cmd, args, env) => {
    const p = spawn(cmd, args, { stdio: 'ignore', detached: true, env: { ...process.env, ...env } });
    processos.push(p);
    return p;
  };
  const subirSite = () => subir('python3', [join(web, 'servir.py'), String(porta), pasta]);
  const raiz = site || `http://localhost:${porta}/`;
  let servidor = site ? null : subirSite();
  const driver = porta + 1000;
  const ambiente = { WEBKIT_DISABLE_COMPOSITING_MODE: '1', WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS: '1' };
  if (process.env.DISPLAY || process.env.WAYLAND_DISPLAY) subir('WebKitWebDriver', [`--port=${driver}`], ambiente);
  else subir('xvfb-run', ['-a', '-s', '-screen 0 1600x1000x24', 'WebKitWebDriver', `--port=${driver}`], ambiente);

  const pedir = async (metodo, caminho, corpo) => {
    const r = await fetch(`http://127.0.0.1:${driver}${caminho}`, {
      method: metodo,
      body: corpo === undefined ? undefined : JSON.stringify(corpo),
      // um navegador travado falha o teste em vez de prender o trabalho
      signal: AbortSignal.timeout(90000),
    });
    const j = await r.json();
    if (j.value?.error) throw new Error(`${caminho}: ${j.value.error} ${j.value.message || ''}`);
    return j.value;
  };
  const tentar = async (f, vezes = 60) => {
    for (let i = 0; ; i++) {
      try {
        return await f();
      } catch (e) {
        if (i >= vezes) throw e;
        await esperar(250);
      }
    }
  };
  await tentar(() => pedir('GET', '/status'));
  await tentar(() => fetch(raiz));
  const s = await pedir('POST', '/session', {
    capabilities: { alwaysMatch: { 'webkitgtk:browserOptions': { binary: acharMiniBrowser(), args: ['--automation'] } } },
  });
  const sessao = `/session/${s.sessionId}`;
  await pedir('POST', `${sessao}/window/rect`, { width: largura, height: altura }).catch(() => {});
  await pedir('POST', `${sessao}/timeouts`, { script: 60000 });

  const nav = {
    endereco: raiz,
    abrir: (url) => pedir('POST', `${sessao}/url`, { url: new URL(url, raiz).href }),
    /** Roda `f(...args)` na página e devolve o resultado. */
    rodar: (f, ...args) => pedir('POST', `${sessao}/execute/async`, {
      script: `const args = [...arguments]; const fim = args.pop(); Promise.resolve((${f})(...args)).then((v) => fim({ v }), (e) => fim({ e: String(e && e.stack || e) }));`,
      args,
    }).then((r) => {
      if (r?.e) throw new Error(r.e);
      return r?.v;
    }),
    async ate(f, oQue, ms = 15000, ...args) {
      const fim = Date.now() + ms;
      for (;;) {
        const v = await nav.rodar(f, ...args).catch(() => null);
        if (v) return v;
        if (Date.now() > fim) throw new Error(`esperei e não aconteceu: ${oQue}`);
        await esperar(120);
      }
    },
    async clicar(seletor) {
      await nav.ate(`(s) => !!document.querySelector(s)`, seletor, 8000, seletor);
      const e = await pedir('POST', `${sessao}/element`, { using: 'css selector', value: seletor });
      await pedir('POST', `${sessao}/element/${Object.values(e)[0]}/click`, {});
    },
    /** Digita no elemento com foco. */
    teclar: (texto) => pedir('POST', `${sessao}/actions`, {
      actions: [{ type: 'key', id: 'teclado', actions: [...texto].flatMap((c) => [{ type: 'keyDown', value: c }, { type: 'keyUp', value: c }]) }],
    }),
    /** Teclas juntas: acorde('\uE009', 'k') é Ctrl+K. */
    acorde: (...teclas) => pedir('POST', `${sessao}/actions`, {
      actions: [{ type: 'key', id: 'teclado', actions: [...teclas.map((value) => ({ type: 'keyDown', value })), ...teclas.reverse().map((value) => ({ type: 'keyUp', value }))] }],
    }),
    /** O ponteiro de verdade, passo a passo: { x, y, ms } anda, { aperta: true } e { solta: true } mexem no botão, { espera } para. */
    mouse: (passos, tipo = 'mouse') => pedir('POST', `${sessao}/actions`, {
      actions: [{ type: 'pointer', id: tipo, parameters: { pointerType: tipo }, actions: passos.map((p) => (p.aperta ? { type: 'pointerDown', button: 0 } : p.solta ? { type: 'pointerUp', button: 0 } : p.espera ? { type: 'pause', duration: p.espera } : { type: 'pointerMove', x: Math.round(p.x), y: Math.round(p.y), duration: p.ms ?? 0, origin: 'viewport' })) }],
    }),
    aba: () => pedir('GET', `${sessao}/window`),
    novaAba: async () => (await pedir('POST', `${sessao}/window/new`, { type: 'tab' })).handle,
    irPara: (handle) => pedir('POST', `${sessao}/window`, { handle }),
    limparCookies: () => pedir('DELETE', `${sessao}/cookie`),
    fecharAba: () => pedir('DELETE', `${sessao}/window`),
    tamanho: (width, height) => pedir('POST', `${sessao}/window/rect`, { width, height }),
    async foto(nome) {
      if (!capturas) return;
      mkdirSync(capturas, { recursive: true });
      writeFileSync(join(capturas, `${nome}.png`), Buffer.from(await pedir('GET', `${sessao}/screenshot`), 'base64'));
    },
    /** Para o servidor do site, como quem fica sem internet. */
    derrubarSite: () => process.kill(-servidor.pid, 'SIGKILL'),
    async subirSite() {
      servidor = subirSite();
      await tentar(() => fetch(`http://127.0.0.1:${porta}/`));
    },
    async fechar() {
      await pedir('DELETE', sessao).catch(() => {});
      for (const p of processos) {
        try {
          process.kill(-p.pid, 'SIGTERM');
        } catch {
          /* já saiu */
        }
      }
    },
  };
  return nav;
}
