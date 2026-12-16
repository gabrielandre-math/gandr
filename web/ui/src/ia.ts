// Ajuda da IA: explicar este erro, explicar este trecho e dar uma dica sem a
// resposta. O núcleo (gandr_cli::ia) monta o pedido HTTP e lê a resposta;
// aqui só se envia. No app, quem envia é o Rust, que guarda a chave no cofre
// do sistema; no navegador, é o fetch, e a chave fica só na memória desta aba.
//
// No modo prova nada disto é montado: os botões somem e o app recusa o envio
// antes de abrir conexão.

import { invoke } from '@tauri-apps/api/core';
import { NATIVO } from './nativo';
import { definir, ler, type ContasIa, type NivelIa, type ProvedorIa, type RespostaIa } from './estado';

type ChamarNucleo = (op: string, ...args: unknown[]) => Promise<any>;
let nucleo: ChamarNucleo | null = null;

/** O controle passa o trabalhador auxiliar (o núcleo em wasm ou o nativo). */
export function configurarIa(chamar: ChamarNucleo) {
  nucleo = chamar;
  void carregarProvedores();
  if (NATIVO) {
    invoke<boolean>('ia_prova_estado')
      .then((ligado) => ligado && definir({ iaProva: true, iaResposta: null }))
      .catch(() => {});
  }
}

async function carregarProvedores() {
  if (!nucleo) return;
  try {
    const r = await nucleo('iaProvedores');
    // a conta do plano precisa do app: a página não recebe a volta da entrada
    const lista = (r.provedores as ProvedorIa[]).filter((p) => NATIVO || !p.conta);
    definir({ iaProvedores: lista });
    if (NATIVO) {
      for (const p of lista) if (p.chave || p.id === 'compativel') void lerFinalDaChave(p.id);
      void lerContaChatGpt();
    }
  } catch {
    /* sem núcleo, sem lista: a parte da IA em Preferências fica vazia */
  }
}

export const NIVEIS_IA: { valor: NivelIa; rotulo: string; nota: string }[] = [
  { valor: 'pistas', rotulo: 'Pistas', nota: 'Só perguntas e pistas, sem código.' },
  { valor: 'medio', rotulo: 'Médio', nota: 'A explicação e o caminho, com uma linha de código no máximo.' },
  { valor: 'completo', rotulo: 'Completo', nota: 'A explicação inteira, com o trecho corrigido quando ajudar.' },
];

/** O provedor escolhido em Preferências. */
export function provedorAtual(): ProvedorIa | undefined {
  const { iaProvedores, preferencias } = ler();
  return iaProvedores.find((p) => p.id === preferencias.iaProvedor);
}

/** A ajuda pode aparecer: ligada, sem modo prova, permitida no exercício e com um provedor conhecido. */
export function iaDisponivel(s = ler()) {
  return s.preferencias.iaLigada && !s.iaProva && s.exercicio?.ia !== 'nada' && s.iaProvedores.some((p) => p.id === s.preferencias.iaProvedor);
}

const ORDEM_DOS_NIVEIS: NivelIa[] = ['pistas', 'medio', 'completo'];

/** O nível que vale agora: o do aluno, limitado ao que o professor deixou no exercício aberto. */
export function nivelIa(s = ler()): NivelIa {
  const teto = s.exercicio?.ia;
  const meu = s.preferencias.iaNivel;
  if (!teto || teto === 'nada') return meu;
  return ORDEM_DOS_NIVEIS.indexOf(meu) > ORDEM_DOS_NIVEIS.indexOf(teto) ? teto : meu;
}

// ===== chave =====================================================================================

/** Chaves do navegador: só nesta aba, só na memória. */
const chavesDaAba = new Map<string, string>();

async function lerFinalDaChave(provedor: string) {
  try {
    const final = await invoke<string | null>('ia_chave', { provedor });
    definir({ iaFinais: { ...ler().iaFinais, [provedor]: final } });
  } catch {
    definir({ iaFinais: { ...ler().iaFinais, [provedor]: null } });
  }
}

export async function guardarChave(provedor: string, chave: string): Promise<string | null> {
  const limpa = chave.trim();
  if (!limpa) return 'Cole a chave.';
  if (/\s/.test(limpa)) return 'Essa chave não parece certa: ela não tem espaços.';
  try {
    const final = NATIVO ? await invoke<string>('ia_chave_gravar', { provedor, chave: limpa }) : limpa.slice(-4);
    if (!NATIVO) chavesDaAba.set(provedor, limpa);
    definir({ iaFinais: { ...ler().iaFinais, [provedor]: final } });
    return null;
  } catch (e) {
    return `Não consegui guardar a chave: ${String(e)}`;
  }
}

export async function apagarChave(provedor: string) {
  if (NATIVO) await invoke('ia_chave_apagar', { provedor }).catch(() => {});
  chavesDaAba.delete(provedor);
  definir({ iaFinais: { ...ler().iaFinais, [provedor]: null } });
}

// ===== contas dos planos (só no app) =============================================================

function contas(mudar: Partial<ContasIa>) {
  definir({ iaContas: { ...ler().iaContas, ...mudar } });
}

async function lerContaChatGpt() {
  try {
    contas({ chatgpt: JSON.parse(await invoke<string>('ia_chatgpt_estado')) });
  } catch {
    contas({ chatgpt: null });
  }
}

const RESULTADOS_DA_ENTRADA: Record<string, string> = {
  'sem-plano': 'A conta entrou, mas o uso do plano não foi liberado para o gandr. Entre de novo e aceite o uso do plano.',
  recusado: 'A entrada foi recusada no navegador.',
  cancelado: '',
  expirado: 'A entrada passou do tempo. Tente de novo.',
  'outra-conta': 'O navegador entrou com outra conta. Use Entrar com outra conta.',
  incompleto: 'A entrada não terminou. Tente de novo.',
  erro: 'A entrada não deu certo. Tente de novo.',
};

/** Entra com a conta do ChatGPT pelo navegador do sistema. */
export async function entrarChatGpt(outra = false) {
  if (!NATIVO || ler().iaProva) return;
  contas({ entrando: true, nota: '' });
  try {
    const r = JSON.parse(await invoke<string>('ia_chatgpt_entrar', { outra }));
    const nota = r.erro ? r.erro.mensagem : r.resultado === 'ok' ? '' : (RESULTADOS_DA_ENTRADA[r.resultado] ?? RESULTADOS_DA_ENTRADA.erro);
    contas({ entrando: false, nota });
  } catch (e) {
    contas({ entrando: false, nota: String(e) });
  }
  await lerContaChatGpt();
}

export function cancelarEntrada() {
  if (NATIVO) void invoke('ia_chatgpt_cancelar').catch(() => {});
}

export async function sairChatGpt() {
  if (!NATIVO) return;
  try {
    await invoke('ia_chatgpt_sair');
    contas({ nota: '' });
  } catch (e) {
    contas({ nota: String(e) });
  }
  definir({ iaModelos: { provedor: '', lista: [], erro: '', buscando: false } });
  await lerContaChatGpt();
}

export function abrirUsoDoChatGpt() {
  if (NATIVO) void invoke('ia_chatgpt_uso').catch(() => {});
}

/** Pergunta ao Claude Code deste computador como ele entrou. */
export async function conferirClaudeCode() {
  if (!NATIVO || ler().iaProva) return;
  contas({ claude: null });
  try {
    const r = JSON.parse(await invoke<string>('ia_claude_code_estado'));
    contas({ claude: r.erro ? { instalado: false, pronto: false, nota: r.erro.mensagem } : r });
  } catch (e) {
    contas({ claude: { instalado: false, pronto: false, nota: String(e) } });
  }
}

// ===== modo prova ================================================================================

/** Liga o modo prova: some a ajuda e, no app, o Rust passa a recusar o envio. */
export function ligarModoProva(exercicio: string) {
  definir({ iaProva: true, iaResposta: null });
  if (NATIVO) void invoke('ia_prova', { exercicio }).catch(() => {});
}

// ===== envio =====================================================================================

interface Requisicao {
  metodo: string;
  url: string;
  cabecalhos: [string, string][];
  corpo: string;
  chave: { cabecalho: string; prefixo: string } | null;
  destino: string;
  local: boolean;
}

interface ErroIa {
  erro?: { codigo: string; mensagem: string };
}

/** O fetch do navegador, com o tempo de espera e os erros de conexão do núcleo. */
async function enviarPeloNavegador(r: Requisicao, provedor: string, endereco: string): Promise<{ status: number; corpo: string }> {
  const cabecalhos: Record<string, string> = Object.fromEntries(r.cabecalhos);
  if (r.chave) {
    const chave = chavesDaAba.get(provedor);
    if (chave) cabecalhos[r.chave.cabecalho] = r.chave.prefixo + chave;
    else if (provedor !== 'compativel') {
      const nome = ler().iaProvedores.find((p) => p.id === provedor)?.nome || provedor;
      throw { erro: { codigo: 'sem_chave', mensagem: `Guarde a chave do ${nome} em Preferências, na parte Ajuda da IA.` } };
    }
  }
  // A Anthropic só aceita chamadas da página com este aviso explícito.
  if (provedor === 'anthropic') cabecalhos['anthropic-dangerous-direct-browser-access'] = 'true';
  const parar = new AbortController();
  const limite = setTimeout(() => parar.abort(), r.local ? 300_000 : 120_000);
  try {
    const resposta = await fetch(r.url, { method: r.metodo, headers: cabecalhos, body: r.metodo === 'GET' ? undefined : r.corpo, signal: parar.signal });
    return { status: resposta.status, corpo: await resposta.text() };
  } catch (e) {
    const demorou = (e as Error).name === 'AbortError';
    throw await nucleo!('iaSemConexao', provedor, endereco, demorou);
  } finally {
    clearTimeout(limite);
  }
}

let seq = 0;

function pedidoBase(tipo: RespostaIa['tipo'], extra: Record<string, unknown>) {
  const p = ler().preferencias;
  return { tipo, nivel: nivelIa(), provedor: p.iaProvedor, endereco: p.iaEndereco, modelo: p.iaModelo, insistir: false, ...extra };
}

/** Pede ao provedor e devolve o texto, ou lança `{erro}`. */
async function pedir(pedido: Record<string, any>): Promise<string> {
  if (ler().iaProva) throw { erro: { codigo: 'modo_prova', mensagem: 'A IA fica desligada no modo prova.' } };
  if (ler().exercicio?.ia === 'nada') throw { erro: { codigo: 'exercicio_sem_ia', mensagem: 'O professor desligou a ajuda da IA neste exercício.' } };
  if (NATIVO) {
    const r = JSON.parse(await invoke<string>('ia_pedir', { pedido: JSON.stringify(pedido) }));
    if (r.erro) throw r;
    return r.texto as string;
  }
  for (const insistir of [false, true]) {
    const req: Requisicao & ErroIa = await nucleo!('iaRequisicao', { ...pedido, insistir });
    if (req.erro) throw req;
    const { status, corpo } = await enviarPeloNavegador(req, pedido.provedor, pedido.endereco);
    const r = await nucleo!('iaResposta', pedido.provedor, pedido.nivel, corpo, status, insistir);
    if (r.erro) throw r;
    if (!r.insistir) return r.texto as string;
  }
  throw { erro: { codigo: 'resposta_vazia', mensagem: 'O modelo não respondeu em português. Tente outro modelo.' } };
}

/** O hospedeiro de um endereço (para o aviso de envio). */
function hospedeiro(url: string) {
  try {
    return new URL(url).hostname.replace(/^\[|\]$/g, '');
  } catch {
    return '';
  }
}

/**
 * Antes do primeiro envio a um provedor fora deste computador, a tela diz o
 * que sai e para onde. O aluno confirma uma vez por provedor e endereço.
 */
async function avisarDestino(confirmar: (titulo: string, texto: string, botao: string, perigo?: boolean) => Promise<boolean>) {
  const p = provedorAtual();
  if (!p) return false;
  const endereco = ler().preferencias.iaEndereco.trim() || p.endereco;
  const destino = p.id === 'claude-plano' ? 'api.anthropic.com' : hospedeiro(endereco);
  if (['127.0.0.1', 'localhost', '::1'].includes(destino)) return true;
  const marca = `${p.id} ${destino}`;
  if (ler().preferencias.iaAvisados.includes(marca)) return true;
  const sim = await confirmar(
    `Enviar para ${destino || p.nome}?`,
    `O arquivo aberto e o erro (ou o trecho, ou o enunciado do exercício) vão para ${destino || 'o endereço escolhido'}, do provedor ${p.nome}, ${p.conta ? 'pelo seu plano' : 'com a sua chave'}. Nada mais sai do computador. Com o Ollama, tudo fica nesta máquina.`,
    'Enviar',
    false,
  );
  if (sim) mudarAvisados([...ler().preferencias.iaAvisados, marca]);
  return sim;
}

let mudarAvisados: (lista: string[]) => void = () => {};
let confirmarComTela: (titulo: string, texto: string, botao: string, perigo?: boolean) => Promise<boolean> = async () => false;

/** O controle passa como guardar as preferências e como pedir confirmação. */
export function ligarTelaDaIa(o: { mudarAvisados: (lista: string[]) => void; confirmar: typeof confirmarComTela }) {
  mudarAvisados = o.mudarAvisados;
  confirmarComTela = o.confirmar;
}

/**
 * Faz um dos três pedidos e mostra a resposta no painel `lugar`. `contexto`
 * leva o código, o erro, o trecho ou o enunciado.
 */
export async function pedirAjuda(tipo: RespostaIa['tipo'], titulo: string, lugar: RespostaIa['lugar'], contexto: Record<string, unknown>) {
  if (!iaDisponivel()) return;
  const p = provedorAtual()!;
  const pref = ler().preferencias;
  if (!pref.iaModelo.trim()) {
    definir({ iaResposta: { tipo, titulo, lugar, estado: 'erro', texto: 'Escolha o modelo em Preferências, na parte Ajuda da IA.', origem: p.nome, nivel: nivelIa(), id: ++seq } });
    return;
  }
  if (!(await avisarDestino(confirmarComTela))) return;
  const id = ++seq;
  const origem = `${p.nome}, ${pref.iaModelo.trim()}`;
  definir({ iaResposta: { tipo, titulo, lugar, estado: 'pensando', texto: '', origem, nivel: nivelIa(), id } });
  try {
    const texto = await pedir(pedidoBase(tipo, contexto));
    if (ler().iaResposta?.id === id) definir({ iaResposta: { ...ler().iaResposta!, estado: 'pronto', texto } });
  } catch (e) {
    const msg = (e as ErroIa)?.erro?.mensagem || (e as Error)?.message || String(e);
    if (ler().iaResposta?.id === id) definir({ iaResposta: { ...ler().iaResposta!, estado: 'erro', texto: msg } });
  }
}

export function fecharResposta() {
  definir({ iaResposta: null });
}

/** Busca os modelos do provedor escolhido (Preferências). */
export async function buscarModelos() {
  const p = provedorAtual();
  if (!p || !nucleo || ler().iaProva) return;
  const endereco = ler().preferencias.iaEndereco;
  definir({ iaModelos: { provedor: p.id, lista: [], erro: '', buscando: true } });
  try {
    let r: { modelos?: string[]; sugerido?: string | null } & ErroIa;
    if (NATIVO) r = JSON.parse(await invoke<string>('ia_modelos', { provedor: p.id, endereco }));
    else {
      const req: Requisicao & ErroIa = await nucleo('iaModelosRequisicao', p.id, endereco);
      if (req.erro) throw req;
      const { status, corpo } = await enviarPeloNavegador(req, p.id, endereco);
      r = await nucleo('iaModelosResposta', p.id, corpo, status);
    }
    if (r.erro) throw r;
    const lista = r.modelos || [];
    definir({ iaModelos: { provedor: p.id, lista, erro: lista.length ? '' : 'O provedor não listou nenhum modelo de conversa.', buscando: false } });
    return r.sugerido || null;
  } catch (e) {
    const msg = (e as ErroIa)?.erro?.mensagem || (e as Error)?.message || String(e);
    definir({ iaModelos: { provedor: p.id, lista: [], erro: msg, buscando: false } });
    return null;
  }
}
