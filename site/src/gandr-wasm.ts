// O próprio Gandr, compilado para WebAssembly (crate gandr_web, o mesmo do
// editor web), chamado pelo editor do topo do site.
//
// Protocolo do .wasm (crates/gandr_web/src/abi.rs): cada texto vai copiado
// para a memória dele com alocar(n) e volta como [4 bytes de tamanho][UTF-8].

export interface Diagnostico {
  codigo: string;
  severidade: string;
  mensagem: string;
  linha: number | null;
  coluna: number | null;
  fim: { linha: number; coluna: number } | null;
  explicacao: string | null;
  sugestao: string | null;
  notas: string[];
  rotulos: { linha: number; coluna: number; fim: { linha: number; coluna: number }; mensagem: string | null; principal: boolean }[];
}

export interface Execucao {
  saida: string;
  compilou: boolean;
  erro: { codigo: string; mensagem: string; linha: number | null; coluna: number | null } | null;
  diagnosticos: Diagnostico[];
}

export interface NoUml {
  id: string;
  forma: string;
  nome: string;
  secoes: { texto: string }[][];
}
export interface DiagramaUml {
  compilou: boolean;
  erro: string | null;
  diagrama?: { nos: NoUml[]; ligacoes: { tipo: string; de: string; para: string }[] };
}

export type Pedido = { op: 'executar' | 'classes'; codigo: string };

interface Exportacoes {
  memory: WebAssembly.Memory;
  alocar(n: number): number;
  liberar(p: number, n: number): void;
  definir_relogio(ms: number): void;
  definir_semente(s: number): void;
  executar(c: number, cn: number, e: number, en: number, limite: number): number;
  uml_gerar(p: number, pn: number, t: number, tn: number, f: number, fn: number, e: number, en: number): number;
}

const codificador = new TextEncoder();
const decodificador = new TextDecoder();

export async function compilarModulo(url: string): Promise<WebAssembly.Module> {
  const resposta = await fetch(url);
  if (!resposta.ok) throw new Error(`não consegui baixar o gandr.wasm (${resposta.status})`);
  return WebAssembly.compile(await resposta.arrayBuffer());
}

/** Roda um pedido numa instância nova (um programa com problema não estraga o próximo). */
export function atender(modulo: WebAssembly.Module, pedido: Pedido): unknown {
  const relogio = () => performance.now();
  const ex = new WebAssembly.Instance(modulo, {
    gandr: { pedir_linha: () => -1, transmitir: () => {}, agora_ms: relogio },
  }).exports as unknown as Exportacoes;

  const passar = (texto: string): [number, number] => {
    const bytes = codificador.encode(texto);
    const p = ex.alocar(bytes.length);
    new Uint8Array(ex.memory.buffer, p, bytes.length).set(bytes);
    return [p, bytes.length];
  };
  const receber = (r: number): unknown => {
    const n = new DataView(ex.memory.buffer).getUint32(r, true);
    const texto = decodificador.decode(new Uint8Array(ex.memory.buffer, r + 4, n).slice());
    ex.liberar(r, 4 + n);
    return JSON.parse(texto);
  };

  if (pedido.op === 'executar') {
    ex.definir_relogio(Date.now());
    ex.definir_semente(Math.floor(Math.random() * 2 ** 52));
    const [c, cn] = passar(pedido.codigo);
    const [e, en] = passar('');
    return receber(ex.executar(c, cn, e, en, 0));
  }
  const projeto = JSON.stringify({ principal: 'conta.gandr', arquivos: { 'conta.gandr': pedido.codigo } });
  const [p, pn] = passar(projeto);
  const [t, tn] = passar('classes');
  const [f, fn] = passar('');
  const [e, en] = passar('');
  const r = receber(ex.uml_gerar(p, pn, t, tn, f, fn, e, en)) as { diagrama?: unknown };
  // o modelo do diagrama vem como texto JSON dentro da resposta
  if (typeof r.diagrama === 'string') r.diagrama = JSON.parse(r.diagrama);
  return r;
}
