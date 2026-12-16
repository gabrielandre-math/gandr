// Cliente do Gandr em WebAssembly para o editor do topo: carrega o .wasm só
// quando o visitante mexe no editor, roda cada pedido num Web Worker e, se o
// navegador não deixar criar o trabalhador, roda na própria página.

import wasmUrl from './assets/gandr.wasm?url';
import type { DiagramaUml, Diagnostico, Execucao, Pedido } from './gandr-wasm';

type Resposta = { ok: true; resposta: unknown; ms: number } | { ok: false; erro: string };

let trabalhador: Worker | null = null;
let semTrabalhador = false;
let proximo = 1;
const esperando = new Map<number, (r: Resposta) => void>();
let moduloLocal: Promise<WebAssembly.Module> | null = null;

const urlAbsoluta = () => new URL(wasmUrl, document.baseURI).href;

function criarTrabalhador(): Worker | null {
  if (semTrabalhador) return null;
  if (trabalhador) return trabalhador;
  try {
    const w = new Worker(new URL('./gandr-trabalhador.ts', import.meta.url), { type: 'module' });
    w.onmessage = (ev: MessageEvent<Resposta & { id: number }>) => {
      const f = esperando.get(ev.data.id);
      esperando.delete(ev.data.id);
      f?.(ev.data);
    };
    w.onerror = (ev) => {
      ev.preventDefault();
      // o trabalhador nem chegou a rodar (política da página, por exemplo):
      // os pedidos pendentes vão para a própria página
      semTrabalhador = true;
      trabalhador = null;
      w.terminate();
      const pendentes = [...esperando.values()];
      esperando.clear();
      pendentes.forEach((f) => f({ ok: false, erro: '__sem_trabalhador__' }));
    };
    trabalhador = w;
    return w;
  } catch {
    semTrabalhador = true;
    return null;
  }
}

async function naPagina(pedido: Pedido): Promise<Resposta> {
  const { atender, compilarModulo } = await import('./gandr-wasm');
  try {
    moduloLocal ??= compilarModulo(urlAbsoluta());
    const m = await moduloLocal;
    const inicio = performance.now();
    const resposta = atender(m, pedido);
    return { ok: true, resposta, ms: performance.now() - inicio };
  } catch (erro) {
    return { ok: false, erro: erro instanceof Error ? erro.message : String(erro) };
  }
}

async function pedir(pedido: Pedido): Promise<Resposta> {
  const w = criarTrabalhador();
  if (!w) return naPagina(pedido);
  const id = proximo++;
  const r = await new Promise<Resposta>((pronto) => {
    esperando.set(id, pronto);
    w.postMessage({ id, url: urlAbsoluta(), pedido });
  });
  if (!r.ok && r.erro === '__sem_trabalhador__') return naPagina(pedido);
  return r;
}

/** Baixa e compila o .wasm antes do primeiro Executar. */
export function aquecer() {
  void pedir({ op: 'classes', codigo: '' });
}

/** Encerra o programa que está rodando (só funciona com o trabalhador). */
export function parar(): boolean {
  if (!trabalhador) return false;
  trabalhador.terminate();
  trabalhador = null;
  const pendentes = [...esperando.values()];
  esperando.clear();
  pendentes.forEach((f) => f({ ok: false, erro: '__parado__' }));
  return true;
}

export async function executar(codigo: string): Promise<{ execucao?: Execucao; ms?: number; erro?: string; parado?: boolean }> {
  const r = await pedir({ op: 'executar', codigo });
  if (r.ok) return { execucao: r.resposta as Execucao, ms: r.ms };
  if (r.erro === '__parado__') return { parado: true };
  return { erro: r.erro };
}

export async function classes(codigo: string): Promise<DiagramaUml | null> {
  const r = await pedir({ op: 'classes', codigo });
  return r.ok ? (r.resposta as DiagramaUml) : null;
}

/** As mensagens no formato do terminal (`gandr executar`). */
export function formatarDiagnosticos(ds: Diagnostico[], codigo: string, arquivo: string): string {
  const linhas = codigo.split('\n');
  const blocos = ds.map((d) => {
    const tipo = d.severidade === 'erro' ? 'erro' : d.severidade === 'aviso' ? 'aviso' : d.severidade;
    const out = [`${tipo}[${d.codigo}]: ${d.mensagem}`];
    if (d.linha != null && d.coluna != null) {
      const larg = String(d.linha).length;
      const vazio = `${' '.repeat(larg)} |`;
      out.push(`${' '.repeat(larg)}--> ${arquivo}:${d.linha}:${d.coluna}`);
      out.push(vazio);
      out.push(`${d.linha} | ${linhas[d.linha - 1] ?? ''}`);
      const rot = d.rotulos.find((r) => r.principal && r.linha === d.linha) ?? null;
      const ini = rot?.coluna ?? d.coluna;
      const fimL = rot?.fim ?? d.fim;
      const n = fimL && fimL.linha === d.linha ? Math.max(1, fimL.coluna - ini) : 1;
      out.push(`${vazio}${' '.repeat(ini)}${'^'.repeat(n)}${rot?.mensagem ? ` ${rot.mensagem}` : ''}`);
      out.push(vazio);
      const pre = `${' '.repeat(larg)} = `;
      if (d.explicacao) out.push(`${pre}explicação: ${d.explicacao}`);
      d.notas.forEach((nota) => out.push(`${pre}nota: ${nota}`));
      if (d.sugestao) out.push(`${pre}sugestão: ${d.sugestao}`);
      if (d.severidade === 'erro') out.push(`${pre}saiba mais: gandr explicar ${d.codigo}`);
    }
    return out.join('\n');
  });
  return blocos.join('\n\n');
}
