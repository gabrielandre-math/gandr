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
}

interface ApiDoNucleo {
  [op: string]: (...args: any[]) => Promise<any>;
}

interface Chamadas {
  criarApi(transporte: (c: Chamada) => Promise<string>): ApiDoNucleo;
  resultadoDoTeste(t: any, i: number, r: any): any;
  SEMENTE_DOS_TESTES: number;
}

const chamadas = (): Chamadas => (window as unknown as { GandrChamadas: Chamadas }).GandrChamadas;

// Um ouvinte só para os pedidos de linha do `leia`, repassados ao canal certo.
const aoPedir = new Map<string, (m: { saida: string }) => void>();
let ouvindo: Promise<unknown> | null = null;
function ouvirPedidos() {
  ouvindo ??= listen<{ canal: string; saida: string }>('gandr-pedir-entrada', (e) => {
    aoPedir.get(e.payload.canal)?.({ saida: e.payload.saida });
  });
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
      return this.api.executarInterativo(projeto, entrada, limite, { ...opcoes, pedirLinha: opcoes.modo === 'bloquear' });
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

export const abrirPasta = () => invoke<PastaAberta | null>('abrir_pasta');

/** O que o sistema mandou abrir (caminhos passados ao app ou "Abrir com"). */
export type Inicial =
  | { tipo: 'arquivo'; nome: string; texto: string }
  | { tipo: 'pasta'; pasta: PastaAberta }
  | { tipo: 'erro'; caminho: string; mensagem: string };
export const arquivosIniciais = () => invoke<Inicial[]>('arquivos_iniciais');
/** Avisa quando o sistema manda abrir mais arquivos com o app já aberto (macOS). */
export const aoAbrirDoSistema = (f: () => void) => listen('gandr-abrir', () => f());
export const lerPasta = (raiz: string) => invoke<PastaAberta>('ler_pasta', { raiz });
export const gravarPasta = (
  raiz: string,
  gravar: { caminho: string; texto: string; anterior: string | null }[],
  remover: { caminho: string; anterior: string }[],
) => invoke<Gravacao>('gravar_pasta', { raiz, gravar, remover });
