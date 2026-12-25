// Transporte do app de computador (desktop/src-tauri): em vez do gandr.wasm
// num Web Worker, cada trabalhador fala com um canal do núcleo nativo. As
// operações são as mesmas do navegador (chamadas.js), montadas pela mesma
// tabela; só muda quem leva a chamada.

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

/** O editor está rodando dentro do app de computador? */
export const NATIVO = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

interface Chamada {
  nome: string;
  textos: string[];
  numeros: number[];
  semente: number | null;
  perguntar: boolean;
  transmitir?: boolean;
}

/** Recebe um pedaço da saída em fluxo: 0 texto, 1 eco de entrada, 2 figura (JSON). */
export type AoPedaco = (tipo: number, texto: string) => void;

interface ApiDoNucleo {
  [op: string]: (...args: any[]) => Promise<any>;
}

interface Chamadas {
  criarApi(transporte: (c: Chamada) => Promise<string>): ApiDoNucleo;
  resultadoDoTeste(t: any, i: number, r: any): any;
  SEMENTE_DOS_TESTES: number;
}

const chamadas = (): Chamadas => (window as unknown as { GandrChamadas: Chamadas }).GandrChamadas;

// Um ouvinte só para os pedidos de linha do `leia` e outro para a saída em
// fluxo, repassados ao canal certo.
const aoPedir = new Map<string, (m: { saida: string }) => void>();
interface Fluxo {
  aoPedaco: AoPedaco;
  recebidos: number;
  esperados: number | null;
  terminou: () => void;
}
const fluxos = new Map<string, Fluxo>();
let ouvindo: Promise<unknown> | null = null;
function ouvirPedidos() {
  ouvindo ??= Promise.all([
    listen<{ canal: string; saida: string }>('gandr-pedir-entrada', (e) => {
      aoPedir.get(e.payload.canal)?.({ saida: e.payload.saida });
    }),
    listen<{ canal: string; tipo: number; texto: string }>('gandr-saida', (e) => {
      const f = fluxos.get(e.payload.canal);
      if (!f) return;
      f.recebidos++;
      f.aoPedaco(e.payload.tipo, e.payload.texto);
      if (f.esperados !== null && f.recebidos >= f.esperados) f.terminou();
    }),
  ]);
  return ouvindo;
}

/** O núcleo nativo visto como um trabalhador do editor. */
export class CanalNativo {
  private api: ApiDoNucleo;

  constructor(
    private canal: string,
    aoPedirEntrada: (m: { saida: string }) => void,
  ) {
    this.api = chamadas().criarApi((c) =>
      invoke<string>('gandr_chamar', {
        canal,
        nome: c.nome,
        textos: c.textos,
        numeros: c.numeros,
        semente: c.semente,
        perguntar: c.perguntar,
        transmitir: !!c.transmitir,
      }),
    );
    aoPedir.set(canal, aoPedirEntrada);
  }

  async carregar(): Promise<{ ok: boolean; versao?: string; erro?: string }> {
    try {
      await ouvirPedidos();
      return { ok: true, versao: await this.api.versao() };
    } catch (e) {
      return { ok: false, erro: String((e as Error)?.message || e) };
    }
  }

  chamar(op: string, args: unknown[]): Promise<any> {
    if (op === 'testar') {
      const [codigo, testes, limite] = args as [string, any[], number];
      const C = chamadas();
      return Promise.all(
        (testes || []).map(async (t, i) =>
          C.resultadoDoTeste(t, i, await this.api.executar(codigo, t.entrada || '', limite || 0, C.SEMENTE_DOS_TESTES)),
        ),
      );
    }
    if (op === 'executarInterativo') {
      // o canal espera cada resposta (como o trabalhador com SharedArrayBuffer)
      const [projeto, entrada, limite, opcoes = {}] = args as [unknown, string, number, any];
      const aoPedaco: AoPedaco | undefined = opcoes.aoPedaco;
      const pedido = { ...opcoes, aoPedaco: undefined, transmitir: !!aoPedaco, pedirLinha: opcoes.modo === 'bloquear' };
      if (!aoPedaco) return this.api.executarInterativo(projeto, entrada, limite, pedido);
      // a resposta diz quantos pedaços saíram; espera todos chegarem (os
      // eventos e a resposta andam por caminhos diferentes)
      const canal = this.canal;
      let terminou = () => {};
      const todos = new Promise<void>((r) => (terminou = r));
      const fluxo: Fluxo = { aoPedaco, recebidos: 0, esperados: null, terminou };
      fluxos.set(canal, fluxo);
      return this.api.executarInterativo(projeto, entrada, limite, pedido).then(
        async (r: any) => {
          fluxo.esperados = Number(r?.pedacos) || 0;
          if (fluxo.recebidos >= fluxo.esperados) terminou();
          await Promise.race([todos, new Promise((ok) => setTimeout(ok, 5000))]);
          if (fluxos.get(canal) === fluxo) fluxos.delete(canal);
          return r;
        },
        (e: unknown) => {
          if (fluxos.get(canal) === fluxo) fluxos.delete(canal);
          throw e;
        },
      );
    }
    const f = this.api[op];
    if (typeof f !== 'function') return Promise.reject(new Error(`operação desconhecida: ${op}`));
    return f(...args);
  }

  responderEntrada(linha: string | null) {
    invoke('gandr_responder_entrada', { canal: this.canal, linha }).catch(() => {});
  }

  parar() {
    invoke('gandr_parar', { canal: this.canal }).catch(() => {});
  }
}

// ----- arquivos e pastas do computador ---------------------------------------------------------

export interface PastaAberta {
  raiz: string;
  nome: string;
  arquivos: { caminho: string; texto: string }[];
  ignorados: number;
}

export interface Gravacao {
  gravados: string[];
  removidos: string[];
  conflitos: string[];
  erros: string[];
}

/** Salva onde o aluno escolher; devolve o caminho, ou null se cancelou. */
export async function salvarComo(nome: string, conteudo: BlobPart): Promise<string | null> {
  const bytes = new Uint8Array(await new Blob([conteudo]).arrayBuffer());
  return invoke<string | null>('salvar_como', { nome, conteudo: Array.from(bytes) });
}

/** Salva um texto grande, em partes, onde o aluno escolher (sem juntar tudo
 *  numa chamada só). Devolve o caminho, ou null se cancelou. */
export async function salvarPartes(nome: string, partes: string[]): Promise<string | null> {
  const caminho = await invoke<string | null>('escolher_destino_da_saida', { nome });
  if (!caminho) return null;
  for (const p of partes) for (let i = 0; i < p.length; i += 4 << 20) await invoke('gravar_saida', { texto: p.slice(i, i + (4 << 20)) });
  return caminho;
}

export const abrirPasta = () => invoke<PastaAberta | null>('abrir_pasta');

/** O que o sistema mandou abrir (caminhos passados ao app ou "Abrir com"). */
export type Inicial =
  | { tipo: 'arquivo'; nome: string; texto: string }
  | { tipo: 'pasta'; pasta: PastaAberta }
  | { tipo: 'link'; fragmento: string; assistir: boolean }
  | { tipo: 'erro'; caminho: string; mensagem: string };
export const arquivosIniciais = () => invoke<Inicial[]>('arquivos_iniciais');
/** Avisa quando o sistema manda abrir mais arquivos com o app já aberto (macOS). */
export const aoAbrirDoSistema = (f: () => void) => listen('gandr-abrir', () => f());
/** Um editor aberto no navegador quer usar as contas daqui. Sem código, a pergunta deixou de valer. */
export const aoPedirParaLigar = (f: (p: { pergunta: string; codigo: string; origem: string }) => void) =>
  listen<{ pergunta: string; codigo: string; origem: string }>('gandr-ligar-navegador', (e) => f(e.payload));
export const responderNavegador = (pergunta: string, permitir: boolean) => invoke<boolean>('navegador_responder', { pergunta, permitir });
export const quantosNavegadores = () => invoke<number>('navegador_quantos');
export const desligarNavegadores = () => invoke('navegador_desligar');
/** O login do ChatGPT mudou por fora desta janela (pelo editor no navegador). */
export const aoMudarContas = (f: () => void) => listen('gandr-contas', () => f());
export const lerPasta = (raiz: string) => invoke<PastaAberta>('ler_pasta', { raiz });
export const gravarPasta = (
  raiz: string,
  gravar: { caminho: string; texto: string; anterior: string | null }[],
  remover: { caminho: string; anterior: string }[],
) => invoke<Gravacao>('gravar_pasta', { raiz, gravar, remover });
