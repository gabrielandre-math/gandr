// Ajuda da IA: explicar este erro, explicar este trecho e dar uma dica sem a
// resposta. O núcleo (gandr_cli::ia) monta o pedido HTTP e lê a resposta;
// aqui só se envia. No app, quem envia é o Rust, que guarda a chave no cofre
// do sistema; no navegador, é o fetch, e a chave fica só na memória desta aba.
// As contas dos planos passam sempre pelo app: no navegador, pela ponte.ts.
//
// No modo prova nada disto é montado: os botões somem e o app recusa o envio
// antes de abrir conexão.

import { invoke } from '@tauri-apps/api/core';
import { NATIVO, aoMudarContas } from './nativo';
import { desligarPonte, ligarPonte, pedirAoGandr, ponteLigada, religarPonte, temPermissao } from './ponte';
import { definir, ler, type ContasIa, type NivelIa, type Preferencias, type ProvedorIa, type RespostaIa } from './estado';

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
    void aoMudarContas(() => void lerContaChatGpt());
  } else void religarPonte().then((sim) => (sim ? lerContas() : undefined));
}

/** As contas dos planos podem ser usadas daqui: no app, ou no navegador ligado ao app. */
export const temContas = () => NATIVO || ponteLigada();

/** Um comando do app: direto, ou pela ponte quando o editor está no navegador. */
async function noGandr(comando: string, metodo: 'GET' | 'POST', caminho: string, corpo: Record<string, unknown> = {}, sinal?: AbortSignal): Promise<any> {
  if (NATIVO) return JSON.parse(await invoke<string>(comando, corpo));
  const r = await pedirAoGandr<any>(metodo, caminho, corpo, sinal);
  if (r.erro) throw r;
  return r;
}
const dizer = (e: unknown) => (e as ErroIa)?.erro?.mensagem || (e as Error)?.message || String(e);

async function lerContas() {
  await carregarProvedores();
  await Promise.all([lerContaChatGpt(), conferirClaudeCode()]);
}

/** Liga este navegador ao Gandr aberto no computador e lê as contas de lá. */
export async function conectarAoGandr() {
  if (await ligarPonte()) await lerContas();
}

export async function desconectarDoGandr() {
  await desligarPonte();
  contas({ chatgpt: null, claude: null, entrando: false, nota: '' });
  await carregarProvedores();
}

async function carregarProvedores() {
  if (!nucleo) return;
  try {
    const r = await nucleo('iaProvedores');
    // a conta do plano precisa do app: a página não recebe a volta do login
    const lista = (r.provedores as ProvedorIa[]).filter((p) => NATIVO || !p.conta || temPermissao());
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
  { valor: 'medio', rotulo: 'Médio', nota: 'Explicação do problema, com no máximo uma linha de código.' },
  { valor: 'completo', rotulo: 'Completo', nota: 'Explicação completa, com o código corrigido quando for preciso.' },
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
  if (/\s/.test(limpa)) return 'A chave não pode ter espaços.';
  try {
    const final = NATIVO ? await invoke<string>('ia_chave_gravar', { provedor, chave: limpa }) : limpa.slice(-4);
    if (!NATIVO) chavesDaAba.set(provedor, limpa);
    definir({ iaFinais: { ...ler().iaFinais, [provedor]: final } });
    return null;
  } catch (e) {
    return `Não foi possível guardar a chave: ${String(e)}`;
  }
}

export async function apagarChave(provedor: string) {
  if (NATIVO) await invoke('ia_chave_apagar', { provedor }).catch(() => {});
  chavesDaAba.delete(provedor);
  definir({ iaFinais: { ...ler().iaFinais, [provedor]: null } });
}

// ===== contas dos planos (no app, ou por ele) =============================================================

function contas(mudar: Partial<ContasIa>) {
  definir({ iaContas: { ...ler().iaContas, ...mudar } });
}

async function lerContaChatGpt() {
  try {
    contas({ chatgpt: await noGandr('ia_chatgpt_estado', 'GET', '/chatgpt') });
  } catch {
    contas({ chatgpt: null });
  }
}

const RESULTADOS_DA_ENTRADA: Record<string, string> = {
  'sem-plano': 'O login funcionou, mas o uso do plano não foi autorizado. Entre de novo e aceite o uso do plano.',
  recusado: 'O login foi recusado no navegador.',
  cancelado: '',
  expirado: 'O login demorou demais. Tente de novo.',
  'outra-conta': 'O login foi feito com outra conta. Clique em "Entrar com outra conta".',
  incompleto: 'O login não foi concluído. Tente de novo.',
  erro: 'O login não funcionou. Tente de novo.',
};

/** Entra com a conta do ChatGPT pelo navegador do sistema. */
export async function entrarChatGpt(outra = false) {
  if (!temContas() || ler().iaProva) return;
  contas({ entrando: true, nota: '' });
  try {
    const r = await noGandr('ia_chatgpt_entrar', 'POST', '/chatgpt/entrar', { outra });
    const nota = r.erro ? r.erro.mensagem : r.resultado === 'ok' ? '' : (RESULTADOS_DA_ENTRADA[r.resultado] ?? RESULTADOS_DA_ENTRADA.erro);
    contas({ entrando: false, nota });
  } catch (e) {
    contas({ entrando: false, nota: dizer(e) });
  }
  await lerContaChatGpt();
}

export function cancelarEntrada() {
  if (NATIVO) void invoke('ia_chatgpt_cancelar').catch(() => {});
  else void pedirAoGandr('POST', '/chatgpt/cancelar').catch(() => {});
}

export async function sairChatGpt() {
  if (!temContas()) return;
  try {
    if (NATIVO) await invoke('ia_chatgpt_sair');
    else await noGandr('', 'POST', '/chatgpt/sair');
    contas({ nota: '' });
  } catch (e) {
    contas({ nota: dizer(e) });
  }
  definir({ iaModelos: { provedor: '', lista: [], sugerido: '', erro: '', buscando: false } });
  await lerContaChatGpt();
}

export function abrirUsoDoChatGpt() {
  if (NATIVO) void invoke('ia_chatgpt_uso').catch(() => {});
  else window.open('https://chatgpt.com/settings/usage', '_blank', 'noopener');
}

/** Pergunta ao Claude Code deste computador como ele entrou. */
export async function conferirClaudeCode() {
  if (!temContas() || ler().iaProva) return;
  contas({ claude: null });
  try {
    const r = await noGandr('ia_claude_code_estado', 'GET', '/claude');
    contas({ claude: r.erro ? { instalado: false, pronto: false, nota: r.erro.mensagem } : r });
  } catch (e) {
    contas({ claude: { instalado: false, pronto: false, nota: dizer(e) } });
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

/** Quem pediu desistiu de esperar. */
const CANCELADO: ErroIa = { erro: { codigo: 'cancelado', mensagem: '' } };

/** O fetch do navegador, com o tempo de espera e os erros de conexão do núcleo. */
async function enviarPeloNavegador(r: Requisicao, provedor: string, endereco: string, sinal?: AbortSignal): Promise<{ status: number; corpo: string }> {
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
  const desistir = () => parar.abort();
  sinal?.addEventListener('abort', desistir);
  try {
    const resposta = await fetch(r.url, { method: r.metodo, headers: cabecalhos, body: r.metodo === 'GET' ? undefined : r.corpo, signal: parar.signal });
    return { status: resposta.status, corpo: await resposta.text() };
  } catch (e) {
    if (sinal?.aborted) throw CANCELADO;
    const demorou = (e as Error).name === 'AbortError';
    throw await nucleo!('iaSemConexao', provedor, endereco, demorou);
  } finally {
    clearTimeout(limite);
    sinal?.removeEventListener('abort', desistir);
  }
}

let seq = 0;

function pedidoBase(tipo: string, extra: Record<string, unknown>) {
  const p = ler().preferencias;
  return { tipo, nivel: nivelIa(), provedor: p.iaProvedor, endereco: p.iaEndereco, modelo: p.iaModelo, esforco: esforcoAtual(), insistir: false, ...extra };
}

/** Pede ao provedor e devolve o texto, ou lança `{erro}`. */
async function pedir(pedido: Record<string, any>, sinal?: AbortSignal): Promise<string> {
  if (ler().iaProva) throw { erro: { codigo: 'modo_prova', mensagem: 'A IA fica desligada no modo prova.' } };
  if (ler().exercicio?.ia === 'nada') throw { erro: { codigo: 'exercicio_sem_ia', mensagem: 'O professor desligou a ajuda da IA neste exercício.' } };
  if (!NATIVO && contaDePlano(ler())) {
    try {
      return (await noGandr('', 'POST', '/pedir', pedido, sinal)).texto as string;
    } catch (e) {
      throw sinal?.aborted ? CANCELADO : e;
    }
  }
  if (NATIVO) {
    // o app não interrompe o que já saiu: quem desiste só deixa de esperar
    const desistiu = new Promise<never>((_, nao) => sinal?.addEventListener('abort', () => nao(CANCELADO)));
    const r = JSON.parse(await Promise.race([invoke<string>('ia_pedir', { pedido: JSON.stringify(pedido) }), desistiu]));
    if (r.erro) throw r;
    return r.texto as string;
  }
  for (const insistir of [false, true]) {
    const req: Requisicao & ErroIa = await nucleo!('iaRequisicao', { ...pedido, insistir });
    if (req.erro) throw req;
    const { status, corpo } = await enviarPeloNavegador(req, pedido.provedor, pedido.endereco, sinal);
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
    `O arquivo aberto e o que você pediu para explicar (erro, trecho, enunciado do exercício ou valores do passo) serão enviados para ${destino || 'o endereço escolhido'}, do provedor ${p.nome}, ${p.conta ? 'pelo seu plano' : 'com a sua chave'}. Nada além disso é enviado. Se preferir não enviar nada, use o Ollama, que roda no seu computador.`,
    'Enviar',
    false,
  );
  if (sim) mudarAvisados([...ler().preferencias.iaAvisados, marca]);
  return sim;
}

let mudarAvisados: (lista: string[]) => void = () => {};
let confirmarComTela: (titulo: string, texto: string, botao: string, perigo?: boolean) => Promise<boolean> = async () => false;

/** O controle passa como guardar as preferências e como pedir confirmação. */
export function ligarTelaDaIa(o: { mudarAvisados: (lista: string[]) => void; confirmar: typeof confirmarComTela; mudarPreferencias?: (m: Partial<Preferencias>) => void }) {
  mudarAvisados = o.mudarAvisados;
  confirmarComTela = o.confirmar;
  if (o.mudarPreferencias) guardarPreferencias = o.mudarPreferencias;
}

/** O último pedido, para pedir de novo depois de trocar o modelo ou o esforço. */
let ultimo: { tipo: RespostaIa['tipo']; titulo: string; lugar: RespostaIa['lugar']; contexto: Record<string, unknown> } | null = null;

/**
 * Faz um dos três pedidos e mostra a resposta no painel `lugar`. `contexto`
 * leva o código, o erro, o trecho ou o enunciado.
 */
export async function pedirAjuda(tipo: RespostaIa['tipo'], titulo: string, lugar: RespostaIa['lugar'], contexto: Record<string, unknown>) {
  if (!iaDisponivel()) return;
  ultimo = { tipo, titulo, lugar, contexto };
  const p = provedorAtual()!;
  if (!ler().preferencias.iaModelo.trim()) {
    // sem modelo escolhido: o do provedor conectado, sem mandar a pessoa a Preferências
    definir({ iaResposta: { tipo, titulo, lugar, estado: 'pensando', texto: '', origem: p.nome, nivel: nivelIa(), id: ++seq } });
    if (!(await garantirModelo())) {
      const motivo = ler().iaModelos.erro;
      definir({
        iaResposta: {
          tipo, titulo, lugar, estado: 'erro', acao: 'preferencias', origem: p.nome, nivel: nivelIa(), id: ++seq,
          texto: motivo ? `Não foi possível carregar a lista de modelos do ${p.nome}: ${motivo}` : `O ${p.nome} não listou nenhum modelo. Escolha um em Preferências.`,
        },
      });
      return;
    }
  }
  const pref = ler().preferencias;
  if (!(await avisarDestino(confirmarComTela))) {
    if (ler().iaResposta?.estado === 'pensando') definir({ iaResposta: null });
    return;
  }
  const id = ++seq;
  const origem = `${p.nome}, ${pref.iaModelo.trim()}`;
  definir({ iaResposta: { tipo, titulo, lugar, estado: 'pensando', texto: '', origem, nivel: nivelIa(), id } });
  try {
    const texto = await pedir(pedidoBase(tipo, contexto));
    if (ler().iaResposta?.id === id) definir({ iaResposta: { ...ler().iaResposta!, estado: 'pronto', texto } });
  } catch (e) {
    const erro = (e as ErroIa)?.erro;
    const msg = erro?.mensagem || (e as Error)?.message || String(e);
    const acao = erro && /chave|modelo|conta|entrar|login|endereco|sem_provedor/.test(`${erro.codigo} ${msg}`.toLowerCase()) ? 'preferencias' as const : undefined;
    if (ler().iaResposta?.id === id) definir({ iaResposta: { ...ler().iaResposta!, estado: 'erro', texto: msg, acao } });
  }
}

/** Tem uma IA pronta para responder. O Ollama só conta depois de responder com um modelo. */
export function iaConectada(s = ler()) {
  return iaDisponivel(s) && provedorPronto(s) && (s.iaProvedores.find((p) => p.id === s.preferencias.iaProvedor)?.chave !== false || contaDePlano(s) || !!s.preferencias.iaModelo.trim());
}
const contaDePlano = (s: ReturnType<typeof ler>) => !!s.iaProvedores.find((p) => p.id === s.preferencias.iaProvedor)?.conta;

/**
 * Um pedido sobre a execução que a cena mostra. A resposta volta para quem
 * pediu, sem passar pelos painéis do editor. Lança `{erro}`; quem desiste, ou
 * não aceita o destino, recebe o código `cancelado`.
 */
export async function perguntarDaExecucao(tipo: 'passo' | 'marcos', contexto: Record<string, unknown>, sinal: AbortSignal): Promise<{ texto: string; origem: string; nivel: NivelIa }> {
  const p = provedorAtual();
  if (!iaDisponivel() || !p) throw { erro: { codigo: 'sem_provedor', mensagem: 'Conecte uma IA para pedir a explicação.' } };
  if (!navigator.onLine && !p.local) throw { erro: { codigo: 'sem_internet', mensagem: 'Você está sem internet. O pedido não foi enviado.' } };
  if (!(await garantirModelo())) {
    const motivo = ler().iaModelos.erro;
    throw { erro: { codigo: 'sem_modelo', mensagem: motivo ? `Não foi possível carregar a lista de modelos do ${p.nome}: ${motivo}` : `O ${p.nome} não listou nenhum modelo. Escolha um em Preferências.` } };
  }
  if (sinal.aborted || !(await avisarDestino(confirmarComTela)) || sinal.aborted) throw CANCELADO;
  const nivel = nivelIa();
  const texto = await pedir(pedidoBase(tipo, contexto), sinal);
  return { texto, origem: `${p.nome}, ${ler().preferencias.iaModelo.trim()}`, nivel };
}

/** Pede de novo o último pedido (depois de trocar o modelo ou o esforço no balão). */
export async function refazerPedido() {
  if (ultimo) await pedirAjuda(ultimo.tipo, ultimo.titulo, ultimo.lugar, ultimo.contexto);
}

export function fecharResposta() {
  definir({ iaResposta: null });
}

/** Abre Preferências já na parte Ajuda da IA. */
export function abrirPreferenciasDaIa() {
  definir({ dialogo: { tipo: 'preferencias', secao: 'secaoIa' } });
}

/** O provedor escolhido está pronto para listar modelos (chave guardada, conta conectada, endereço). */
export function provedorPronto(s = ler()) {
  const p = s.iaProvedores.find((x) => x.id === s.preferencias.iaProvedor);
  if (!p) return false;
  if (p.id === 'chatgpt') return !!s.iaContas.chatgpt?.conectado;
  if (p.id === 'claude-plano') return !!s.iaContas.claude?.pronto;
  if (p.id === 'compativel') return !!s.preferencias.iaEndereco.trim();
  if (p.chave) return !!s.iaFinais[p.id];
  return true;
}

/**
 * Garante um modelo escolhido: busca a lista do provedor e fica com o
 * sugerido (o mesmo que o núcleo marca como padrão). Devolve se há modelo.
 */
export async function garantirModelo(): Promise<boolean> {
  if (ler().preferencias.iaModelo.trim()) return true;
  const sugerido = await buscarModelos();
  const escolhido = sugerido || ler().iaModelos.lista[0];
  if (escolhido && !ler().preferencias.iaModelo.trim()) mudarModelo(escolhido);
  return !!ler().preferencias.iaModelo.trim();
}

/** As opções de modelo: a lista do provedor, com o recomendado marcado, e o modelo digitado à mão. */
export function opcoesDeModelo(lista: string[], sugerido: string, atual: string) {
  const opcoes: { valor: string; rotulo: string; nota?: string }[] = lista.map((m) => ({ valor: m, rotulo: m, nota: m === sugerido ? 'recomendado' : undefined }));
  if (atual && !lista.includes(atual)) opcoes.unshift({ valor: atual, rotulo: atual, nota: lista.length ? 'digitado' : undefined });
  return opcoes;
}

export const ROTULO_ESFORCO: Record<string, string> = { desligado: 'Sem pensar antes', baixo: 'Baixo', medio: 'Médio', alto: 'Alto' };

/**
 * Os esforços que o modelo aceita e o padrão, ou null. A mesma regra de
 * `esforcos` no núcleo (crates/gandr_cli/src/ia.rs), que só manda o campo
 * quando o modelo aceita.
 */
export function esforcosDoModelo(provedor: string, modelo: string): { opcoes: string[]; padrao: string } | null {
  const m = modelo.trim().toLowerCase();
  if (provedor === 'chatgpt' || provedor === 'openai') {
    const raciocina = (m.startsWith('gpt-5') && !m.includes('chat')) || ['o1', 'o3', 'o4'].some((o) => m === o || m.startsWith(`${o}-`));
    return raciocina ? { opcoes: ['baixo', 'medio', 'alto'], padrao: 'medio' } : null;
  }
  if (provedor === 'anthropic') {
    const antigo = ['claude-2', 'claude-instant', 'claude-3-5', 'claude-3-opus', 'claude-3-sonnet', 'claude-3-haiku'].some((a) => m.startsWith(a));
    return m.startsWith('claude-') && !antigo ? { opcoes: ['desligado', 'baixo', 'medio', 'alto'], padrao: 'desligado' } : null;
  }
  return null;
}

/** O esforço que vale para o modelo escolhido ('' quando ele não tem esse ajuste). */
export function esforcoAtual(s = ler()) {
  const e = esforcosDoModelo(s.preferencias.iaProvedor, s.preferencias.iaModelo);
  if (!e) return '';
  return e.opcoes.includes(s.preferencias.iaEsforco) ? s.preferencias.iaEsforco : e.padrao;
}

let guardarPreferencias: (mudanca: Partial<Preferencias>) => void = (m) => definir({ preferencias: { ...ler().preferencias, ...m } });

/** Troca o modelo; o esforço volta ao padrão quando o novo modelo não aceita o que estava. */
export function mudarModelo(modelo: string) {
  const s = ler();
  const e = esforcosDoModelo(s.preferencias.iaProvedor, modelo);
  guardarPreferencias({ iaModelo: modelo, iaEsforco: e && e.opcoes.includes(s.preferencias.iaEsforco) ? s.preferencias.iaEsforco : '' });
}

export function mudarEsforco(esforco: string) {
  guardarPreferencias({ iaEsforco: esforco });
}

/** Busca os modelos do provedor escolhido (Preferências). */
export async function buscarModelos() {
  const p = provedorAtual();
  if (!p || !nucleo || ler().iaProva) return;
  const endereco = ler().preferencias.iaEndereco;
  definir({ iaModelos: { provedor: p.id, lista: [], sugerido: '', erro: '', buscando: true } });
  try {
    let r: { modelos?: string[]; sugerido?: string | null } & ErroIa;
    if (NATIVO) r = JSON.parse(await invoke<string>('ia_modelos', { provedor: p.id, endereco }));
    else if (p.conta) r = await noGandr('', 'POST', '/modelos', { provedor: p.id });
    else {
      const req: Requisicao & ErroIa = await nucleo('iaModelosRequisicao', p.id, endereco);
      if (req.erro) throw req;
      const { status, corpo } = await enviarPeloNavegador(req, p.id, endereco);
      r = await nucleo('iaModelosResposta', p.id, corpo, status);
    }
    if (r.erro) throw r;
    const lista = r.modelos || [];
    definir({ iaModelos: { provedor: p.id, lista, sugerido: r.sugerido || '', erro: lista.length ? '' : 'O provedor não listou nenhum modelo de conversa.', buscando: false } });
    return r.sugerido || null;
  } catch (e) {
    const msg = (e as ErroIa)?.erro?.mensagem || (e as Error)?.message || String(e);
    definir({ iaModelos: { provedor: p.id, lista: [], sugerido: '', erro: msg, buscando: false } });
    return null;
  }
}
