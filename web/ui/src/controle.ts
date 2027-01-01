// O cérebro do editor: projetos, arquivos, verificação, execução, passo a
// passo, diagramas, exercícios, terminal e testes. Os componentes React só
// leem o estado (estado.ts) e chamam as funções daqui.
import { ehTelefone, semTeclado } from './telefone';
import type { Relato } from './relato';
import type { Fonte } from './imersivo/gravar';
import { invoke } from '@tauri-apps/api/core';
import type { EditorState } from '@codemirror/state';
import { toast } from 'sonner';
import { avisoDeParada } from './avisoDeParada';
import { flushSync } from 'react-dom';
import { Trabalhador, ENTRADA_BLOQUEANTE, baixando, type ErroParado } from './nucleo';
import { NATIVO, abrirPasta, lerPasta, gravarPasta, arquivosIniciais, aoAbrirDoSistema, aoPedirParaLigar, responderNavegador, type PastaAberta } from './nativo';
import { definir, ler, PREFERENCIAS_PADRAO, TIMBRES_DIGITACAO, ABAS, VELOCIDADES, type Aba, type Diagnostico, type Preferencias, type DadosExercicio, type CaixaDeErro, type LinhaTerminal, type FuncaoBigO, type MedidaBigO, type ComparacaoBigO, type CartaoFluxo } from './estado';
import { TIPOS as TIPOS_UML, tipoDe as tipoUml, ler as lerUml, gravar as gravarUml, juntarAuto, chaveDoNo, type Diagrama } from './uml/modelo';
import { GP, GE, GC, GD, type Projeto, type Arquivo, type Exemplo, type Trecho } from './legado';
import * as ed from './editor/editor';
import * as historicoLocal from './historico';
import { configurarIa, ligarTelaDaIa, ligarModoProva, pedirAjuda, iaDisponivel, fecharResposta } from './ia';
import { BufferSaida } from './terminal';
import * as turma from './turma';
import * as guarda from './guarda';
import * as banco from './banco';
import { procurarVersaoNova } from './versaoNova';
import { baixar, lerArquivo, lembrar, recordar, nomeDeArquivo, hash, nomeBase, semAcentos, copiar, escolherArquivo, plural, teclaCtrl } from './util';

/** Sem limite de passos: o programa roda até o fim, como numa IDE. Só um
 *  exercício cujo professor marcou limite_passos corta antes. */
const SEM_LIMITE = Number.MAX_SAFE_INTEGER;
function limiteDaExecucao(): number {
  return Number(exercicioAtual?.dados.limite_passos) || SEM_LIMITE;
}
export const NIVEIS = ['completo', 'algoritmos1', 'algoritmos2', 'poo', 'estruturas'];
const PESO: Record<string, number> = { dica: 1, aviso: 2, erro: 3 };

export function aviso(texto: string, ms = 3500) {
  toast(texto, { duration: ms });
}

// ===== preferências =========================================================================

function lerPreferencias(): Preferencias {
  try {
    const p = JSON.parse(recordar('gandr.preferencias') || '{}');
    return Object.assign({}, PREFERENCIAS_PADRAO, p && typeof p === 'object' ? p : {});
  } catch {
    return { ...PREFERENCIAS_PADRAO };
  }
}

function guardarPreferencias() {
  lembrar('gandr.preferencias', JSON.stringify(ler().preferencias));
}

/** Famílias de cores. Cada uma tem versão clara e escura no estilo.css ([data-familia]). */
export const FAMILIAS: { valor: string; rotulo: string; nota: string }[] = [
  { valor: 'gandr', rotulo: 'Gandr', nota: 'tons neutros e verde' },
  { valor: 'grafite', rotulo: 'Grafite', nota: 'cinza e azul' },
  { valor: 'areia', rotulo: 'Areia', nota: 'bege e terracota' },
  { valor: 'oceano', rotulo: 'Oceano', nota: 'verde-azulado' },
  { valor: 'ameixa', rotulo: 'Ameixa', nota: 'tons de roxo' },
];

export const FONTES_INTERFACE: { valor: string; rotulo: string; pilha: string }[] = [
  { valor: 'onest', rotulo: 'Onest', pilha: "'Onest', system-ui, sans-serif" },
  { valor: 'inter', rotulo: 'Inter', pilha: "'Inter Variable', system-ui, sans-serif" },
  { valor: 'plex', rotulo: 'IBM Plex Sans', pilha: "'IBM Plex Sans Variable', system-ui, sans-serif" },
  { valor: 'sistema', rotulo: 'Do sistema', pilha: "system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif" },
];

export const FONTES_CODIGO: { valor: string; rotulo: string; pilha: string; ligaduras: boolean }[] = [
  { valor: 'jetbrains', rotulo: 'JetBrains Mono', pilha: "'JetBrains Mono Variable', ui-monospace, monospace", ligaduras: true },
  { valor: 'fira', rotulo: 'Fira Code', pilha: "'Fira Code Variable', ui-monospace, monospace", ligaduras: true },
  { valor: 'source', rotulo: 'Source Code Pro', pilha: "'Source Code Pro Variable', ui-monospace, monospace", ligaduras: false },
  { valor: 'plex-mono', rotulo: 'IBM Plex Mono', pilha: "'IBM Plex Mono', ui-monospace, monospace", ligaduras: false },
  { valor: 'sistema', rotulo: 'Do sistema', pilha: "ui-monospace, 'SF Mono', 'Cascadia Code', Menlo, Consolas, monospace", ligaduras: false },
];

/** Põe as escolhas de aparência na página: família, fontes, ligaduras e densidade. */
function aplicarAparencia(p: Preferencias) {
  const raiz = document.documentElement;
  raiz.dataset.familia = p.familia;
  raiz.dataset.densidade = p.densidade;
  if (p.barraSoIcones) raiz.dataset.barra = 'icones';
  else delete raiz.dataset.barra;
  const css = raiz.style;
  css.setProperty('--fonte', FONTES_INTERFACE.find((f) => f.valor === p.fonteInterface)!.pilha);
  css.setProperty('--mono', FONTES_CODIGO.find((f) => f.valor === p.fonteCodigo)!.pilha);
  css.setProperty('--ligaduras', p.ligaduras ? 'normal' : 'none');
}

export function mudarPreferencias(mudanca: Partial<Preferencias>) {
  const p = { ...ler().preferencias, ...mudanca };
  p.tamanhoFonte = Math.min(24, Math.max(11, Math.round(Number(p.tamanhoFonte) || 14)));
  if (!NIVEIS.includes(p.nivelPadrao)) p.nivelPadrao = 'completo';
  if (!FAMILIAS.some((f) => f.valor === p.familia)) p.familia = 'gandr';
  if (!FONTES_INTERFACE.some((f) => f.valor === p.fonteInterface)) p.fonteInterface = 'onest';
  if (!FONTES_CODIGO.some((f) => f.valor === p.fonteCodigo)) p.fonteCodigo = 'jetbrains';
  if (p.densidade !== 'compacta') p.densidade = 'confortavel';
  p.ligaduras = !!p.ligaduras;
  p.dicasNoCodigo = p.dicasNoCodigo !== false;
  p.barraSoIcones = !!p.barraSoIcones;
  const v = Number(p.velocidade);
  p.velocidade = (VELOCIDADES as readonly number[]).includes(v) ? v : PREFERENCIAS_PADRAO.velocidade;
  p.reduzirAnimacoes = !!p.reduzirAnimacoes;
  p.animarDigitacao = p.animarDigitacao !== false;
  p.somDigitacao = !!p.somDigitacao;
  const vol = Math.round(Number(p.volumeDigitacao));
  p.volumeDigitacao = Number.isFinite(vol) ? Math.min(100, Math.max(0, vol)) : PREFERENCIAS_PADRAO.volumeDigitacao;
  if (!(TIMBRES_DIGITACAO as readonly string[]).includes(p.timbreDigitacao)) p.timbreDigitacao = PREFERENCIAS_PADRAO.timbreDigitacao;
  p.iaLigada = !!p.iaLigada;
  if (!['pistas', 'medio', 'completo'].includes(p.iaNivel)) p.iaNivel = 'medio';
  p.iaProvedor = String(p.iaProvedor || 'ollama');
  p.iaEndereco = String(p.iaEndereco || '');
  p.iaModelo = String(p.iaModelo || '');
  p.iaEsforco = ['', 'desligado', 'baixo', 'medio', 'alto'].includes(p.iaEsforco) ? p.iaEsforco : '';
  p.iaAvisados = Array.isArray(p.iaAvisados) ? p.iaAvisados.filter((x) => typeof x === 'string') : [];
  p.mascote = String(p.mascote || '');
  p.mascoteNomes = p.mascoteNomes && typeof p.mascoteNomes === 'object' && !Array.isArray(p.mascoteNomes) ? Object.fromEntries(Object.entries(p.mascoteNomes).filter(([, n]) => typeof n === 'string')) : {};
  p.lerExplicacao = !!p.lerExplicacao;
  p.mascoteNoEditor = p.mascoteNoEditor !== false;
  p.trechos = Array.isArray(p.trechos)
    ? p.trechos
        .filter((t) => t && typeof t.gatilho === 'string' && typeof t.corpo === 'string')
        .map((t) => ({ gatilho: t.gatilho.slice(0, 40), corpo: t.corpo.slice(0, 4000), descricao: typeof t.descricao === 'string' ? t.descricao.slice(0, 80) : '' }))
        .slice(0, 100)
    : PREFERENCIAS_PADRAO.trechos;
  const mudouVelocidade = p.velocidade !== ler().preferencias.velocidade;
  definir({ preferencias: p });
  document.documentElement.dataset.movimento = p.reduzirAnimacoes ? 'reduzido' : '';
  document.documentElement.dataset.digitar = p.animarDigitacao ? 'animado' : '';
  if (mudouVelocidade && ler().tocando) {
    pararReproducao();
    alternarReproducao();
  }
  const css = document.documentElement.style;
  css.setProperty('--tam-codigo', `${p.tamanhoFonte}px`);
  css.setProperty('--altura-linha', `${Math.round(p.tamanhoFonte * 1.5)}px`);
  aplicarAparencia(p);
  ed.ligarDicasNoCodigo(p.dicasNoCodigo);
  ed.definirTrechos(p.trechos);
  guardarPreferencias();
}

/** Volta as escolhas ao começo, menos o que a pessoa escreveu (os trechos e o mascote). Devolve como desfazer. */
export function preferenciasPadrao() {
  const antes = ler().preferencias;
  const { ultimoProjeto, painel, guiaVisto, trechos, mascote, mascoteNomes } = antes;
  mudarPreferencias({ ...PREFERENCIAS_PADRAO, ultimoProjeto, painel, guiaVisto, trechos, mascote, mascoteNomes });
  return () => mudarPreferencias(antes);
}

/** Abre o guia de primeiros passos no passo 1 (também pela paleta de comandos). */
export function abrirGuia() {
  definir({ guia: 0, dialogo: null, paleta: false });
}

/** Mostra o convite para o guia (na primeira vez, depois da abertura). */
export function convidarParaGuia() {
  if (ler().guia === null && !ler().preferencias.guiaVisto) definir({ guia: -1 });
}

/** Fecha o guia e lembra que já foi visto, para não aparecer de novo sozinho. */
export function fecharGuia(concluido = false) {
  definir({ guia: null });
  if (!ler().preferencias.guiaVisto) mudarPreferencias({ guiaVisto: true });
  if (concluido) toast.success('Guia concluído.', { description: ehTelefone() ? 'Para praticar, toque em Exercícios.' : `Para abrir de novo, aperte ${teclaCtrl}+K e procure "guia".` });
  else if (!ehTelefone()) toast('Guia fechado', { description: `Para abrir de novo, aperte ${teclaCtrl}+K e procure "guia".` });
}

/** Troca a família de cores com o mesmo círculo da troca de tema, nascendo de onde se clicou. */
export function escolherFamilia(familia: string, e?: { clientX?: number; clientY?: number } | null) {
  if (familia === ler().preferencias.familia) return;
  trocarComCirculo(() => mudarPreferencias({ familia }), e);
}

// ===== diálogos ==============================================================================

export function pedirTexto(o: { titulo: string; rotulo: string; valor: string; botao: string; validar?: (t: string) => { nome?: string; erro?: string } }) {
  return new Promise<string | null>((resolver) => {
    definir({ dialogo: { tipo: 'nome', ...o, resolver: (v) => { definir({ dialogo: null }); resolver(v); } } });
  });
}

export function confirmar(titulo: string, texto: string, botao: string, perigo = true, cancelar?: string) {
  return new Promise<boolean>((resolver) => {
    definir({ confirmacao: { titulo, texto, botao, perigo, cancelar, resolver: (sim) => { definir({ confirmacao: null }); resolver(sim); } } });
  });
}

// ===== trabalhadores =========================================================================

const execucao = new Trabalhador('execução');
const auxiliar = new Trabalhador('auxiliar');

configurarIa((op, ...args) => auxiliar.chamar(op, ...args));
ligarTelaDaIa({ mudarAvisados: (iaAvisados) => mudarPreferencias({ iaAvisados }), confirmar, mudarPreferencias });

/** Por que o gandr.wasm não abriu, nas palavras de quem usa. */
function porQueNaoCarregou(erro: string) {
  // o mesmo que o gandr.wasm pede: memory.fill e tipos de referência
  const serve = typeof WebAssembly === 'object' && [
    [1, 4, 1, 96, 0, 0, 3, 2, 1, 0, 5, 3, 1, 0, 0, 10, 13, 1, 11, 0, 65, 0, 65, 0, 65, 0, 252, 11, 0, 11],
    [1, 5, 1, 96, 0, 1, 111, 3, 2, 1, 0, 10, 6, 1, 4, 0, 208, 111, 11],
  ].every((corpo) => WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, ...corpo])));
  if (!NATIVO && !serve) return 'Este navegador é antigo demais para rodar os programas. Atualize o navegador ou use outro (Chrome ou Edge 96, Firefox 79, Safari 15 ou mais novo).';
  if (!NATIVO && /fetch|network|rede|HTTP|Load failed|baixar/i.test(erro)) return 'O Gandr não terminou de baixar porque a internet caiu ou está muito lenta. O seu código está guardado.';
  return `O Gandr não carregou: ${erro}`;
}

baixando.avisar = (parte) => ler().carga === 'carregando' && definir({ baixado: parte });

auxiliar.carregado.then((r) => {
  if (r.ok) {
    definir({ carga: 'pronto', versao: r.versao || '', verificacao: { texto: '', tom: '' } });
    agendarVerificacao(0);
  } else {
    definir({ carga: 'falhou', erroCarga: porQueNaoCarregou(r.erro || ''), verificacao: { texto: `O Gandr não carregou: ${r.erro}`, tom: 'ruim' } });
  }
});

// ===== projeto ===============================================================================

const armazem = GP().criarArmazem(guarda.armazenamento);
guarda.aoMudarGuarda((situacaoDaGuarda, guardaBloqueada) => definir({ situacaoDaGuarda, guardaBloqueada }));
let projeto: Projeto = null as unknown as Projeto;
let projetoExercicio: Projeto | null = null;
let exercicioAtual: { dados: DadosExercicio; chave: string; origem: string } | null = null;
const estados = new Map<string, EditorState>(); // arquivo -> estado do CodeMirror (texto, seleção, desfazer)
let diagnosticos: Diagnostico[] = [];
let extras: Diagnostico[] = []; // erro de execução e funções proibidas
let arquivoDestacado: string | null = null;
let versaoCodigo = 0;

export const atual = () => projetoExercicio || projeto;
/** O editor está no app de computador (abre pastas e salva com a janela do sistema). */
export const noApp = NATIVO;
export const listarProjetos = () => guarda.listarTodos(armazem);
export const idDoProjeto = () => (projetoExercicio ? null : projeto?.id);
const arquivoAtivo = (): Arquivo | null => {
  const p = atual();
  return p ? GP().acharArquivo(p, p.ativo) : null;
};
/** O arquivo é de dados (.txt, .csv), que o programa lê e grava com o módulo `arquivos`? */
export const ehArquivoDeDados = (nome: string | undefined) => GP().ehDados(nome || '');

/** O código que está na tela ou, com um arquivo de dados aberto, o do programa principal. */
function codigoAberto() {
  const p = atual();
  return GP().ehDados(p.ativo) ? (GP().acharArquivo(p, p.principal)?.texto ?? '') : ed.texto();
}

const doAtivo = (d: Diagnostico) => !d.arquivo || d.arquivo === atual().ativo;
export const ehArquivoDeTeste = (nome: string | undefined) => /\.teste\.gandr$/.test(nome || '');
export const textoDe = (nome: string) => GP().acharArquivo(atual(), nome)?.texto ?? '';

/** Copia o estado do projeto para a loja (o que os componentes desenham). */
/** O programa tem um `leia` fora de comentário? A Entrada abre só quando ele tem. */
function conferirLeia(p: Projeto) {
  const usa = programasDe(p).some((a) => /\bleia\b/.test(a.texto.replace(/\/\/[^\n]*/g, '')));
  if (usa !== ler().usaLeia) definir({ usaLeia: usa });
}

function publicarProjeto() {
  const p = atual();
  conferirLeia(p);
  definir({
    projetoNome: projetoExercicio ? 'exercício' : projeto.nome,
    arquivos: p.arquivos.map((a) => a.nome),
    ativo: p.ativo,
    principal: p.principal,
    emExercicio: !!projetoExercicio,
    umlRevisao: ler().umlRevisao + 1,
  });
}

function guardarEstadoAba() {
  const v = ed.editor();
  const a = arquivoAtivo();
  if (!v || !a) return;
  a.texto = v.state.doc.toString();
  estados.set(a.nome, v.state);
}

/** Mostra no editor o arquivo ativo do projeto atual. */
function carregarAtivo(mudou = false) {
  const a = arquivoAtivo();
  if (!a) return;
  let st = estados.get(a.nome);
  if (!st || st.doc.toString() !== a.texto) st = ed.novoEstado(a.texto, GP().ehDados(a.nome));
  ed.trocarEstado(st);
  diagnosticos = [];
  if (arquivoDestacado !== a.nome) ed.destacarLinha(null);
  publicarProjeto();
  aoMudarCodigo({ troca: !mudou, mudou: false });
  publicarDiagnosticos();
  const sel = st.selection.main.head;
  const l = st.doc.lineAt(sel);
  definir({ cursor: { linha: l.number, coluna: sel - l.from + 1, selecionados: 0 } });
}

export function abrirAba(nome: string, noPasso = false) {
  const p = atual();
  if (!nome || !GP().acharArquivo(p, nome)) return false;
  // o diagrama abre no editor UML, não no editor de código (que gravaria texto por cima do JSON)
  if (ehArquivoUml(nome)) {
    definir({ diagramaEscolha: `uml:${nome.slice('diagramas/'.length, -'.uml.json'.length)}` });
    mostrarAba('Diagramas');
    return true;
  }
  if (!noPasso) definir({ visao: 'codigo' });
  if (p.ativo === nome) return true;
  guardarEstadoAba();
  p.ativo = nome;
  carregarAtivo();
  salvarDepois();
  return true;
}

let temporizadorProjeto: ReturnType<typeof setTimeout> | undefined;
function salvarDepois() {
  clearTimeout(temporizadorProjeto);
  temporizadorProjeto = setTimeout(salvarAgora, 500);
}

export function salvarAgora() {
  clearTimeout(temporizadorProjeto);
  const a = arquivoAtivo();
  const v = ed.editor();
  if (a && v) a.texto = v.state.doc.toString();
  if (projetoExercicio) {
    gravarResposta();
    return;
  }
  if (!projeto || projeto.temporario) return;
  if (!gravarProjeto()) return;
  guardarHistorico();
  if (ler().preferencias.ultimoProjeto !== projeto.id) mudarPreferencias({ ultimoProjeto: projeto.id });
  if (NATIVO && projeto.pasta) void gravarNaPasta(projeto);
}

// ===== o código do aluno nunca some ============================================================

/** Texto de cada arquivo como estava na última vez que esta aba leu ou gravou o projeto. */
let base = new Map<string, string>();
let entradaBase = '';
/** A resposta do exercício aberto como esta aba leu ou gravou por último. */
let respostaConhecida: string | null = null;
let avisouSincronia = false;

function sincronizado() {
  base = new Map(projeto.arquivos.map((a) => [a.nome, a.texto]));
  entradaBase = projeto.entrada || '';
}

const semMudancaAqui = () =>
  projeto.arquivos.length === base.size && projeto.arquivos.every((a) => base.get(a.nome) === a.texto) && (projeto.entrada || '') === entradaBase;

function salvarMarcado(p: Projeto) {
  (p as guarda.Marcado).marca = guarda.novaMarca();
  armazem.salvar(p);
  if (p === projeto) sincronizado();
}

/**
 * Grava o projeto sem passar por cima do que outra aba gravou. Devolve falso
 * quando o projeto desta aba virou uma cópia (que já ficou gravada).
 */
function gravarProjeto() {
  const guardado = armazem.carregar(projeto.id) as guarda.Marcado | null;
  const minha = (projeto as guarda.Marcado).marca;
  if (guardado && guardado.marca !== minha) {
    if (!receberDaOutraAba(guardado)) return false;
  } else if (!guardado && minha) {
    aviso('Este projeto foi apagado do navegador, mas continuava aberto aqui e foi guardado de novo. Baixe uma cópia por garantia.', 9000);
  }
  if (!semMudancaAqui()) pedirQueNaoApague();
  projeto.alterado = Date.now();
  salvarMarcado(projeto);
  return true;
}

const textoNoProjeto = (nome: string) => GP().acharArquivo(projeto, nome)?.texto;

/** Troca os arquivos do projeto aberto pelos da versão junta, mantendo a aba aberta. */
function trocarArquivos(arquivos: Arquivo[], de: guarda.Marcado) {
  const ativo = arquivoAtivo()?.nome;
  const mudouAtivo = arquivos.find((a) => a.nome === ativo)?.texto !== arquivoAtivo()?.texto;
  projeto.arquivos = arquivos;
  projeto.principal = de.principal;
  (projeto as guarda.Marcado).marca = de.marca;
  projeto.nome = de.nome;
  GP().arrumar(projeto);
  for (const nome of [...estados.keys()]) if (textoDe(nome) !== estados.get(nome)!.doc.toString()) estados.delete(nome);
  if (projetoExercicio) return;
  if (mudouAtivo || projeto.ativo !== ativo) carregarAtivo(true);
  else publicarProjeto();
}

/**
 * Outra aba gravou o mesmo projeto. O que só um lado mudou se junta sozinho;
 * se os dois mexeram no mesmo arquivo, esta aba segue numa cópia, e as duas
 * versões ficam guardadas. Devolve falso quando virou cópia.
 */
function receberDaOutraAba(outra: guarda.Marcado) {
  const j = guarda.juntar(base, projeto, outra);
  if (!j.conflitos.length) {
    const limpa = semMudancaAqui();
    const chegou = j.arquivos.length !== projeto.arquivos.length || j.arquivos.some((a) => textoNoProjeto(a.nome) !== a.texto);
    trocarArquivos(j.arquivos, outra);
    if (limpa) {
      if ((projeto.entrada || '') !== (outra.entrada || '')) {
        projeto.entrada = outra.entrada;
        if (!projetoExercicio) definir({ entrada: outra.entrada || '' });
      }
      sincronizado();
    } else base = new Map(outra.arquivos.map((a) => [a.nome, a.texto]));
    if (chegou && !avisouSincronia) aviso('Este projeto está aberto em outra aba. O que você escreve numa aparece na outra.', 6000);
    avisouSincronia ||= chegou;
    return true;
  }
  const original = { id: outra.id, nome: outra.nome };
  const nomes = new Set(listarProjetos().map((p) => p.nome));
  let nome = `${outra.nome} (outra aba)`;
  for (let n = 2; nomes.has(nome); n++) nome = `${outra.nome} (outra aba ${n})`;
  projeto = { ...projeto, id: GP().novoProjeto('', []).id, nome, alterado: Date.now(), pasta: undefined, disco: undefined };
  salvarMarcado(projeto);
  ultimoGuardado.clear();
  guardarHistorico();
  mudarPreferencias({ ultimoProjeto: projeto.id });
  if (!projetoExercicio) publicarProjeto();
  definir({ duasAbas: { arquivos: j.conflitos, original, copia: nome } });
  return false;
}

/** O que a outra aba gravou chega na hora, e o que sumiu do navegador volta. */
function conferirGuardado() {
  if (!projeto || projeto.temporario) return;
  const guardado = armazem.carregar(projeto.id) as guarda.Marcado | null;
  const minha = (projeto as guarda.Marcado).marca;
  if (guardado ? guardado.marca !== minha : !!minha) {
    if (guardado && semMudancaAqui()) receberDaOutraAba(guardado);
    else salvarAgora();
  }
}

function conferirResposta() {
  if (!exercicioAtual || !projetoExercicio) return;
  const guardada = guarda.lerGuardado(exercicioAtual.chave);
  if (guardada === null || guardada === respostaConhecida) return;
  const a = projetoExercicio.arquivos[0];
  if (a.texto === guardada) respostaConhecida = guardada;
  else if (a.texto === (respostaConhecida ?? String(exercicioAtual.dados.arquivo_inicial || ''))) {
    a.texto = guardada;
    respostaConhecida = guardada;
    estados.clear();
    carregarAtivo(true);
  } else gravarResposta();
}

/** Guarda a resposta do exercício; se outra aba escreveu outra, ela vira um projeto. */
function gravarResposta() {
  if (!exercicioAtual || !projetoExercicio) return;
  const { chave, dados } = exercicioAtual;
  const texto = projetoExercicio.arquivos[0].texto;
  const guardada = guarda.lerGuardado(chave);
  if (guardada === texto) {
    respostaConhecida = texto;
    return;
  }
  const inicial = String(dados.arquivo_inicial || '');
  if (guardada !== null && guardada !== respostaConhecida && guardada !== inicial) {
    const p = GP().novoProjeto(`${dados.titulo} (outra aba)`, [{ nome: projetoExercicio.arquivos[0].nome, texto: guardada }]);
    salvarMarcado(p);
    aviso(`Este exercício estava aberto em outra aba com outra resposta. A resposta desta aba continua aqui, e a outra foi guardada no projeto "${p.nome}".`, 10000);
  }
  guarda.guardar(chave, texto);
  respostaConhecida = texto;
  if (texto !== inicial) {
    pedirQueNaoApague();
    if (dados.id) banco.marcar(dados, 'comecou');
  }
}

let pediuPersistencia = false;
/** Na primeira mudança do aluno, pede ao navegador para não apagar o que ficar parado. */
function pedirQueNaoApague() {
  if (pediuPersistencia || NATIVO) return;
  pediuPersistencia = true;
  void guarda.pedirPersistencia().then((persistente) => definir({ persistente }));
}

const DIA = 24 * 60 * 60 * 1000;

/** Quem volta num navegador que pode apagar tudo é lembrado, de vez em quando, de baixar uma cópia. */
async function lembrarDeBaixar() {
  if (NATIVO) return;
  const persistente = await guarda.estaPersistente();
  definir({ persistente });
  const antes = Number(recordar('gandr.lembreteDeCopia')) || 0;
  if (!antes) return lembrar('gandr.lembreteDeCopia', String(Date.now()));
  if (persistente || Date.now() - antes < 3 * DIA || projetoExercicio || projeto.temporario) return;
  const baixado = Number(recordar('gandr.copiaBaixada')) || 0;
  if (!projeto.alterado || baixado > projeto.alterado) return;
  lembrar('gandr.lembreteDeCopia', String(Date.now()));
  toast('Seu código fica guardado só neste navegador, e ele pode apagar tudo se você passar muitos dias sem abrir o editor.', {
    duration: 15000,
    action: { label: 'Baixar cópia', onClick: () => baixarTudo() },
  });
}

/** Baixa todos os projetos guardados: um .zip com uma pasta para cada um. */
export function baixarTudo() {
  salvarAgora();
  const projetos = listarProjetos().map((x) => (projeto && x.id === projeto.id ? projeto : armazem.carregar(x.id))).filter((p): p is Projeto => !!p);
  if (projeto && !projetos.includes(projeto)) projetos.unshift(projeto);
  if (projetos.length === 1) return exportarProjeto('zip');
  const usados = new Set<string>();
  const arquivos = projetos.flatMap((p) => {
    const nome = nomeDeArquivo(p.nome);
    let pasta = nome;
    for (let n = 2; usados.has(pasta); n++) pasta = `${nome}-${n}`;
    usados.add(pasta);
    return p.arquivos.map((a) => ({ nome: `${pasta}/${a.nome}`, texto: a.texto }));
  });
  const todos = { ...GP().novoProjeto('Meus projetos do Gandr', arquivos), arquivos };
  avisarSalvo(baixar('projetos-gandr.zip', GP().criarZip(todos) as BlobPart, 'application/zip'), (onde) => `${plural(projetos.length, 'projeto baixado', 'projetos baixados')}: ${onde}`);
  lembrar('gandr.copiaBaixada', String(Date.now()));
}

/** Liga o que protege o código: outras abas, a volta à aba e o fechamento sem guardar. */
function vigiarGuarda() {
  window.addEventListener('storage', (e) => {
    if (e.key === null || (projeto && e.key === guarda.chaveDoProjeto(projeto.id))) conferirGuardado();
    if (e.key === null || (exercicioAtual && e.key === exercicioAtual.chave)) conferirResposta();
  });
  const aoVoltar = () => {
    if (document.visibilityState !== 'visible') return salvarAgora();
    conferirGuardado();
    conferirResposta();
  };
  document.addEventListener('visibilitychange', aoVoltar);
  window.addEventListener('pageshow', (e) => e.persisted && aoVoltar());
  window.addEventListener('pagehide', salvarAgora);
  window.addEventListener('beforeunload', (e) => {
    salvarAgora();
    if (ler().situacaoDaGuarda === 'perdendo') e.preventDefault();
  });
}

// ===== histórico local dos arquivos ============================================================

/** Último texto guardado de cada arquivo, para só ir ao IndexedDB quando muda. */
const ultimoGuardado = new Map<string, string>();
/** Arquivos maiores que isso (dados, imagens) ficam fora do histórico. */
const TEXTO_MAXIMO_HISTORICO = 2 * 1024 * 1024;

function guardarHistorico() {
  if (!projeto || projeto.temporario || projetoExercicio) return;
  for (const a of projeto.arquivos) {
    if (typeof a.texto !== 'string' || a.texto.length > TEXTO_MAXIMO_HISTORICO) continue;
    const k = historicoLocal.chaveDe(projeto.id, a.nome);
    if (ultimoGuardado.get(k) === a.texto) continue;
    ultimoGuardado.set(k, a.texto);
    void historicoLocal.guardar(projeto.id, a.nome, a.texto);
  }
}

/** Abre o histórico local de um arquivo (o aberto, sem nome). */
export function abrirHistorico(nome?: string) {
  if (projetoExercicio || !projeto) return aviso('O histórico local é dos arquivos do projeto.');
  const arquivo = nome ?? arquivoAtivo()?.nome;
  if (!arquivo) return;
  salvarAgora();
  definir({ dialogo: { tipo: 'historico', arquivo } });
}

export function listarHistorico(nome: string) {
  return projeto ? historicoLocal.listar(projeto.id, nome) : Promise.resolve([]);
}

/** Texto atual de um arquivo do projeto (o do editor, se for o aberto). */
export function textoDoArquivo(nome: string) {
  if (arquivoAtivo()?.nome === nome) return ed.editor()?.state.doc.toString() ?? '';
  return projeto?.arquivos.find((a) => a.nome === nome)?.texto ?? '';
}

/** Volta o arquivo para uma versão; o texto de agora fica guardado antes. */
export async function restaurarVersao(nome: string, versao: historicoLocal.Versao) {
  if (!projeto) return;
  const agora = textoDoArquivo(nome);
  if (agora === versao.texto) return aviso('O arquivo já está igual a essa versão.');
  await historicoLocal.guardar(projeto.id, nome, agora, 'antes de restaurar');
  ultimoGuardado.delete(historicoLocal.chaveDe(projeto.id, nome));
  if (arquivoAtivo()?.nome === nome) {
    ed.substituirTexto(versao.texto);
  } else {
    const a = projeto.arquivos.find((x) => x.nome === nome);
    if (!a) return;
    a.texto = versao.texto;
    estados.delete(nome);
  }
  salvarAgora();
  definir({ dialogo: null });
  const d = new Date(versao.quando);
  aviso(`${nome} voltou para a versão de ${d.toLocaleDateString('pt-BR')} às ${d.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}. Ctrl+Z desfaz.`);
}

// ===== projetos numa pasta do computador (app de computador) ===================================

/** Arquivo principal de uma pasta: principal.gandr, programa.gandr, main.gandr ou o primeiro .gandr. */
function principalDaPasta(nomes: string[]) {
  const gandr = nomes.filter((n) => n.endsWith('.gandr') && !ehArquivoDeTeste(n));
  for (const preferido of ['principal.gandr', 'programa.gandr', 'main.gandr']) if (gandr.includes(preferido)) return preferido;
  return gandr.find((n) => !n.includes('/')) || gandr[0] || nomes[0];
}

let gravacaoNaPasta: Promise<void> = Promise.resolve();
const conflitosAvisados = new Set<string>();

/** Grava na pasta o que mudou desde a última vez (o app confere o disco antes). */
function gravarNaPasta(p: Projeto) {
  gravacaoNaPasta = gravacaoNaPasta.then(async () => {
    if (!p.pasta) return;
    const disco = (p.disco ||= {});
    const gravar = p.arquivos
      .filter((a) => disco[a.nome] !== a.texto)
      .map((a) => ({ caminho: a.nome, texto: a.texto, anterior: a.nome in disco ? disco[a.nome] : null }));
    const remover = Object.keys(disco)
      .filter((c) => !GP().acharArquivo(p, c))
      .map((c) => ({ caminho: c, anterior: disco[c] }));
    if (!gravar.length && !remover.length) return;
    try {
      const r = await gravarPasta(p.pasta, gravar, remover);
      for (const c of r.gravados) disco[c] = gravar.find((g) => g.caminho === c)!.texto;
      for (const c of r.removidos) delete disco[c];
      const novos = r.conflitos.filter((c) => !conflitosAvisados.has(c));
      novos.forEach((c) => conflitosAvisados.add(c));
      if (novos.length)
        aviso(`${novos.join(', ')} foi alterado por outro programa, e o editor não gravou por cima. Abra a pasta de novo para ver a versão atual.`, 8000);
      if (r.erros.length) aviso(`Não foi possível gravar na pasta: ${r.erros[0]}`, 7000);
      if (p === projeto) salvarMarcado(p);
    } catch (e) {
      aviso(`Não foi possível gravar na pasta: ${(e as Error)?.message || e}`, 7000);
    }
  });
  return gravacaoNaPasta;
}

/**
 * Traz para o projeto o que mudou no disco enquanto o app estava fechado: um
 * arquivo que o editor não mexeu desde a última gravação fica igual ao disco.
 */
async function atualizarDaPasta(p: Projeto) {
  if (!p.pasta) return;
  let lida: PastaAberta;
  try {
    lida = await lerPasta(p.pasta);
  } catch (e) {
    aviso(`A pasta do projeto não abriu: ${(e as Error)?.message || e}`, 7000);
    return;
  }
  if (p !== projeto) return;
  const disco = (p.disco ||= {});
  const doDisco = new Map(lida.arquivos.map((a) => [a.caminho, a.texto]));
  let mudou = false;
  for (const [c, texto] of doDisco) {
    const a = GP().acharArquivo(p, c);
    if (!a) {
      if (!(c in disco)) {
        GP().criarArquivo(p, c, texto);
        mudou = true;
      }
    } else if (disco[c] === a.texto && a.texto !== texto) {
      a.texto = texto;
      estados.delete(c);
      mudou = true;
    }
    disco[c] = texto;
  }
  for (const c of Object.keys(disco)) {
    if (doDisco.has(c)) continue;
    const a = GP().acharArquivo(p, c);
    if (a && a.texto === disco[c] && p.arquivos.length > 1) {
      GP().apagarArquivo(p, c);
      estados.delete(c);
      mudou = true;
    }
    delete disco[c];
  }
  if (mudou) carregarAtivo(true);
  salvarMarcado(p);
}

export async function abrirPastaDoComputador() {
  if (!NATIVO) return;
  let lida: PastaAberta | null;
  try {
    lida = await abrirPasta();
  } catch (e) {
    aviso(`Não foi possível abrir a pasta: ${(e as Error)?.message || e}`, 7000);
    return;
  }
  if (lida) abrirPastaLida(lida);
}

function abrirPastaLida(lida: PastaAberta) {
  const nomes = lida.arquivos.map((a) => a.caminho);
  const p = GP().novoProjeto(lida.nome, lida.arquivos.map((a) => ({ nome: a.caminho, texto: a.texto })), principalDaPasta(nomes)) as Projeto;
  p.pasta = lida.raiz;
  p.disco = Object.fromEntries(lida.arquivos.map((a) => [a.caminho, a.texto]));
  trocarProjeto(p);
  const fora = lida.ignorados ? `; ${plural(lida.ignorados, 'arquivo ficou', 'arquivos ficaram')} de fora (grandes demais ou binários)` : '';
  aviso(lida.arquivos.length ? `Pasta aberta: ${lida.nome} (${plural(lida.arquivos.length, 'arquivo', 'arquivos')})${fora}` : `Pasta aberta: ${lida.nome}. Ela não tinha programas. O primeiro arquivo vai ser gravado nela.`, 5000);
}

function trocarProjeto(novo: Projeto) {
  salvarAgora();
  if (exercicioAtual) fecharExercicio(true);
  projeto = GP().arrumar(novo);
  sincronizado();
  estados.clear();
  extras = [];
  definir({ entrada: projeto.entrada || '', visao: 'codigo' });
  limparMemoria();
  limparTestes();
  carregarAtivo(true);
  if (!projeto.temporario) salvarAgora();
  if (NATIVO && projeto.pasta) void atualizarDaPasta(projeto);
}

const nivelInicial = () => GP().textoInicial(ler().preferencias.nivelPadrao);

function soForaDoExercicio() {
  if (projetoExercicio) {
    aviso('Feche o exercício para mexer nos projetos.');
    return false;
  }
  return true;
}

export async function novoProjeto() {
  const nome = await pedirTexto({ titulo: 'Novo projeto', rotulo: 'Nome do projeto', valor: `Projeto ${listarProjetos().length + 1}`, botao: 'Criar' });
  if (!nome) return;
  trocarProjeto(GP().novoProjeto(nome, [{ nome: 'programa.gandr', texto: nivelInicial() }]));
  aviso(`Projeto criado: ${nome}`);
}

export function abrirProjeto(id: string) {
  definir({ duasAbas: null });
  const p = armazem.carregar(id);
  definir({ dialogo: null });
  if (!p) return aviso('Não foi possível ler esse projeto.');
  trocarProjeto(p);
  aviso(`Projeto aberto: ${p.nome}`);
}

export function abrirListaDeProjetos() {
  salvarAgora();
  definir({ dialogo: { tipo: 'projetos' } });
}

export async function renomearProjeto() {
  if (!soForaDoExercicio()) return;
  const nome = await pedirTexto({ titulo: 'Renomear projeto', rotulo: 'Novo nome do projeto', valor: projeto.nome, botao: 'Renomear' });
  if (!nome) return;
  projeto.nome = nome;
  delete projeto.temporario;
  salvarAgora();
  publicarProjeto();
}

export async function apagarProjeto(id: string, nome: string) {
  if (!(await confirmar('Apagar projeto', `Apagar o projeto "${nome}" deste navegador? Isso não pode ser desfeito.`, 'Apagar'))) return false;
  armazem.apagar(id);
  if (projeto && projeto.id === id && !projetoExercicio) {
    projeto.temporario = true; // a troca não grava de novo o que acabou de ser apagado
    const outro = listarProjetos()[0];
    const p = (outro && armazem.carregar(outro.id)) || GP().novoProjeto('Meu projeto', [{ nome: 'programa.gandr', texto: nivelInicial() }]);
    trocarProjeto(p);
  }
  return true;
}

export async function apagarProjetoAtual() {
  if (!soForaDoExercicio()) return;
  const nome = projeto.nome;
  if (!(await confirmar('Apagar projeto', `Apagar o projeto "${nome}" deste navegador? Isso não pode ser desfeito. Exporte antes se quiser guardar uma cópia.`, 'Apagar'))) return;
  armazem.apagar(projeto.id);
  projeto.temporario = true; // a troca não grava de novo o que acabou de ser apagado
  const outro = listarProjetos()[0];
  const p = (outro && armazem.carregar(outro.id)) || GP().novoProjeto('Meu projeto', [{ nome: 'programa.gandr', texto: nivelInicial() }]);
  trocarProjeto(p);
  aviso(`Projeto apagado: ${nome}`);
}

export async function novoArquivo() {
  if (projetoExercicio) return aviso('O exercício tem um arquivo só.');
  const nomes = projeto.arquivos.map((a) => a.nome);
  const nome = await pedirTexto({
    titulo: 'Novo arquivo',
    rotulo: 'Nome do arquivo (por exemplo util.gandr, modelos/pessoa.gandr ou dados.csv)',
    valor: 'novo.gandr',
    validar: (t) => GP().validarNomeArquivo(t, nomes),
    botao: 'Criar',
  });
  if (!nome) return;
  guardarEstadoAba();
  GP().criarArquivo(projeto, nome, GP().ehDados(nome) ? '' : nivelInicial());
  delete projeto.temporario;
  definir({ visao: 'codigo' });
  carregarAtivo();
  salvarAgora();
  ed.focar();
}

export async function renomearArquivo(antigo: string) {
  if (projetoExercicio) return;
  const nomes = projeto.arquivos.map((a) => a.nome);
  const nome = await pedirTexto({
    titulo: 'Renomear arquivo',
    rotulo: 'Novo nome (você precisa atualizar os importar que usam o nome antigo)',
    valor: antigo,
    validar: (t) => GP().validarNomeArquivo(t, nomes, antigo),
    botao: 'Renomear',
  });
  if (!nome || nome === antigo) return;
  guardarEstadoAba();
  GP().renomearArquivo(projeto, antigo, nome);
  const st = estados.get(antigo);
  if (st) {
    estados.set(nome, st);
    estados.delete(antigo);
  }
  for (const d of extras) if (d.arquivo === antigo) d.arquivo = nome;
  delete projeto.temporario;
  publicarProjeto();
  salvarAgora();
  agendarVerificacao(0);
}

/** `nome` é o único arquivo de código do projeto? */
export const ultimoPrograma = (nome: string) => !GP().ehDados(nome) && atual().arquivos.every((a) => a.nome === nome || GP().ehDados(a.nome) || ehArquivoUml(a.nome));

export async function apagarArquivo(nome: string) {
  if (projetoExercicio) return;
  if (ultimoPrograma(nome)) return aviso('O projeto precisa ter pelo menos um programa.');
  if (!(await confirmar('Apagar arquivo', `Apagar o arquivo ${nome} do projeto? Isso não pode ser desfeito.`, 'Apagar'))) return;
  guardarEstadoAba();
  GP().apagarArquivo(projeto, nome);
  estados.delete(nome);
  extras = extras.filter((d) => d.arquivo !== nome);
  delete projeto.temporario;
  carregarAtivo();
  salvarAgora();
  aviso(`Arquivo apagado: ${nome}`);
}

export function definirPrincipal(nome: string) {
  if (projetoExercicio || GP().ehDados(nome)) return;
  projeto.principal = nome;
  delete projeto.temporario;
  publicarProjeto();
  salvarAgora();
  aviso(`${nome} agora é o arquivo principal. Executar e Passo a passo rodam esse arquivo.`);
}

export function exportarProjeto(tipo: 'zip' | 'json') {
  salvarAgora();
  const p = atual();
  const base = nomeDeArquivo(p.nome || 'projeto');
  const salvo = tipo === 'zip'
    ? baixar(`${base}.zip`, GP().criarZip(p) as BlobPart, 'application/zip')
    : baixar(`${base}.json`, GP().exportarJson(p), 'application/json;charset=utf-8');
  lembrar('gandr.copiaBaixada', String(Date.now()));
  avisarSalvo(salvo, (onde) => `Projeto exportado: ${onde}`);
}

/** Avisa onde o arquivo ficou (no app, o caminho escolhido) ou o erro ao gravar. */
function avisarSalvo(salvo: Promise<string | null>, texto: (onde: string) => string) {
  salvo.then(
    (onde) => onde && aviso(texto(onde)),
    (e) => aviso(`Não foi possível salvar: ${(e as Error)?.message || e}`, 7000),
  );
}

export async function importarProjeto() {
  const f = await escolherArquivo('.zip,.json,application/zip,application/json');
  if (!f) return;
  try {
    const bytes = new Uint8Array(await f.arrayBuffer());
    const p = bytes[0] === 0x50 && bytes[1] === 0x4b ? await GP().importarZip(bytes) : GP().importarJson(new TextDecoder().decode(bytes));
    trocarProjeto(p);
    aviso(`Projeto importado: ${p.nome} (${plural(p.arquivos.length, 'arquivo', 'arquivos')})`);
  } catch (e) {
    aviso(`Não foi possível importar o projeto: ${(e as Error).message}`, 7000);
  }
}

export function mudarEntrada(texto: string) {
  definir({ entrada: texto });
  if (projetoExercicio || !projeto) return;
  projeto.entrada = texto;
  salvarDepois();
}

// ===== editor e verificação ==================================================================

let temporizadorVerificacao: ReturnType<typeof setTimeout> | undefined;

export const ganchosDoEditor: ed.Ganchos = {
  aoMudar(texto) {
    const a = arquivoAtivo();
    if (a) a.texto = texto;
    if (projeto && projeto.temporario && !projetoExercicio) delete projeto.temporario;
    extras = extras.filter((d) => d.proibida || !doAtivo(d));
    aoMudarCodigo({ mudou: true });
  },
  aoMoverCursor(linha, coluna, selecionados) {
    definir({ cursor: { linha, coluna, selecionados } });
    mostrarProblemaDaLinha(linha);
  },
  explicar: (c) => explicarCodigo(c),
  aoMudarParadas: () => contarParadas(),
  aoFlutuar: (f) => definir({ flutuante: f }),
  aoEsc() {
    if (ler().iaResposta?.lugar !== 'Editor') return false;
    fecharResposta();
    return true;
  },
};

// O servidor de linguagem do núcleo (o mesmo do `gandr lsp`) no trabalhador
// auxiliar: sugestões pelo tipo, assinatura, explicação, definição e renomear.
const fonteDoEditor: ed.Semantica = {
  async consultar(metodo, params, texto) {
    const p = atual();
    const a = arquivoAtivo();
    if (!p || !a || ler().carga !== 'pronto') return null;
    const arquivos = p.arquivos.map((x) => (x.nome === a.nome ? { ...x, texto } : x));
    const r = await auxiliar.chamar('lsp', GP().paraVm({ ...p, arquivos }, p.ativo), a.nome, metodo, params);
    if (r && typeof r.erro === 'string') throw new Error(r.erro);
    return r ? r.resultado ?? null : null;
  },
  ativo: () => arquivoAtivo()?.nome || '',
  abrirEm(nome, trecho) {
    if (!abrirAba(nome)) return;
    ed.irPara(trecho.start.line + 1, trecho.start.character + 1, { linha: trecho.end.line + 1, coluna: trecho.end.character + 1 });
  },
  editarArquivo(nome, trocas) {
    const p = atual();
    const arq = p && GP().acharArquivo(p, nome);
    if (!arq) return;
    let st = estados.get(nome);
    if (!st || st.doc.toString() !== arq.texto) st = ed.novoEstado(arq.texto, GP().ehDados(nome));
    st = st.update({ changes: ed.mudancasDe(st.doc, trocas), userEvent: 'input.renomear' }).state;
    estados.set(nome, st);
    arq.texto = st.doc.toString();
    aoMudarCodigo({ mudou: true });
  },
  textoDe(nome) {
    const p = atual();
    return (p && GP().acharArquivo(p, nome)?.texto) ?? null;
  },
  arquivos: () => atual()?.arquivos.map((x) => x.nome) ?? [],
};
ed.ligarSemantica(fonteDoEditor);
// no passo a passo, o mouse parado num nome mostra o valor dele naquele passo
ed.definirAvaliador(async (e) => {
  const v = (await avaliarNoPasso([e]))?.[0];
  return v && v.valor !== undefined ? v.valor : null;
});

/** Um pedido ao servidor de linguagem sobre o arquivo aberto (null: sem resposta). */
export async function consultarLsp(metodo: string, params: object): Promise<any> {
  try {
    return await fonteDoEditor.consultar(metodo, params, ed.texto());
  } catch {
    return null;
  }
}

/** Abre o arquivo do projeto no trecho (o de agora ou outro). */
export function irParaTrecho(nome: string, trecho: ed.IntervaloLsp) {
  fonteDoEditor.abrirEm(nome, trecho);
}

/** Shift+F12 e Alt+Enter do editor, para a paleta. */
const soNoCodigo = (f: () => unknown) => (GP().ehDados(atual().ativo) ? aviso('Isso só funciona em arquivos de código.') : f());
export const encontrarUsos = () => soNoCodigo(() => ed.encontrarUsos());
export const corrigirAqui = () => soNoCodigo(() => ed.corrigirAqui());
/** Envolver com (Ctrl+Alt+T), Refatorar (Ctrl+Alt+Shift+T) e Gerar (Alt+Insert). */
export const acoesAqui = (modo: ed.ModoAcoes) => soNoCodigo(() => ed.acoesAqui(modo));
/** Ctrl+F6: mudar a assinatura da função no cursor. */
export const mudarAssinaturaAqui = () => ed.mudarAssinaturaAqui();
/** Ctrl+Alt+B, Ctrl+H, Ctrl+Alt+H, Ctrl+Shift+F e Ctrl+Shift+R, para a paleta. */
export const irParaImplementacao = () => ed.irParaImplementacao();
export const abrirHierarquia = (modo: 'tipos' | 'chamadas') => ed.abrirHierarquia(modo);
export const buscarEmArquivos = (substituir: boolean) => ed.buscarEmArquivos(substituir);

/** Como consultarLsp, mas o erro do servidor volta como { erro } para o diálogo mostrar. */
export async function consultarLspComErro(metodo: string, params: object): Promise<any> {
  try {
    return await fonteDoEditor.consultar(metodo, params, ed.texto());
  } catch (e) {
    return { erro: String((e as Error)?.message || e) };
  }
}

/** Texto do arquivo aberto agora (para o diálogo saber se o código mudou no meio). */
export const textoDoEditor = () => ed.texto();

/** Aplica no projeto a edição que o servidor devolveu; devolve quantas trocas. */
export const aplicarEdicao = (edit: any) => ed.aplicarEdicaoDoServidor(edit);

ed.ligarMudarAssinatura((posicao) => {
  if (ler().carga !== 'pronto') return;
  definir({ dialogo: { tipo: 'assinatura', posicao, texto: ed.texto() }, paleta: false });
});

/** Estrutura do arquivo (Ctrl+F12) ou símbolos do projeto (Shift duas vezes). */
export function abrirSimbolos(modo: 'arquivo' | 'projeto') {
  if (ler().carga !== 'pronto') return;
  definir({ simbolos: modo, paleta: false });
}

/** Os arquivos como estavam na execução que escreveu a saída mostrada (null: nenhuma). */
let codigoDaSaida: Map<string, string> | null = null;

/** Os arquivos de dados ficam de fora: o próprio programa pode gravar neles. */
const programasDe = (p: Projeto) => p.arquivos.filter((a) => !GP().ehDados(a.nome));

function saidaEhDe(p: Projeto | null) {
  codigoDaSaida = p && new Map(programasDe(p).map((a) => [a.nome, a.texto]));
  if (ler().saidaAntiga) definir({ saidaAntiga: false });
}

function conferirSaida() {
  const p = atual();
  if (!codigoDaSaida || !p || ler().rodando) return;
  const programas = programasDe(p);
  const antiga = programas.length !== codigoDaSaida.size || programas.some((a) => codigoDaSaida!.get(a.nome) !== a.texto);
  if (antiga !== ler().saidaAntiga) definir({ saidaAntiga: antiga });
}

function aoMudarCodigo(o: { troca?: boolean; mudou?: boolean }) {
  versaoCodigo++;
  conferirSaida();
  const p = atual();
  if (p) conferirLeia(p);
  agendarVerificacao(o.troca ? 0 : undefined);
  salvarDepois();
  if (o.mudou && ler().bigO.medidaDe && !ler().bigO.desatualizado) definir((st) => ({ bigO: { ...st.bigO, desatualizado: true } }));
  if (o.mudou && Object.keys(ler().bigO.comparar.medidas).length && !ler().bigO.comparar.desatualizado) {
    definir((st) => ({ bigO: { ...st.bigO, comparar: { ...st.bigO.comparar, desatualizado: true } } }));
  }
  if (o.mudou && ler().rastro) {
    ed.destacarLinha(null);
    definir({ avisoRastro: 'O código mudou. Clique em Passo a passo de novo para ver a versão atual.' });
  }
}

function agendarVerificacao(atraso = 450) {
  clearTimeout(temporizadorVerificacao);
  temporizadorVerificacao = setTimeout(verificarAgora, atraso);
}

function todos() {
  return diagnosticos.concat(extras);
}

function publicarDiagnosticos() {
  const ds = todos();
  definir({ diagnosticos: ds });
  ed.mostrarDiagnosticos(ds.filter(doAtivo));
  mostrarProblemaDaLinha(ler().cursor.linha);
}

function mostrarProblemaDaLinha(linha: number) {
  const daLinha = todos()
    .filter((d) => d.linha && doAtivo(d) && d.linha <= linha && (d.fim ? d.fim.linha : d.linha) >= linha)
    .sort((a, b) => (PESO[b.severidade] || 0) - (PESO[a.severidade] || 0));
  const atualP = ler().problemaDaLinha;
  const novo = daLinha[0] || null;
  if (atualP !== novo) definir({ problemaDaLinha: novo });
}

async function verificarAgora() {
  const versao = versaoCodigo;
  const p = atual();
  if (!p || ler().carga !== 'pronto') return;
  const a = arquivoAtivo();
  const codigo = a ? a.texto : '';
  try {
    const ds: Diagnostico[] = await auxiliar.chamar('verificarProjeto', GP().paraVm(p, p.ativo));
    let proibidas: any[] = [];
    if (exercicioAtual && exercicioAtual.dados.funcoes_proibidas.length) {
      proibidas = await auxiliar.chamar('usosProibidos', codigo, exercicioAtual.dados.funcoes_proibidas);
    }
    if (versao !== versaoCodigo) return; // o código mudou enquanto verificava
    if (ler().painel === 'Complexidade') void listarComplexidade();
    diagnosticos = ds;
    extras = extras
      .filter((d) => !d.proibida)
      .concat(
        proibidas.map((u) => ({
          proibida: true,
          codigo: 'proibida',
          severidade: 'aviso' as const,
          mensagem: `este exercício não permite usar \`${u.nome}\``,
          sugestao: 'resolva o exercício sem usar essa função',
          linha: u.linha,
          coluna: u.coluna,
          fim: u.fim,
        })),
      );
    definir({ exUsos: proibidas });
    publicarDiagnosticos();
    const erros = ds.filter((d) => d.severidade === 'erro' && doAtivo(d)).length;
    const deOutros = ds.filter((d) => d.severidade === 'erro' && !doAtivo(d)).length;
    definir({
      verificacao: {
        texto: (erros === 0 ? 'sem erros' : erros === 1 ? '1 erro' : `${erros} erros`) + (deOutros ? ` (e ${deOutros} em arquivos importados)` : ''),
        tom: erros + deOutros === 0 ? 'bom' : 'ruim',
      },
    });
  } catch (e) {
    definir({ verificacao: { texto: `não foi possível verificar: ${(e as Error).message}`, tom: 'ruim' } });
  }
}

export async function explicarCodigo(codigo: string) {
  try {
    const r = await auxiliar.chamar('explicar', codigo);
    definir({ explicacao: { codigo: r.codigo, titulo: r.titulo || 'código desconhecido', texto: r.explicacao || 'Não há explicação para este código.' } });
    mostrarAba('Problemas');
  } catch (e) {
    aviso(`Não foi possível explicar: ${(e as Error).message}`);
  }
}

// ===== ajuda da IA ===========================================================================

/** O enunciado do exercício aberto, para a IA saber o que não pode resolver. */
function contextoDoExercicio() {
  const ex = exercicioAtual?.dados;
  if (!ex) return {};
  const falhas = (ler().exResultados || [])
    .filter((r) => !r.passou)
    .slice(0, 3)
    .map((r) => `${r.nome}: ${r.erro ? `parou com o erro ${r.erro.codigo}: ${r.erro.mensagem}` : !r.compilou ? 'não compilou' : primeiraDiferenca(r.esperado, r.obtido)}`)
    .join('\n');
  return { enunciado: `${ex.titulo}\n\n${ex.enunciado || ''}`.trim(), testes: falhas };
}

/** "Explicar com IA" embaixo do erro: vai junto o que o Gandr já explicou. */
export async function explicarErroComIa(erro: { codigo: string; mensagem: string; linha?: number; explicacao?: string; sugestao?: string }) {
  if (!iaDisponivel()) return;
  let explicacao = erro.explicacao || '';
  if (!explicacao && /^[EWD]\d{4}$/.test(erro.codigo)) {
    try {
      const r = await auxiliar.chamar('explicar', erro.codigo);
      explicacao = [r.titulo, r.explicacao].filter(Boolean).join('. ');
    } catch {
      /* o núcleo põe a explicação do código sozinho */
    }
  }
  const lugar = ler().painel === 'Exercicio' ? 'Exercicio' : 'Problemas';
  if (lugar === 'Problemas') mostrarAba('Problemas');
  await pedirAjuda('erro', `Erro ${erro.codigo}`, lugar, {
    arquivo: ler().ativo,
    codigo: ed.texto(),
    erro: { codigo: erro.codigo, mensagem: erro.mensagem, linha: erro.linha || 0, explicacao, sugestao: erro.sugestao || '' },
    ...contextoDoExercicio(),
  });
}

/** "Explicar": a seleção do editor (o botão junto dela, Alt+E, o rodapé ou a paleta). A resposta abre num balão ao lado do trecho. */
export async function explicarTrechoComIa() {
  if (!iaDisponivel()) return;
  const s = ed.selecao();
  if (!s || !s.texto.trim()) {
    aviso('Selecione no editor o trecho que você quer entender.');
    return;
  }
  const linhas = s.texto.split('\n').length;
  ed.ancorarSelecao();
  await pedirAjuda('trecho', linhas > 1 ? `Trecho das linhas ${s.linha} a ${s.linha + linhas - 1}` : `Trecho da linha ${s.linha}`, 'Editor', {
    arquivo: ler().ativo,
    codigo: ed.texto(),
    trecho: s.texto,
    ...contextoDoExercicio(),
  });
}

/** "Pedir uma dica" no painel do exercício: o próximo passo, sem a resposta. */
export async function pedirDica() {
  if (!iaDisponivel() || !exercicioAtual) return;
  await pedirAjuda('dica', 'Dica', 'Exercicio', { arquivo: ler().ativo, codigo: ed.texto(), ...contextoDoExercicio() });
}

export function irPara(linha: number, coluna?: number, fim?: { linha: number; coluna: number }, arquivo?: string) {
  if (arquivo && !abrirAba(arquivo)) return;
  definir({ visao: 'codigo' });
  ed.irPara(linha, coluna, fim);
}

// ===== painéis ===============================================================================

export function mostrarAba(nome: Aba) {
  const chave = semAcentos(nome) as Aba;
  if (!ABAS.includes(chave)) return;
  if (chave !== 'Exercicio' && ler().preferencias.painel !== chave) mudarPreferencias({ painel: chave });
  definir({ painel: chave, visao: 'painel' });
  if (chave === 'Diagramas') desenharDiagrama();
  if (chave === 'Terminal') abrirTerminal();
  if (chave === 'Mesa') void carregarMesa();
  if (chave === 'Fluxo') void carregarFluxo();
  if (chave === 'Complexidade') void listarComplexidade();
}

// ===== execução ==============================================================================

function situacao(texto: string, tom: '' | 'bom' | 'ruim' = '') {
  definir({ situacao: { texto, tom } });
}

function definirRodando(sim: boolean, texto?: string, tom: '' | 'bom' | 'ruim' = '') {
  definir({ rodando: sim });
  if (texto !== undefined) situacao(texto, tom);
}

let esperaEntrada: ((v: string | null | typeof PAROU) => void) | null = null;
const PAROU = Symbol('parou');

/** A saída do programa, inteira e fora do React (o terminal lê daqui). */
export const saidaDoPrograma = new BufferSaida();
let avisoPendente = 0;
/** Avisa o terminal no próximo quadro (no máximo um aviso por quadro). */
function avisarSaida() {
  if (avisoPendente) return;
  const quadro = typeof requestAnimationFrame === 'function' ? requestAnimationFrame : (f: () => void) => setTimeout(f, 16);
  avisoPendente = quadro(() => {
    avisoPendente = 0;
    definir({ saidaVersao: saidaDoPrograma.versao });
  }) as unknown as number || 1;
}

function acrescentarSaida(t: Trecho) {
  saidaDoPrograma.trechos([t]);
  avisarSaida();
}

function definirSaida(trechos: Trecho[]) {
  saidaDoPrograma.limpar();
  saidaDoPrograma.trechos(trechos);
  definir({ saidaVersao: saidaDoPrograma.versao });
}

function trechosDe(r: any): Trecho[] {
  if (r.transmitido) return [];
  if (r.trechos && r.trechos.some((t: Trecho) => t.tipo === 'entrada' || t.tipo === 'figura')) return r.trechos;
  if (r.figuras && r.figuras.length) return GD().pedacosDaSaida(r.saida, r.figuras);
  return r.saida ? [{ tipo: 'saida', texto: r.saida }] : [];
}

function pedirRespostaAoAluno() {
  definir({ pedindoEntrada: true });
  situacao('O programa está esperando você digitar uma linha.');
  return new Promise<string | null | typeof PAROU>((resolver) => {
    esperaEntrada = resolver;
  });
}

export function responderAoPrograma(valor: string | null | typeof PAROU) {
  if (!esperaEntrada) return;
  const r = esperaEntrada;
  esperaEntrada = null;
  definir({ pedindoEntrada: false });
  if (valor !== PAROU) situacao('Executando...');
  r(valor);
}

interface ArquivoMudado {
  nome: string;
  /** null: o programa apagou o arquivo. */
  texto: string | null;
}

/** Pedaço com os arquivos que o programa mudou até aquele ponto (crates/gandr_web, entrada_web.rs). */
const PEDACO_ARQUIVOS = 3;
let arquivosDaExecucao: ArquivoMudado[] = [];

/**
 * Põe no projeto o que o programa gravou ou apagou com o módulo `arquivos`. É feito uma vez, quando
 * a execução acaba ou é parada: com perguntas, o programa pode rodar de novo desde o começo.
 */
function receberArquivos(p: Projeto) {
  const mudados = arquivosDaExecucao;
  arquivosDaExecucao = [];
  if (!mudados.length) return;
  const aberto = p === atual();
  if (aberto) guardarEstadoAba();
  const novos: string[] = [];
  for (const { nome, texto } of mudados) {
    const a = GP().acharArquivo(p, nome);
    if (texto === null) {
      if (!a) continue;
      p.arquivos.splice(p.arquivos.indexOf(a), 1);
      if (p.ativo === nome) p.ativo = p.principal;
    } else if (a) a.texto = texto;
    else {
      p.arquivos.push({ nome, texto });
      novos.push(nome);
    }
    if (aberto) estados.delete(nome);
  }
  if (p !== projetoExercicio) delete p.temporario;
  if (aberto) {
    if (!mudados.some((m) => m.nome === ler().ativo)) publicarProjeto();
    else carregarAtivo(true);
    salvarAgora();
  } else if (p !== projetoExercicio) salvarMarcado(p);
  if (novos.length) aviso(`${novos.length === 1 ? 'Arquivo criado' : 'Arquivos criados'} pelo programa: ${novos.join(', ')}`);
}

// A saída chega aos pedaços enquanto o programa roda e vai direto para o
// buffer; cada nova execução (inclusive as repetições do modo 'reexecutar')
// recomeça do zero.
const aoPedaco = (tipo: number, texto: string) => {
  if (tipo === PEDACO_ARQUIVOS) {
    arquivosDaExecucao = JSON.parse(texto);
    return;
  }
  saidaDoPrograma.pedaco(tipo, texto);
  avisarSaida();
};

async function rodarInterativo(p: Projeto, entrada: string, opcoes: Record<string, unknown>) {
  saidaDoPrograma.limpar();
  avisarSaida();
  const r = await execucao.chamar('executarInterativo', GP().paraVm(p), entrada, limiteDaExecucao(), { ...opcoes, aoPedaco });
  arquivosDaExecucao = r.arquivos || [];
  return r;
}

async function executarComPerguntas(p: Projeto, entrada: string, perguntar: boolean) {
  const opcoes = { semente: Math.floor(Math.random() * 2 ** 52), relogio: Date.now(), respostas: [] as string[] };
  if (!perguntar) return rodarInterativo(p, entrada, { ...opcoes, modo: 'nenhum' });
  if (ENTRADA_BLOQUEANTE) {
    // o eco do que o aluno digita vem do núcleo, na ordem certa
    execucao.aoPedirEntrada = async (m) => {
      if (m.saida) acrescentarSaida({ tipo: 'saida', texto: m.saida });
      const linha = await pedirRespostaAoAluno();
      if (linha === PAROU) return;
      execucao.responderEntrada(linha);
    };
    try {
      return await rodarInterativo(p, entrada, { ...opcoes, modo: 'bloquear' });
    } finally {
      execucao.aoPedirEntrada = null;
    }
  }
  for (;;) {
    const r = await rodarInterativo(p, entrada, { ...opcoes, modo: 'reexecutar' });
    if (!r.falta_entrada) return r;
    const linha = await pedirRespostaAoAluno();
    if (linha === PAROU) {
      const erro: ErroParado = new Error('parado');
      erro.parado = true;
      throw erro;
    }
    if (linha === null) return rodarInterativo(p, entrada, { ...opcoes, modo: 'nenhum' });
    opcoes.respostas.push(linha);
  }
}

function caixaDeExecucao(r: any): CaixaDeErro {
  return { tipo: 'execucao', erro: r.erro, diagnosticos: r.diagnosticos || [] };
}

function marcarErroDeExecucao(r: any) {
  extras = extras.filter((d) => d.proibida);
  if (r.erro && r.erro.linha) {
    const d = (r.diagnosticos || []).find((x: Diagnostico) => x.codigo === r.erro.codigo && x.linha);
    if (d) extras.push({ ...d, execucao: true });
  }
  publicarDiagnosticos();
}

export async function executar() {
  if (ler().rodando) return;
  salvarAgora();
  void atualizarClasses();
  const p = atual();
  const entrada = ler().entrada;
  mostrarAba('Saida');
  saidaDoPrograma.limpar();
  saidaEhDe(p);
  definir((s) => ({ saidaVersao: saidaDoPrograma.versao, caixaErro: null, saidaAvisos: [], execucaoId: s.execucaoId + 1 }));
  definirRodando(true, 'Executando...');
  arquivosDaExecucao = [];
  const inicio = performance.now();
  try {
    const r = await executarComPerguntas(p, entrada, ler().preferencias.entradaInterativa !== false);
    const ms = Math.round(performance.now() - inicio);
    const trechos = trechosDe(r);
    if (trechos.length) saidaDoPrograma.trechos(trechos);
    if (!r.compilou) {
      definir({ caixaErro: { tipo: 'compilacao', erros: (r.diagnosticos || []).filter((d: Diagnostico) => d.severidade === 'erro') } });
      definirRodando(false, 'O programa tem erros.', 'ruim');
    } else if (r.erro) {
      definir({ caixaErro: caixaDeExecucao(r) });
      definirRodando(false, `O programa parou com um erro (${tempo(ms)}).`, 'ruim');
    } else {
      if (saidaDoPrograma.vazio) {
        saidaDoPrograma.escrever('(o programa não escreveu nada)');
        void avisarLinhasSemEfeito(p);
      }
      const linhas = saidaDoPrograma.linhas;
      definirRodando(false, `Terminou sem erros em ${tempo(ms)}${linhas > 1 ? `, ${linhas.toLocaleString('pt-BR')} linhas` : ''}.`, 'bom');
    }
    definir({ saidaVersao: saidaDoPrograma.versao });
    marcarErroDeExecucao(r);
    turma.aposExecucao(r);
  } catch (e) {
    const mensagem = (e as Error).message;
    if ((e as ErroParado).parado) definirRodando(false, 'Execução interrompida.');
    else if (/^faltou memória/.test(mensagem)) {
      // a memória acabou de um jeito que nem o Gandr conseguiu parar na linha certa
      definir({ caixaErro: { tipo: 'execucao', erro: { codigo: 'E3023', mensagem }, diagnosticos: [] } });
      definirRodando(false, 'O programa parou: faltou memória.', 'ruim');
    } else definirRodando(false, `Falha: ${mensagem}`, 'ruim');
  } finally {
    responderAoPrograma(PAROU);
    receberArquivos(p);
  }
}

/** O programa rodou e não escreveu nada: as linhas que calculam um valor e o jogam fora costumam ser o motivo. */
async function avisarLinhasSemEfeito(p: Projeto) {
  const id = ler().execucaoId;
  try {
    const ds: Diagnostico[] = await auxiliar.chamar('verificarProjeto', GP().paraVm(p));
    if (ler().execucaoId === id) definir({ saidaAvisos: ds.filter((d) => d.codigo === 'W0117' && d.linha).slice(0, 3) });
  } catch {
    // sem a verificação, a aba Problemas continua mostrando o aviso
  }
}

/** O botão Corrigir do aviso: leva à linha e abre as correções dela. */
export function corrigirNaLinha(d: Diagnostico) {
  if (!d.linha) return;
  irPara(d.linha, d.coluna || 1, undefined, d.arquivo);
  setTimeout(() => ed.corrigirAqui(), 60);
}

function tempo(ms: number) {
  return ms < 10000 ? `${ms} ms` : `${(ms / 1000).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} s`;
}

export function limparSaida() {
  definirSaida([]);
  saidaEhDe(null);
  definir({ caixaErro: null, saidaAvisos: [] });
}

export function parar() {
  responderAoPrograma(PAROU);
  execucao.reiniciar();
  definirRodando(false, 'Execução interrompida.');
  aviso('Programa parado.');
}

// ===== passo a passo =========================================================================

interface Gravacao {
  saida?: string;
  erro?: any;
  truncado?: boolean;
}

function passoFinal(r: Gravacao, ultimo: any) {
  const escrito = (r.saida || '').slice((ultimo.saida || '').length).replace(/\n$/, '');
  const fatos: string[] = [];
  if (escrito) {
    const curto = escrito.length > 60 ? escrito.slice(0, 60) + '…' : escrito;
    fatos.push(`escreveu "${curto.replace(/\n/g, '⏎')}"`);
  }
  if (r.erro) fatos.push(`o programa parou com o erro ${r.erro.codigo}: ${r.erro.mensagem}`);
  else if (r.truncado) fatos.push('o passo a passo chegou ao limite de passos, mas o programa rodou até o fim');
  else fatos.push('o programa terminou');
  const lugar = lugarDoPasso(ultimo);
  // o último passo gravado pode ser o de uma função da biblioteca, que já voltou
  let quadros = ultimo.quadros || [];
  if (!r.erro && !r.truncado) while (quadros.length > 1 && quadros[quadros.length - 1].biblioteca) quadros = quadros.slice(0, -1);
  return {
    ...ultimo,
    quadros,
    fim: true,
    passo: (ultimo.passo ?? 0) + 1,
    linha: r.erro && r.erro.linha ? r.erro.linha : lugar.linha,
    arquivo: r.erro?.arquivo || lugar.arquivo,
    biblioteca: undefined,
    saida: r.saida || '',
    explicacao: `linha ${lugar.linha}: ${fatos.join('; ')}`,
  };
}

// Os passos ficam no núcleo, no trabalhador de execução; a página guarda só
// os que já pediu. Cada pedido traz uma janela em volta do passo, para andar
// com as setas sem esperar, e só o último passo pedido é carregado: arrastar
// a barra num programa de milhões de passos não enfileira pedidos.
const PASSOS_POR_PEDIDO = 64;
const MAXIMO_GUARDADOS = 4096;
let gravacao: (Gravacao & { id: number }) | null = null;
let idGravacao = 0;
const guardados = new Map<number, any>();
let pedindoPassos = false;

function guardar(k: number, passo: any) {
  guardados.delete(k);
  guardados.set(k, passo);
  if (guardados.size > MAXIMO_GUARDADOS) guardados.delete(guardados.keys().next().value as number);
}

/** O passo `k` já carregado (o último, o final, é montado aqui). */
function passoGuardado(k: number): any | undefined {
  const r = ler().rastro;
  if (!r || !gravacao || k < 0) return undefined;
  if (k === r.gravados) {
    const ultimo = guardados.get(k - 1);
    return ultimo ? passoFinal(gravacao, ultimo) : undefined;
  }
  return guardados.get(k);
}

/** O passo com que `k` se compara: o anterior ou, depois de uma chamada à biblioteca, o último do aluno. */
function passoAntesDe(k: number): number {
  const p = guardados.get(k);
  return p && !p.biblioteca && typeof p.anterior === 'number' ? p.anterior : k - 1;
}

/** Onde o passo está no projeto. Dentro da biblioteca, que não é um arquivo do aluno, vale a linha que a chamou. */
export function lugarDoPasso(p: any): { linha: number; arquivo: string } {
  if (!p.biblioteca) return { linha: p.linha, arquivo: p.arquivo };
  const q = [...(p.quadros || [])].reverse().find((x: any) => !x.biblioteca);
  return q ? { linha: q.linha, arquivo: q.arquivo } : { linha: 0, arquivo: '' };
}

function gravacaoPerdida() {
  pararReproducao();
  definir({ avisoRastro: 'O passo a passo foi interrompido. Clique em Passo a passo de novo.' });
}

/** Pede ao núcleo a janela que cobre o passo pedido, se faltar. */
/** Um vetor grande vem inteiro só no primeiro passo do pedido; nos outros, vem o que mudou. */
function completarVetores(passos: any[]) {
  for (let i = 1; i < passos.length; i++) {
    const montao = passos[i].montao || {};
    for (const id in montao) {
      const { muda, tamanho } = montao[id];
      if (!muda) continue;
      const velho = passos[i - 1].montao[id];
      if (!muda.length && velho.itens.length === tamanho) {
        montao[id] = velho;
        continue;
      }
      const itens = velho.itens.slice(0, tamanho);
      for (const [k, v] of muda) itens[k] = v;
      montao[id] = { tipo: 'vetor', itens };
    }
  }
}

async function carregarPassos() {
  if (pedindoPassos) return;
  pedindoPassos = true;
  try {
    for (;;) {
      const r = ler().rastro;
      if (!r) return;
      const k = ler().passo;
      const precisa = [k, k - 1].filter((x) => x >= 0 && x < r.gravados && !guardados.has(x));
      if (k === r.gravados && !guardados.has(k - 1)) precisa.push(k - 1);
      const antes = passoAntesDe(k);
      if (antes >= 0 && antes < r.gravados && !guardados.has(antes)) precisa.push(antes);
      if (!precisa.length) {
        mostrarPassoGuardado();
        return;
      }
      const alvo = Math.min(...precisa);
      // andando para trás, a janela fica antes do passo; para a frente, depois
      const paraTras = guardados.has(alvo + 1) || guardados.has(alvo + 2);
      const de = paraTras ? Math.max(0, alvo - PASSOS_POR_PEDIDO + 2) : alvo;
      const id = r.id;
      let resposta: any;
      try {
        resposta = await execucao.chamar('viagemPassos', de, PASSOS_POR_PEDIDO);
      } catch (e) {
        if (ler().rastro?.id === id) gravacaoPerdida();
        return;
      }
      if (ler().rastro?.id !== id) return;
      const passos = Array.isArray(resposta.passos) ? resposta.passos : [];
      if (!passos.length) return;
      completarVetores(passos);
      for (const p of passos) guardar(p.passo, p);
    }
  } finally {
    pedindoPassos = false;
  }
}

function mostrarPassoGuardado() {
  const n = ler().passo;
  const passo = passoGuardado(n);
  if (!passo) return;
  definir({ passoVisto: passo, passoAntes: n > 0 ? passoGuardado(passo.fim ? n - 1 : passoAntesDe(n)) ?? null : null });
  if (ler().painel === 'Fluxo') void carregarFluxo();
  const { linha, arquivo } = lugarDoPasso(passo);
  if (arquivo && arquivo !== atual().ativo) abrirAba(arquivo, true);
  arquivoDestacado = arquivo || atual().ativo;
  if (!ler().avisoRastro.startsWith('O código mudou')) ed.destacarLinha(linha || null);
}

function limparMemoria() {
  pararReproducao();
  gravacao = null;
  guardados.clear();
  definir({ rastro: null, passo: 0, passoVisto: null, passoAntes: null, mesa: null, avisoRastro: '', fluxo: null, registros: [] });
  ed.destacarLinha(null);
}

/** Roda o programa gravando cada passo. Nada quando ele não compila ou a gravação para. */
async function gravarPassos(entrada = ler().entrada, semente?: number): Promise<{ total: number; saida: string; erro: any; truncado: boolean } | null> {
  salvarAgora();
  const p = atual();
  definirRodando(true, 'Preparando o passo a passo...');
  definir({ avisoRastro: '' });
  try {
    const r = await execucao.chamar('viagemGravar', GP().paraVm(p), entrada, 0, semente);
    if (!r.compilou) {
      mostrarAba('Saida');
      definirSaida([]);
      definir({ caixaErro: { tipo: 'compilacao', erros: (r.diagnosticos || []).filter((d: Diagnostico) => d.severidade === 'erro') } });
      definirRodando(false, 'O programa tem erros.', 'ruim');
      limparMemoria();
      return null;
    }
    limparMemoria();
    saidaEhDe(p);
    definir({ saidaAvisos: [] });
    definirSaida(r.saida ? [{ tipo: 'saida', texto: r.saida }] : []);
    definir({ caixaErro: r.erro ? caixaDeExecucao(r) : null });
    marcarErroDeExecucao(r);
    const gravados = Number(r.total) || 0;
    const id = ++idGravacao;
    gravacao = { id, saida: r.saida, erro: r.erro, truncado: r.truncado };
    definir({
      rastro: { id, total: gravados ? gravados + 1 : 0, primeiro: Number(r.primeiro) || 0, saida: r.saida, erro: r.erro, truncado: r.truncado, gravados },
      passo: 0,
      avisoRastro: r.truncado ? `O passo a passo mostra só os primeiros ${gravados.toLocaleString('pt-BR')} passos. Para ver até o fim, use uma entrada menor.` : '',
    });
    if (gravados) irParaPasso(Number(r.primeiro) || 0);
    else aviso('O programa não tem passos para mostrar.');
    definirRodando(false, `Passo a passo pronto, com ${gravados.toLocaleString('pt-BR')} passos. Use as setas para avançar e voltar.`);
    return { total: gravados, saida: r.saida || '', erro: r.erro, truncado: !!r.truncado };
  } catch (e) {
    if ((e as ErroParado).parado) definirRodando(false, 'Passo a passo interrompido.');
    else definirRodando(false, `Falha: ${(e as Error).message}`, 'ruim');
    return null;
  }
}

export async function passoAPasso() {
  if (ler().rodando || !(await gravarPassos())) return;
  const painel = ler().painel;
  if (painel === 'Mesa') carregarMesa();
  else if (painel !== 'Fluxo') mostrarAba('Memoria');
}

/** O arquivo com o modo imersivo só baixa quando alguém vai usar. */
export const prepararAssistir = () => void Promise.all([import('./imersivo/abrir'), import('./explicar/abrir')]).catch(() => {});

/** Grava a execução e mostra o algoritmo acontecendo, em tela cheia. */
let perguntaDoNavegador = '';

/** Mostra na janela o pedido de um editor aberto no navegador, com o código que aparece lá. */
async function perguntarDoNavegador(p: { pergunta: string; codigo: string; origem: string }) {
  if (!p.codigo) {
    if (perguntaDoNavegador === p.pergunta) definir({ confirmacao: null });
    return;
  }
  ler().confirmacao?.resolver(false);
  perguntaDoNavegador = p.pergunta;
  const permitir = await confirmar(
    `Permitir o navegador? Código ${p.codigo}`,
    `O editor aberto no navegador, em ${p.origem.replace(/^https?:\/\//, '')}, pediu para usar as suas contas do ChatGPT e do Claude por este Gandr. Permita só se o mesmo código estiver na página. A sua senha não vai para lá.`,
    'Permitir', false, 'Não permitir',
  );
  perguntaDoNavegador = '';
  if (!(await responderNavegador(p.pergunta, permitir)) && permitir) aviso('O pedido expirou. Clique em Conectar de novo no navegador.', 5000);
  else if (permitir) aviso('Navegador conectado. Para desfazer, abra Preferências, Ajuda da IA.', 5000);
}

/** Fecha a cena do Assistir que está aberta. */
let fecharCena: (() => void) | null = null;

export async function assistir() {
  if (ler().rodando || ler().assistindo) return;
  const p = atual();
  // o botão apaga enquanto grava, e o foco sai dele
  const voltarPara = document.activeElement as HTMLElement | null;
  const baixar = Promise.all([import('./imersivo/abrir'), import('./explicar/abrir')]).then(([a, b]) => ({ ...a, ...b })).catch(() => null);
  const semente = Math.floor(Math.random() * 2 ** 52);
  const r = await gravarPassos(ler().entrada, semente);
  if (!r?.total) return;
  const m = await baixar;
  if (!m) return aviso('Não foi possível baixar o Assistir. Confira a internet e tente de novo.');
  const arquivos = Object.fromEntries(p.arquivos.map((a) => [a.nome, a.texto]));
  const fonte = (g: typeof r, entrada: string): Fonte =>
    m.fonteDe((de, quantos) => execucao.chamar('viagemCenas', de, quantos), g, arquivos[p.principal] ?? '', arquivos, async (linha) => {
      // roda de novo com mais uma resposta e a mesma sorte: até o `leia`, é a mesma execução
      const mais = `${entrada && !entrada.endsWith('\n') ? `${entrada}\n` : entrada}${linha}\n`;
      const g = await gravarPassos(mais, semente);
      if (!g) return null;
      id = ler().rastro!.id;
      return fonte(g, mais);
    });
  let id = ler().rastro!.id;
  // na prova, e quando o professor não deixa, a cena abre sem o painel de explicar
  const explicar = ler().iaProva || ler().exercicio?.ia === 'nada' ? undefined : m.explicar(contextoDoExercicio);
  definir({ assistindo: true });
  const cena = m.abrirPalco(document.body, p.nome, fonte(r, ler().entrada), {
    tema: ler().tema,
    menosMovimento: ler().preferencias.reduzirAnimacoes,
    explicar,
    origens: (linha, arquivo) => (!arquivo || arquivo === atual().ativo ? ed.lugaresDosValores(linha) : []),
    aoSair: ({ passo, fim }) => {
      definir({ assistindo: false });
      fecharCena = null;
      // o editor fica na linha em que a cena parou
      const r = ler().rastro;
      if (r?.id === id) irParaPasso(fim ? r.gravados : passo);
      voltarPara?.focus?.({ preventScroll: true });
    },
  });
  fecharCena = () => cena.fechar();
}

export function irParaPasso(i: number) {
  const r = ler().rastro;
  if (!r || !r.total) return;
  const n = Math.max(0, Math.min(Math.round(i), r.total - 1));
  definir({ passo: n });
  if (passoGuardado(n) && (n === 0 || (passoGuardado(n - 1) && passoGuardado(passoAntesDe(n))))) mostrarPassoGuardado();
  else void carregarPassos();
}

/**
 * Anda `d` passos no código do aluno. Os passos de dentro da biblioteca
 * escrita em Gandr (`fila.enfileirar(3)`) contam como um só: o código dela
 * não está na tela. Arrastar a barra ainda para em qualquer passo.
 */
export function andarPasso(d: number) {
  const r = ler().rastro;
  let k = ler().passo;
  if (!r) return;
  for (let i = 0; i < Math.abs(d); i++) {
    const p = guardados.get(d > 0 || k < r.gravados ? k : k - 1);
    if (d > 0) k = p ? p.proximo ?? r.gravados : k + 1;
    // o passo final não é de linha nenhuma: antes dele vem o último do aluno
    else if (k >= r.gravados) k = p?.biblioteca ? p.anterior ?? r.primeiro : k - 1;
    else k = p ? p.anterior ?? r.primeiro : k - 1;
  }
  irParaPasso(k);
}

let relogioReproducao: ReturnType<typeof setInterval> | undefined;
export function pararReproducao() {
  clearInterval(relogioReproducao);
  relogioReproducao = undefined;
  if (ler().tocando) definir({ tocando: false });
}

/**
 * Anda sozinho pelos passos, como um vídeo, na velocidade das preferências.
 * Para numa linha marcada (clique na calha do editor ou F9) e depois de um
 * `pausar()`, como o botão Próxima parada.
 */
export function alternarReproducao() {
  if (ler().tocando) return pararReproducao();
  const r = ler().rastro;
  if (!r) return;
  if (ler().passo >= r.total - 1) irParaPasso(r.primeiro);
  definir({ tocando: true });
  // a próxima parada é procurada uma vez, no começo; quem marca uma linha
  // durante a reprodução vê o efeito ao apertar Reproduzir de novo
  let parada: { passo: number; motivo: string; mensagem?: string } | null = null;
  const id = r.id;
  void execucao
    .chamar('viagemProcurar', ler().passo, false, paradasMarcadas())
    .then((p: any) => {
      if (ler().rastro?.id !== id) return;
      guardarRegistros(p.registros);
      if (typeof p.passo === 'number' && (p.motivo === 'linha' || p.motivo === 'pausar' || p.motivo === 'erro')) parada = p;
    })
    .catch(() => {});
  relogioReproducao = setInterval(() => {
    const rr = ler().rastro;
    if (!rr || ler().passo >= rr.total - 1) return pararReproducao();
    andarPasso(1);
    if (parada && ler().passo >= parada.passo) {
      pararReproducao();
      avisoDeParada(parada.motivo === 'erro' ? fraseDeErro(parada) : FRASES_DE_PARADA[parada.motivo], parada.motivo === 'erro' ? 6000 : 2500);
    }
  }, Math.round(1000 / ler().preferencias.velocidade));
}

const FRASES_DE_PARADA: Record<string, string> = {
  linha: 'Parou numa linha marcada.',
  pausar: 'Parou depois do pausar().',
  inicio: 'Nenhuma parada antes deste passo.',
};

const fraseDeErro = (p: { mensagem?: string }) => `Parou porque ${p.mensagem || 'a condição da parada não pôde ser avaliada'}.`;

export function mudarVelocidade(v: number) {
  mudarPreferencias({ velocidade: v });
}

// ===== paradas (linhas marcadas) =============================================================

/** As paradas de todos os arquivos do projeto, com condição, passagem e registro. */
export function paradasMarcadas(): ({ linha: number; arquivo: string } & ed.OpcoesParada)[] {
  const p = atual();
  if (!p) return [];
  const ativo = ed.editor()?.state;
  const r: ({ linha: number; arquivo: string } & ed.OpcoesParada)[] = [];
  for (const a of p.arquivos) {
    const st = a.nome === p.ativo ? ativo : estados.get(a.nome);
    if (st) for (const parada of ed.paradasComOpcoesDe(st)) r.push({ ...parada, arquivo: a.nome });
  }
  return r;
}

/** Abre o editor da parada da linha do cursor (o mesmo que Shift+F9). */
export function editarParadaDoCursor() {
  ed.editarParada();
}

/**
 * Guarda as mensagens dos pontos de registro que a procura passou (as do
 * mesmo passo não se repetem), para a aba Saída mostrar.
 */
function guardarRegistros(lista: unknown) {
  if (!Array.isArray(lista) || !lista.length) return;
  const vistos = new Set(ler().registros.map((r) => `${r.passo}\t${r.texto}`));
  const novos = lista
    .filter((r: any) => typeof r?.passo === 'number' && typeof r?.texto === 'string')
    .map((r: any) => ({ passo: r.passo as number, texto: r.texto as string }))
    .filter((r) => !vistos.has(`${r.passo}\t${r.texto}`));
  if (novos.length) definir({ registros: [...ler().registros, ...novos].sort((a, b) => a.passo - b.passo).slice(-2000) });
}

/** Troca as expressões do painel de observação (e guarda para a próxima vez). */
export function mudarObservar(lista: string[]) {
  const l = lista.slice(0, 50);
  definir({ observar: l });
  lembrar('gandr.observar', JSON.stringify(l));
}

/** O valor de cada expressão no passo atual (para a observação e o valor sob o mouse). */
export async function avaliarNoPasso(expressoes: string[]): Promise<{ expressao: string; valor?: string; erro?: string }[] | null> {
  const r = ler().rastro;
  if (!r || !r.total || !expressoes.length) return null;
  try {
    const res: any = await execucao.chamar('viagemAvaliar', ler().passo, expressoes);
    if (ler().rastro?.id !== r.id || !Array.isArray(res?.valores)) return null;
    return res.valores;
  } catch {
    return null;
  }
}

/** Um pedaço da conta da linha: o texto dele, com os valores no lugar dos nomes, e quanto deu. */
export interface ParteDaConta {
  texto: string;
  com?: string;
  valor: string;
}

export interface ContaDaLinha {
  linha: number;
  arquivo: string;
  partes: ParteDaConta[];
}

/** As contas do que acabou de rodar no passo, pedaço por pedaço, na ordem em que o Gandr calculou. */
export async function contasDoPasso(passo: number): Promise<ContaDaLinha[]> {
  const r = ler().rastro;
  if (!r || !r.total || passo < 1) return [];
  try {
    const res: any = await execucao.chamar('viagemPartes', passo);
    return ler().rastro?.id === r.id && Array.isArray(res?.contas) ? res.contas : [];
  } catch {
    return [];
  }
}

function contarParadas() {
  const n = paradasMarcadas().length;
  if (n !== ler().paradas) definir({ paradas: n });
}

/** Liga ou desliga a parada da linha do cursor (o mesmo que F9). */
export function alternarParadaDoCursor() {
  ed.alternarParada();
  ed.focar();
}

let procurando = false;
/**
 * Vai à próxima parada (ou à anterior): uma linha marcada ou o passo depois de
 * um `pausar()`. Sem parada no caminho, vai ao fim (ou ao começo).
 */
export async function irParaParada(paraTras: boolean) {
  const r = ler().rastro;
  if (!r || !r.total || procurando) return;
  pararReproducao();
  procurando = true;
  try {
    const id = r.id;
    const p: any = await execucao.chamar('viagemProcurar', ler().passo, paraTras, paradasMarcadas());
    if (ler().rastro?.id !== id || typeof p.passo !== 'number') return;
    guardarRegistros(p.registros);
    const alvo = p.motivo === 'fim' ? r.total - 1 : p.passo;
    irParaPasso(alvo);
    const fim = paradasMarcadas().length
      ? 'Nenhuma parada até o fim do programa.'
      : 'Fim do programa. Para parar no meio, clique ao lado do número da linha ou use F9.';
    const frase = p.motivo === 'fim' ? fim : p.motivo === 'erro' ? fraseDeErro(p) : FRASES_DE_PARADA[p.motivo];
    if (frase) avisoDeParada(frase, p.motivo === 'fim' || p.motivo === 'erro' ? 5000 : 2500);
  } catch {
    if (ler().rastro?.id === r.id) gravacaoPerdida();
  } finally {
    procurando = false;
  }
}

// ===== fluxograma vivo =======================================================================

let pedindoFluxo = false;

/** Carrega o quadro de fluxogramas do passo atual (um pedido por vez; o último vale). */
export async function carregarFluxo() {
  if (pedindoFluxo) return;
  pedindoFluxo = true;
  try {
    for (;;) {
      const r = ler().rastro;
      if (!r || !r.gravados) return;
      const passo = ler().passo;
      const f = ler().fluxo;
      if (f && f.rastro === r.id && f.passo === passo && !f.erro) return;
      // os desenhos não mudam durante a gravação: só os números vêm de novo
      const antes = new Map<string, string>();
      if (f && f.rastro === r.id) for (const k of f.cartoes) if (k.svg) antes.set(k.chave, k.svg);
      let j: any;
      try {
        j = await execucao.chamar('viagemFluxos', passo, [...antes.keys()]);
      } catch {
        if (ler().rastro?.id === r.id) gravacaoPerdida();
        return;
      }
      if (ler().rastro?.id !== r.id) return;
      if (j.erro) {
        definir({ fluxo: { rastro: r.id, passo, ativa: '', pilha: [], cartoes: [], erro: String(j.erro) } });
        if (ler().passo === passo) return;
        continue;
      }
      const cartoes: CartaoFluxo[] = (j.fluxos || []).map((k: any) => {
        let svg = antes.get(k.chave) || '';
        if (typeof k.svg === 'string') {
          try {
            svg = svgSeguro(k.svg);
          } catch {
            svg = '';
          }
        }
        return {
          chave: String(k.chave),
          titulo: String(k.titulo || k.chave),
          svg,
          nos: k.nos || [],
          arestas: k.arestas || [],
          atual: typeof k.atual === 'number' ? k.atual : null,
          esperando: Array.isArray(k.esperando) ? k.esperando : [],
          erro: k.erro ? String(k.erro) : '',
        };
      });
      definir({
        fluxo: {
          rastro: r.id,
          passo,
          ativa: String(j.ativa || ''),
          pilha: (j.pilha || []).map((d: any) => ({ chave: String(d.chave), no: typeof d.no === 'number' ? d.no : null, vezes: Number(d.vezes) || 1 })),
          cartoes,
          erro: '',
        },
      });
    }
  } finally {
    pedindoFluxo = false;
  }
}

// ===== teste de mesa =========================================================================

const LINHAS_POR_PEDIDO_MESA = 200;
/** Linhas mostradas na tabela; o resto vai no CSV. */
export const MAXIMO_LINHAS_MESA = 5000;

/** Carrega as primeiras linhas do teste de mesa (ou as próximas). */
export async function carregarMesa(mais = false) {
  const r = ler().rastro;
  if (!r || !r.gravados) return;
  let m = ler().mesa;
  if (m && m.rastro !== r.id) m = null;
  if (m && (m.carregando || (mais ? m.proximo === null : true))) return;
  if (m && m.linhas.length >= MAXIMO_LINHAS_MESA) return;
  const de = m ? m.proximo ?? 0 : 0;
  const base = m || { rastro: r.id, linhas: [], colunas: [], proximo: 0, carregando: false };
  definir({ mesa: { ...base, carregando: true } });
  try {
    const resposta = await execucao.chamar('viagemMesa', de, LINHAS_POR_PEDIDO_MESA);
    const atualM = ler().mesa;
    if (!atualM || atualM.rastro !== r.id) return;
    const linhas = atualM.linhas.concat(resposta.linhas || []);
    const colunas = atualM.colunas.slice();
    for (const l of resposta.linhas || []) for (const v of l.valores) if (!colunas.includes(v.coluna)) colunas.push(v.coluna);
    const proximo = typeof resposta.proximo === 'number' ? resposta.proximo : null;
    definir({ mesa: { rastro: r.id, linhas, colunas, proximo, carregando: false } });
    // trechos longos sem mudanças: continua até achar linhas
    if (proximo !== null && !(resposta.linhas || []).length) void carregarMesa(true);
  } catch {
    const atualM = ler().mesa;
    if (atualM && atualM.rastro === r.id) definir({ mesa: { ...atualM, carregando: false } });
    gravacaoPerdida();
  }
}

/** Mostra no editor a linha que fez a mudança e anda até aquele passo. */
export function irParaLinhaDaMesa(l: { passo: number; linha: number; arquivo: string }) {
  irParaPasso(l.passo);
  if (l.arquivo && l.arquivo !== atual().ativo) abrirAba(l.arquivo, true);
  ed.destacarLinha(l.linha || null);
}

export async function exportarMesa() {
  if (!ler().rastro) return aviso('Rode o passo a passo primeiro.');
  try {
    const r = await execucao.chamar('viagemCsv');
    const nome = nomeDeArquivo(nomeBase(atual().principal || 'programa').replace(/\.gandr$/, ''));
    // a marca no começo faz as planilhas lerem os acentos como UTF-8
    avisarSalvo(baixar(`${nome}-teste-de-mesa.csv`, '\ufeff' + r.csv, 'text/csv;charset=utf-8'), (onde) =>
      r.completo ? `Teste de mesa salvo: ${onde}` : `Teste de mesa salvo com as primeiras ${Number(r.linhas).toLocaleString('pt-BR')} linhas: ${onde}`,
    );
  } catch {
    gravacaoPerdida();
  }
}

// ===== formatar ==============================================================================

export async function formatar() {
  if (GP().ehDados(atual().ativo)) return aviso('O formatador só funciona em arquivos de código.');
  try {
    const texto = ed.texto();
    const r = await auxiliar.chamar('formatar', texto);
    if (r.codigo === null) {
      aviso('Corrija os erros de sintaxe antes de formatar.');
      mostrarAba('Problemas');
      return;
    }
    if (r.codigo === texto) return aviso('O código já está formatado.');
    ed.aplicarFormato(r.codigo);
    ed.focar();
    aviso('Código formatado.');
  } catch (e) {
    aviso(`Não foi possível formatar: ${(e as Error).message}`);
  }
}

// ===== diagramas =============================================================================

let pedidoDiagrama = 0;

function svgSeguro(svg: string) {
  const doc = new DOMParser().parseFromString(svg, 'image/svg+xml');
  const raiz = doc.documentElement;
  if (!raiz || raiz.nodeName !== 'svg' || doc.querySelector('parsererror')) throw new Error('SVG inválido');
  for (const n of raiz.querySelectorAll('script, foreignObject')) n.remove();
  for (const n of [raiz, ...raiz.querySelectorAll('*')]) {
    for (const a of [...n.attributes]) if (/^on/i.test(a.name) || /^\s*javascript:/i.test(a.value)) n.removeAttribute(a.name);
  }
  return new XMLSerializer().serializeToString(raiz);
}

async function atualizarListaDiagramas() {
  let funcoes: string[] = [];
  try {
    funcoes = await auxiliar.chamar('funcoes', codigoAberto());
  } catch {
    /* sem lista */
  }
  const opcoes = [
    ...TIPOS_UML.map((t) => ({ valor: `uml:${t.id}`, rotulo: t.nome, grupo: t.grupo === 'estrutura' ? 'Estrutura' : 'Comportamento' })),
    { valor: 'fluxo:', rotulo: 'Fluxograma do programa principal', grupo: 'Outros desenhos' },
    ...funcoes.map((f) => ({ valor: `fluxo:${f}`, rotulo: `Fluxograma de ${f}`, grupo: 'Outros desenhos' })),
    { valor: 'chamadas', rotulo: 'Árvore de chamadas (roda o programa)', grupo: 'Outros desenhos' },
  ];
  const escolha = opcoes.some((o) => o.valor === ler().diagramaEscolha) ? ler().diagramaEscolha : 'uml:classes';
  definir({ diagramaOpcoes: opcoes, diagramaEscolha: escolha });
}

export function escolherDiagrama(valor: string) {
  definir({ diagramaEscolha: valor });
  desenharDiagrama();
}

function falhaDiagrama(texto: string, erros: Diagnostico[] = []) {
  definir({ diagramaEstado: 'erro', diagramaErro: texto, diagramaErros: erros, diagramaSvg: '' });
}

async function desenharArvoreDeChamadas(pedido: number) {
  definir({ diagramaNota: '' });
  if (ler().rodando) return falhaDiagrama('Espere o programa terminar e clique em Atualizar.');
  salvarAgora();
  definir({ diagramaEstado: 'carregando' });
  definirRodando(true, 'Desenhando a árvore de chamadas...');
  try {
    const r = await execucao.chamar('arvoreChamadas', GP().paraVm(atual()), ler().entrada, 0);
    definirRodando(false, 'Árvore de chamadas pronta.');
    if (pedido !== pedidoDiagrama) return;
    if (!r.svg) return falhaDiagrama(r.erro || 'Não foi possível desenhar.', (r.diagnosticos || []).filter((d: Diagnostico) => d.severidade === 'erro'));
    let nota = r.chamadas === 1 ? '1 chamada de função.' : `${r.chamadas} chamadas de funções.`;
    if (r.omitidas) nota += ` Mais ${r.omitidas} não couberam no desenho.`;
    if (!r.chamadas) nota = 'O programa não chamou nenhuma função escrita nele.';
    nota += ' Para montar a árvore, o programa lê só o campo de entrada.';
    definir({ diagramaSvg: svgSeguro(r.svg), diagramaEstado: 'pronto', diagramaNota: nota });
  } catch (e) {
    if ((e as ErroParado).parado) {
      definirRodando(false, 'Execução interrompida.');
      falhaDiagrama('Interrompido.');
    } else {
      definirRodando(false, `Falha: ${(e as Error).message}`, 'ruim');
      falhaDiagrama(`Não foi possível desenhar: ${(e as Error).message}`);
    }
  }
}

export async function desenharDiagrama() {
  const pedido = ++pedidoDiagrama;
  if (ler().diagramaEstado !== 'pronto') definir({ diagramaEstado: 'carregando' });
  await atualizarListaDiagramas();
  if (pedido !== pedidoDiagrama) return;
  const escolha = ler().diagramaEscolha || 'uml:classes';
  if (escolha.startsWith('uml:')) return definir({ diagramaEstado: 'vazio', diagramaNota: '' });
  if (escolha === 'chamadas') return desenharArvoreDeChamadas(pedido);
  definir({ diagramaNota: '' });
  try {
    const r = escolha === 'classes'
      ? await auxiliar.chamar('diagramaClasses', codigoAberto())
      : await auxiliar.chamar('fluxograma', codigoAberto(), escolha.slice('fluxo:'.length));
    if (pedido !== pedidoDiagrama) return;
    if (!r.svg) return falhaDiagrama(r.erro || 'Não foi possível desenhar.');
    definir({ diagramaSvg: svgSeguro(r.svg), diagramaEstado: 'pronto', diagramaErros: [] });
  } catch (e) {
    falhaDiagrama(`Não foi possível desenhar: ${(e as Error).message}`);
  }
}

/**
 * O SVG como está na tela. No tema claro é o arquivo do núcleo, sem mudança. No escuro, as cores que o
 * estilo.css dá a cada elemento são gravadas nele (como a exportação da Nullversity), e o fundo ganha a cor
 * da lousa, para o arquivo abrir igual fora do editor.
 */
function svgDoTema(original: string): string {
  if (document.documentElement.dataset.tema !== 'escuro') return original;
  const tela = document.querySelector<SVGSVGElement>('#diagrama .diagrama-svg svg');
  if (!tela) return original;
  const copia = tela.cloneNode(true) as SVGSVGElement;
  const deTela = [tela, ...tela.querySelectorAll('*')];
  const daCopia = [copia, ...copia.querySelectorAll('*')];
  deTela.forEach((el, i) => {
    const alvo = daCopia[i];
    if (!alvo || el.tagName === 'defs' || el.tagName === 'marker') return;
    const cs = getComputedStyle(el);
    if (el.hasAttribute('fill') || el === tela) alvo.setAttribute('fill', cs.fill);
    if (el.hasAttribute('stroke')) alvo.setAttribute('stroke', cs.stroke);
    if (el.tagName === 'text' && cs.paintOrder && cs.paintOrder !== 'normal') {
      alvo.setAttribute('stroke', cs.stroke);
      alvo.setAttribute('stroke-width', cs.strokeWidth);
      alvo.setAttribute('paint-order', cs.paintOrder);
      alvo.setAttribute('stroke-linejoin', 'round');
    }
    alvo.removeAttribute('class');
    alvo.removeAttribute('pathLength');
  });
  const lousa = getComputedStyle(document.getElementById('diagrama')!).backgroundColor;
  const fundo = copia.querySelector(':scope > rect[x="0"][y="0"], :scope > rect[width="100%"]');
  if (fundo) fundo.setAttribute('fill', lousa);
  return new XMLSerializer().serializeToString(copia);
}

export function baixarSvg() {
  const { diagramaSvg, diagramaEscolha } = ler();
  if (!diagramaSvg) return aviso('Desenhe um diagrama primeiro.');
  const nome = diagramaEscolha.replace('fluxo:', 'fluxograma-').replace(/[^\w-]+/g, '-');
  let conteudo = diagramaSvg;
  try {
    conteudo = svgDoTema(diagramaSvg);
  } catch {
    /* fica o arquivo do núcleo */
  }
  avisarSalvo(baixar(`${nome || 'diagrama'}.svg`, conteudo, 'image/svg+xml'), (onde) => `Diagrama salvo: ${onde}`);
}

// ===== editor UML ============================================================================
// Cada diagrama do aluno é um arquivo do projeto, diagramas/<tipo>.uml.json, no formato gandr-uml.
// Assim ele vai junto no armazenamento do navegador, na pasta do app, no zip e no JSON exportado.

export const caminhoUml = (tipo: string) => `diagramas/${tipo}.uml.json`;
export const ehArquivoUml = (nome: string | undefined) => /^diagramas\/[\w-]+\.uml\.json$/.test(nome || '');
/** No exercício o projeto não é salvo: os diagramas ficam só na memória. */
const umlDoExercicio = new Map<string, string>();

/** O texto do diagrama guardado no projeto, ou null se o aluno ainda não fez esse. */
export function textoUml(tipo: string): string | null {
  if (projetoExercicio) return umlDoExercicio.get(tipo) ?? null;
  const p = atual();
  return p ? (GP().acharArquivo(p, caminhoUml(tipo))?.texto ?? null) : null;
}

/** Grava o diagrama no projeto (null apaga o arquivo). */
export function guardarUml(tipo: string, texto: string | null) {
  if (projetoExercicio) {
    if (texto === null) umlDoExercicio.delete(tipo);
    else umlDoExercicio.set(tipo, texto);
    return;
  }
  const p = atual();
  if (!p) return;
  const nome = caminhoUml(tipo);
  const i = p.arquivos.findIndex((a) => a.nome === nome);
  if (texto === null) {
    if (i < 0) return;
    p.arquivos.splice(i, 1);
  } else if (i >= 0) {
    if (p.arquivos[i].texto === texto) return;
    p.arquivos[i].texto = texto;
  } else {
    p.arquivos.push({ nome, texto });
  }
  publicarProjeto();
  salvarDepois();
}

export type ResultadoUml = { diagrama: unknown; erro?: undefined } | { diagrama?: undefined; erro: string; erros: Diagnostico[] };

/**
 * Gera o diagrama pelo núcleo. Os de estrutura leem o código; os de execução (objetos, estados,
 * sequência, comunicação e tempo) rodam o programa com o campo de entrada, e o Parar interrompe.
 */
export async function gerarUml(tipo: string, foco: string): Promise<ResultadoUml> {
  const pelaExecucao = tipoUml(tipo).execucao;
  if (pelaExecucao && ler().rodando) return { erro: 'Espere o programa terminar para gerar este diagrama.', erros: [] };
  salvarAgora();
  if (pelaExecucao) definirRodando(true, 'Rodando o programa para desenhar o diagrama...');
  try {
    const trabalhador = pelaExecucao ? execucao : auxiliar;
    const r = await trabalhador.chamar('umlGerar', GP().paraVm(atual()), tipo, foco, ler().entrada);
    if (!r.compilou) {
      if (pelaExecucao) definirRodando(false, 'O programa tem erros.', 'ruim');
      return { erro: 'O programa tem erros. Corrija antes de gerar o diagrama.', erros: (r.diagnosticos || []).filter((d: Diagnostico) => d.severidade === 'erro') };
    }
    if (!r.diagrama) {
      if (pelaExecucao) definirRodando(false, r.erro || 'Não foi possível gerar o diagrama.', 'ruim');
      return { erro: r.erro || 'Não foi possível gerar o diagrama.', erros: [] };
    }
    const diagrama = typeof r.diagrama === 'string' ? JSON.parse(r.diagrama) : r.diagrama;
    if (pelaExecucao) definirRodando(false, diagrama.nos?.length ? 'Diagrama gerado pela execução.' : 'O programa rodou, mas não há o que desenhar neste diagrama.');
    return { diagrama };
  } catch (e) {
    if ((e as ErroParado).parado) {
      definirRodando(false, 'Execução interrompida.');
      return { erro: 'Interrompido.', erros: [] };
    }
    if (pelaExecucao) definirRodando(false, `Falha: ${(e as Error).message}`, 'ruim');
    return { erro: `não foi possível gerar o diagrama: ${(e as Error).message}`, erros: [] };
  }
}

// ----- diagrama de classes automático ------------------------------------------------------
// Ao executar, ao salvar e ao abrir a aba, o diagrama de classes é gerado de novo pelo código.
// As posições ficam (juntar); o que foi desenhado à mão e nunca veio do código também fica.
// Com erro no programa nada muda: o último diagrama válido continua na tela.

/** O código da última geração e as chaves que ela pôs no diagrama (só nesta sessão). */
let classesGeradas: { codigo: string; chaves: Set<string> } | null = null;
let gerandoClasses = false;
/** O editor de classes aberto recebe o diagrama novo por aqui (com desfazer e sem mexer na vista). */
let receptorClasses: ((novo: Diagrama, gerados: Set<string>) => void) | null = null;

const codigoDoProjeto = () => {
  const p = atual();
  return p ? p.arquivos.filter((a) => !ehArquivoUml(a.nome)).map((a) => `${a.nome}\u0000${a.texto}`).join('\u0001') : '';
};

export function receberClasses(f: typeof receptorClasses) {
  receptorClasses = f;
}

/** O "Gerar do código" das classes conta como geração: o que veio dele não é desenho à mão. */
export function marcarClassesGeradas(d: Diagrama) {
  classesGeradas = { codigo: codigoDoProjeto(), chaves: new Set(d.nos.map(chaveDoNo)) };
}

export async function atualizarClasses() {
  if (gerandoClasses || !atual()) return;
  const codigo = codigoDoProjeto();
  if (classesGeradas?.codigo === codigo) return;
  gerandoClasses = true;
  try {
    const r = await gerarUml('classes', '');
    if (r.erro !== undefined) return;
    const novo = lerUml(r.diagrama);
    const gerados = classesGeradas?.chaves ?? new Set<string>();
    classesGeradas = { codigo, chaves: new Set(novo.nos.map(chaveDoNo)) };
    if (receptorClasses) {
      receptorClasses(novo, gerados);
      return;
    }
    const texto = textoUml('classes');
    let antes: Diagrama | null = null;
    if (texto !== null) {
      try {
        antes = lerUml(texto);
      } catch {
        return; // arquivo que não se lê fica como está; o editor avisa ao abrir
      }
    }
    const d = juntarAuto(antes, novo, gerados);
    guardarUml('classes', d.nos.length || d.ligacoes.length ? gravarUml(d) : null);
  } catch {
    // a atualização automática nunca atrapalha: o botão Gerar do código mostra o erro
  } finally {
    gerandoClasses = false;
  }
}

export function baixarArquivoUml(nome: string, conteudo: string, svg: boolean) {
  avisarSalvo(baixar(nome, conteudo, svg ? 'image/svg+xml' : 'application/json'), (onde) => `Diagrama salvo: ${onde}`);
}

/** Abre um .json do computador e devolve o texto (o editor confere o formato). */
export async function abrirArquivoUml(): Promise<string | null> {
  const f = await escolherArquivo('.json,application/json');
  return f ? lerArquivo(f) : null;
}

// ===== exemplos ==============================================================================

function prepararExemplos() {
  definir({ exemplos: GE().grupos(null) });
  fetch('exemplos/indice.txt')
    .then((r) => (r.ok ? r.text() : Promise.reject(new Error(`HTTP ${r.status}`))))
    .then((texto) => definir({ exemplos: GE().grupos(GE().lerIndice(texto)) }))
    .catch(() => {});
}

export async function abrirExemplo(ex: Exemplo) {
  if (exercicioAtual && !(await confirmar('Abrir exemplo', 'Abrir um exemplo fecha o exercício (sua resposta fica guardada neste navegador). Continuar?', 'Abrir', false))) return;
  try {
    const arquivos: Arquivo[] = [];
    for (const { caminho, nome } of GE().nomesNoProjeto(ex)) {
      const r = await fetch(`exemplos/${caminho}`);
      if (!r.ok) throw new Error(`${caminho}: HTTP ${r.status}`);
      arquivos.push({ nome, texto: (await r.text()).replace(/\r\n?/g, '\n') });
    }
    const p = GP().novoProjeto(`Exemplo: ${ex.titulo}`, arquivos);
    p.temporario = true;
    p.entrada = ex.entrada || '';
    trocarProjeto(p);
    aviso(`Exemplo aberto: ${ex.titulo}. Quando você mudar algo, ele será guardado como projeto.`);
  } catch (e) {
    aviso(`Não foi possível abrir o exemplo: ${(e as Error).message}`);
  }
}

/**
 * Abre um programa do Aprender no editor, como um exemplo: projeto temporário, que vira guardado quando a
 * pessoa muda algo. O primeiro arquivo é o principal; a entrada vai para o campo de entrada.
 */
export async function abrirTrechoNoEditor(titulo: string, arquivos: Arquivo[], entrada = '') {
  if (exercicioAtual && !(await confirmar('Abrir no editor', 'Abrir este programa fecha o exercício (sua resposta fica guardada neste navegador). Continuar?', 'Abrir', false))) return false;
  const p = GP().novoProjeto(`Aprender: ${titulo}`, arquivos);
  p.temporario = true;
  p.entrada = entrada;
  trocarProjeto(p);
  aviso(`Aberto no editor: ${titulo}. Quando você mudar algo, ele será guardado como projeto.`);
  return true;
}

// ===== abrir e baixar arquivos ===============================================================

const DIALETOS: Record<string, string> = { alg: 'visualg', por: 'portugol' };

export async function abrirArquivoDoComputador() {
  const f = await escolherArquivo('.gandr,.txt,.csv,.tsv,.json,.md,.alg,.por');
  if (!f) return;
  try {
    if (exercicioAtual) fecharExercicio(true);
    const g = await paraGandr(f.name, await lerArquivo(f));
    if (!g || !(await adicionarAoProjeto(g.nome, g.texto))) return;
    const roda = GP().ehDados(projeto.ativo) || projeto.ativo === projeto.principal;
    if (roda) aviso(g.aviso, 5000);
    else aviso(`${g.aviso.replace(/\.$/, '')}. Executar continua rodando ${projeto.principal}; para rodar este, abra o menu da aba e escolha Definir como principal.`, 8000);
  } catch (e) {
    aviso(`Não foi possível abrir: ${(e as Error).message}`);
  }
}

/** O arquivo como Gandr: dialetos (VisuAlg, Portugol) são traduzidos. */
async function paraGandr(nomeArquivo: string, texto: string): Promise<{ nome: string; texto: string; aviso: string } | null> {
  const ext = (nomeArquivo.split('.').pop() || '').toLowerCase();
  const dialeto = DIALETOS[ext];
  if (!dialeto) {
    // um .txt pode ser um programa ou os dados de um: só o programa vira .gandr
    const codigo = ext === 'txt' && (/[;{]\s*$/m.test(texto) || (await auxiliar.chamar('formatar', texto)).codigo !== null);
    return { nome: codigo ? nomeArquivo.replace(/\.txt$/i, '') : nomeArquivo, texto, aviso: `Arquivo aberto: ${nomeArquivo}` };
  }
  const r = await auxiliar.chamar('traduzir', dialeto, texto);
  if (r.codigo === null) {
    const primeiro = (r.diagnosticos || []).find((d: Diagnostico) => d.severidade === 'erro');
    const onde = primeiro && primeiro.linha ? ` (linha ${primeiro.linha}: ${primeiro.mensagem})` : '';
    aviso(`Não foi possível traduzir ${nomeArquivo}${onde}.`, 6000);
    return null;
  }
  const avisos = (r.diagnosticos || []).length;
  return {
    nome: nomeArquivo.replace(/\.[^.]+$/, '') + '.gandr',
    texto: r.codigo,
    aviso: `${nomeArquivo} (${r.dialeto}) traduzido para Gandr${avisos ? `, com ${avisos} observação(ões)` : ''}.`,
  };
}

/** Um arquivo aberto pelo sistema vira um projeto só dele, pronto para rodar. */
async function abrirComoProjeto(nomeArquivo: string, texto: string) {
  const g = await paraGandr(nomeArquivo, texto);
  if (!g) return;
  const nome = GP().validarNomeArquivo(g.nome, []).nome || 'aberto.gandr';
  const p = GP().novoProjeto(nomeArquivo, [{ nome, texto: g.texto }], nome) as Projeto;
  p.temporario = true;
  trocarProjeto(p);
  aviso(`${g.aviso} Quando você mudar algo, ele será guardado como projeto.`, 5000);
}

/** Abre o que o sistema mandou abrir no app (linha de comando, "Abrir com"). */
async function abrirDoSistema() {
  const carga = await auxiliar.carregado;
  if (!carga.ok) return;
  for (const i of await arquivosIniciais()) {
    try {
      if (i.tipo === 'pasta') abrirPastaLida(i.pasta);
      else if (i.tipo === 'arquivo') await abrirComoProjeto(i.nome, i.texto);
      else if (i.tipo === 'link') await abrirLinkNoApp(i.fragmento, i.assistir);
      else aviso(`Não foi possível abrir ${i.caminho}: ${i.mensagem}`, 7000);
    } catch (e) {
      aviso(`Não foi possível abrir: ${(e as Error).message}`);
    }
  }
}

/** O programa de boas-vindas, ou um arquivo novo em que ninguém escreveu. */
const intocado = (a: Arquivo | null | undefined) => !a || !a.texto.trim() || a.texto === BOAS_VINDAS || a.texto === nivelInicial();

async function adicionarAoProjeto(nome: string, texto: string) {
  const v = GP().validarNomeArquivo(nome, []);
  const n = v.nome || 'aberto.gandr';
  guardarEstadoAba();
  // na primeira visita o projeto só tem o exemplo: Executar tem que rodar o programa que a pessoa abriu
  const assume = !GP().ehDados(n) && !ehArquivoDeTeste(n) && intocado(GP().acharArquivo(projeto, projeto.principal));
  const existente = GP().acharArquivo(projeto, n);
  if (existente) {
    if (!(await confirmar('Substituir arquivo', `O projeto já tem um arquivo ${n}. Substituir o conteúdo dele?`, 'Substituir'))) return false;
    existente.texto = texto;
    projeto.ativo = n;
  } else GP().criarArquivo(projeto, n, texto);
  if (assume) projeto.principal = n;
  delete projeto.temporario;
  estados.delete(n);
  definir({ visao: 'codigo' });
  carregarAtivo(true);
  salvarAgora();
  return true;
}

export function baixarCodigo() {
  const a = arquivoAtivo();
  let nome = a ? nomeBase(a.nome) : 'programa.gandr';
  if (!nome.endsWith('.gandr')) nome += '.gandr';
  avisarSalvo(baixar(nome, ed.texto()), (onde) => (NATIVO ? `Arquivo salvo: ${onde}` : `Arquivo baixado: ${onde}`));
}

/** Ctrl+S: no app, um projeto de pasta já grava no disco; os outros salvam onde o aluno escolher. */
export function salvarOuBaixar() {
  void atualizarClasses();
  if (NATIVO && !projetoExercicio && projeto?.pasta) {
    salvarAgora();
    void gravacaoNaPasta.then(() => aviso(`Gravado na pasta ${projeto.pasta!.split(/[\\/]/).pop()}`, 2000));
    return;
  }
  baixarCodigo();
}

// ===== compartilhar e traduzir ===============================================================

export async function gerarLink(soArquivo: boolean, comEntrada: boolean) {
  salvarAgora();
  const p = atual();
  const frag = await GC().fragmentoDoProjeto(p, { arquivo: soArquivo ? p.ativo : null, entrada: comEntrada ? ler().entrada : '' });
  const url = new URL(location.href);
  url.search = '';
  url.hash = frag;
  const link = url.href;
  const kb = (link.length / 1024).toFixed(1).replace('.', ',');
  const nota = link.length > 8000
    ? `O link tem ${kb} KB. Alguns aplicativos cortam links tão longos. Se der problema, exporte o projeto como .zip.`
    : `O link tem ${link.length} caracteres.`;
  return { link, nota, arquivo: p.ativo, total: p.arquivos.length };
}

export async function traduzirPara(alvo: string) {
  const p = atual();
  const r = await auxiliar.chamar('traduzirProjeto', GP().paraVm(p, p.ativo), alvo);
  if (r.erro) {
    const ds = (r.diagnosticos || []).filter((d: Diagnostico) => d.severidade === 'erro');
    const n = ds.length;
    return { codigo: '', nota: n ? `Para traduzir, o programa não pode ter erros. ${n === 1 ? 'Corrija este:' : `Corrija estes ${n}:`}` : `${String(r.erro)[0].toUpperCase()}${String(r.erro).slice(1)}.`, erros: ds as Diagnostico[] };
  }
  const [principal, ...outros] = r.arquivos;
  const apoio = outros.map((a: { caminho: string }) => a.caminho).join(', ');
  return {
    codigo: principal ? principal.conteudo : '',
    nota: apoio ? `Para rodar, o código precisa também de: ${apoio} (gerado por gandr traduzir na linha de comando).` : '',
  };
}

export async function copiarTexto(texto: string, mensagem: string) {
  await copiar(texto);
  aviso(mensagem);
}

/** O que o relato de problema leva: tudo aparece na janela antes de sair (componentes/Problema.tsx). */
export function dadosDoRelato(): Relato {
  const s = ler();
  const erro = s.caixaErro?.tipo === 'execucao' ? s.caixaErro.erro : s.diagnosticos.find((d) => d.severidade === 'erro');
  return {
    texto: '',
    versao: s.versao,
    onde: NATIVO ? 'no app de computador' : 'no navegador',
    navegador: navigator.userAgent,
    tela: `${window.innerWidth} x ${window.innerHeight}`,
    erro: erro ? `${erro.codigo}: ${erro.mensagem}${erro.linha ? ` (linha ${erro.linha})` : ''}` : s.carga === 'falhou' ? s.erroCarga : '',
    exercicio: s.exercicio?.id || s.exercicio?.titulo || '',
    arquivo: s.ativo,
    codigo: ed.texto(),
  };
}

export function abrirRelato(endereco: string) {
  if (NATIVO) void invoke('abrir_relato', { endereco }).catch(() => aviso('Não foi possível abrir o navegador. Copie o texto do relato.', 6000));
  else window.open(endereco, '_blank', 'noopener');
}

/** O projeto que vem dentro de um link, como projeto novo. `null` quando o link não traz um. */
async function projetoDoFragmento(fragmento: string): Promise<Projeto | null> {
  const d = await GC().projetoDoFragmento(fragmento);
  if (!d) return null;
  const arquivos: Arquivo[] = [];
  for (const a of d.arquivos) {
    const v = GP().validarNomeArquivo(a.nome, arquivos.map((x) => x.nome));
    if (!v.erro && v.nome) arquivos.push({ nome: v.nome, texto: a.texto });
  }
  if (!arquivos.length) throw new Error('o link não tem arquivos válidos');
  const p = GP().novoProjeto(d.nome, arquivos, d.principal) as Projeto;
  p.temporario = true;
  p.entrada = d.entrada;
  return p;
}

// O Chrome e o Firefox no Windows só passam para outro programa links de até 2.048 letras.
const MAIOR_LINK_DO_APP = /Win/.test(navigator.platform) ? 2000 : 60_000;

/** O link que abre o projeto de agora no app, já para o Assistir. `null` quando o projeto não cabe num link. */
export async function linkDoApp(): Promise<string | null> {
  const frag = await GC().fragmentoDoProjeto(atual(), { arquivo: null, entrada: ler().entrada });
  const link = `gandr://abrir?${frag}&assistir=1`;
  return link.length <= MAIOR_LINK_DO_APP ? link : null;
}

/** Chama o app do Gandr. O navegador pergunta antes de abrir, e não conta à página se o app existe. */
export function chamarApp(link: string) {
  // o Firefox troca a página por um erro quando ninguém atende o link; numa moldura escondida, a página fica
  if (/Firefox\//.test(navigator.userAgent)) {
    const moldura = document.createElement('iframe');
    moldura.hidden = true;
    moldura.src = link;
    document.body.append(moldura);
    setTimeout(() => moldura.remove(), 5000);
    return;
  }
  const a = document.createElement('a');
  a.href = link;
  a.hidden = true;
  document.body.append(a);
  a.click();
  a.remove();
}

/** Um link do editor web chegou ao app: o código é de terceiro, então abre à parte e espera a pessoa mandar rodar. */
async function abrirLinkNoApp(fragmento: string, querAssistir: boolean) {
  if (ler().iaProva || ler().exercicio?.modo_prova) return aviso('Termine a prova antes de abrir um programa por link.', 6000);
  const p = await projetoDoFragmento(fragmento);
  if (!p) throw new Error('o link não tem um programa');
  fecharCena?.();
  trocarProjeto(p);
  if (!querAssistir) return aviso(`Programa aberto pelo link: ${p.nome}.`, 5000);
  const sim = await confirmar('Programa aberto pelo link', `"${p.nome}" veio do editor web. Se outra pessoa mandou o link, leia o código antes de rodar.`, 'Assistir', false, 'Ver o código');
  if (sim && projeto === p) void assistir();
}

async function projetoDoLink() {
  if (!/(^#|&)p=/.test(location.hash)) return false;
  // o painel do professor abre uma entrega com "&aba=Mesa" para repeti-la no teste de mesa
  const aba = /(?:^#|&)aba=([A-Za-z]+)/.exec(location.hash)?.[1] as Aba | undefined;
  // e com "&assistir=1" para abrir a entrega já tocando no modo de assistir
  const tocar = /(?:^#|&)assistir=1(?:&|$)/.test(location.hash);
  try {
    const p = await projetoDoFragmento(location.hash);
    if (!p) return false;
    trocarProjeto(p);
    if (aba && (ABAS as readonly string[]).includes(aba)) mostrarAba(aba);
    if (tocar) setTimeout(() => void assistir(), 0);
    aviso(`Projeto do link aberto: ${p.nome}. Ele é guardado neste navegador quando você mudar algo.`, 6000);
    return true;
  } catch (e) {
    aviso(`Não foi possível abrir o link: ${(e as Error).message}`, 7000);
    return false;
  } finally {
    const url = new URL(location.href);
    url.hash = '';
    history.replaceState(null, '', url.href.replace(/#$/, ''));
  }
}

// ===== exercícios ============================================================================

function chaveDoExercicio(d: DadosExercicio) {
  // os do banco mantêm a resposta mesmo se o enunciado ou o código inicial mudar numa versão nova
  if (d.id) return `gandr.exercicio.banco.${nomeDeArquivo(d.titulo)}`;
  return `gandr.exercicio.${hash(`${d.titulo}\n${d.arquivo_inicial || ''}`)}`;
}

function validarExercicio(dados: any): DadosExercicio {
  if (!dados || typeof dados !== 'object') throw new Error('o arquivo não é um exercício');
  if (dados.formato !== 'gandr-exercicio-1') {
    throw new Error(`formato desconhecido (${dados.formato === undefined ? 'sem campo "formato"' : JSON.stringify(dados.formato)}); este editor lê "gandr-exercicio-1"`);
  }
  if (typeof dados.titulo !== 'string' || !dados.titulo.trim()) throw new Error('o exercício não tem título');
  if (!Array.isArray(dados.testes)) dados.testes = [];
  if (!Array.isArray(dados.funcoes_proibidas)) dados.funcoes_proibidas = [];
  dados.funcoes_proibidas = dados.funcoes_proibidas.filter((f: unknown) => typeof f === 'string' && f.trim());
  return dados;
}

function abrirExercicio(bruto: unknown, origem: string) {
  const dados = validarExercicio(bruto);
  salvarAgora();
  guardarEstadoAba();
  exercicioAtual = { dados, chave: chaveDoExercicio(dados), origem };
  const guardado = guarda.lerGuardado(exercicioAtual.chave);
  respostaConhecida = guardado;
  const nome = `${nomeDeArquivo(dados.titulo)}.gandr`;
  projetoExercicio = GP().novoProjeto(dados.titulo, [{ nome, texto: guardado !== null ? guardado : String(dados.arquivo_inicial || '') }]);
  extras = [];
  estados.clear();
  definir({ exercicio: dados, exResultados: null, exUsos: [], exEntrega: '', exDicas: [] });
  // Modo prova: a IA some até o app fechar, mesmo depois de fechar o exercício.
  if (dados.modo_prova) ligarModoProva(dados.titulo);
  limparTestes();
  carregarAtivo(true);
  definir({ entrada: dados.testes[0] ? dados.testes[0].entrada || '' : '' });
  mostrarAba('Exercicio');
  // no banco, a lista já mostra o que foi começado: não precisa avisar
  if (guardado !== null && !dados.id) aviso('Sua resposta guardada neste navegador foi recuperada.');
}

const CHAVE_ABERTO = 'gandr.exercicioAberto';

/** Abre um exercício do banco do editor (o que o aluno escreveu nele volta junto). */
export async function abrirDoBanco(id: string) {
  try {
    const capitulos = await banco.carregarBanco();
    const d = capitulos.flatMap((x) => x.exercicios).find((x) => x.id === id);
    if (!d) return false;
    abrirExercicio(d, 'banco');
    esquecerExercicioDaUrl(id);
    lembrar(CHAVE_ABERTO, id);
    ed.focar();
    return true;
  } catch {
    aviso('Os exercícios não carregaram. Confira a internet e tente de novo.', 6000);
    return false;
  }
}

/** O endereço para de pedir o exercício que ele abriu (menos se for `menos`): recarregar não volta para trás. */
function esquecerExercicioDaUrl(menos?: string) {
  const url = new URL(location.href);
  if (!url.searchParams.has('exercicio') || url.searchParams.get('exercicio') === menos) return;
  url.searchParams.delete('exercicio');
  history.replaceState(null, '', url);
}

/** Copia o endereço que abre este exercício direto, para o professor mandar à turma. */
export function copiarLinkDoExercicio(id: string) {
  const url = new URL('./', location.href);
  url.search = `?exercicio=${id}`;
  void copiarTexto(url.href, 'Link do exercício copiado.');
}

/** Quem recarrega a página no meio de um exercício continua nele. */
async function exercicioQueEstavaAberto() {
  const id = recordar(CHAVE_ABERTO);
  return !!id && (await abrirDoBanco(id));
}

export async function abrirExercicioDoComputador() {
  const f = await escolherArquivo('.json,application/json');
  if (!f) return;
  try {
    abrirExercicio(JSON.parse(await lerArquivo(f)), f.name);
    aviso(`Exercício aberto: ${exercicioAtual!.dados.titulo}`);
  } catch (e) {
    aviso(`Não foi possível abrir o exercício: ${(e as Error).message}`, 6000);
  }
}

export function fecharExercicio(silencioso = false) {
  if (!exercicioAtual) return;
  salvarAgora();
  lembrar(CHAVE_ABERTO, null);
  exercicioAtual = null;
  projetoExercicio = null;
  estados.clear();
  limparTestes();
  extras = extras.filter((d) => !d.proibida);
  definir({ exercicio: null, exResultados: null, exUsos: [] });
  if (ler().painel === 'Exercicio') definir({ painel: 'Saida', visao: 'codigo' });
  esquecerExercicioDaUrl();
  if (!silencioso) {
    definir({ entrada: projeto.entrada || '' });
    carregarAtivo(true);
    aviso('Exercício fechado. Sua resposta continua guardada neste navegador.');
  }
}

export function primeiraDiferenca(esperado: string, obtido: string) {
  const a = esperado.split('\n');
  const b = obtido.split('\n');
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if (a[i] !== b[i]) {
      if (a[i] === undefined) return `a saída tem linhas a mais a partir da linha ${i + 1}`;
      if (b[i] === undefined || (b[i] === '' && i === b.length - 1)) return `faltou a linha ${i + 1}: "${a[i]}"`;
      if (a[i].trim() === b[i].trim()) return `linha ${i + 1}: só os espaços são diferentes`;
      return `linha ${i + 1}: esperava "${a[i]}" e saiu "${b[i]}"`;
    }
  }
  return 'a diferença está nas quebras de linha';
}

export async function testarExercicio() {
  if (!exercicioAtual || ler().rodando) return;
  mostrarAba('Exercicio');
  definirRodando(true, 'Rodando os testes...');
  definir({ exRodando: true });
  try {
    const r = await execucao.chamar('testar', ed.texto(), exercicioAtual.dados.testes, Number(exercicioAtual.dados.limite_passos) || 0);
    const ok = r.filter((x: { passou: boolean }) => x.passou).length;
    definir({ exResultados: r });
    // no telefone o resultado fica embaixo do enunciado
    if (ehTelefone()) requestAnimationFrame(() => (document.getElementById('exResolvido') ?? document.getElementById('exResumo'))?.scrollIntoView({ block: 'start' }));
    if (exercicioAtual.dados.id && r.length && ok === r.length) banco.marcar(exercicioAtual.dados, 'feito');
    turma.registrar('teste');
    definirRodando(false, `Testes: ${ok} de ${r.length} passaram.`, ok === r.length ? 'bom' : 'ruim');
  } catch (e) {
    definir({ exResultados: null });
    if ((e as ErroParado).parado) definirRodando(false, 'Testes interrompidos.');
    else definirRodando(false, `Falha: ${(e as Error).message}`, 'ruim');
  } finally {
    definir({ exRodando: false });
  }
}

function textoDaResposta(nome: string) {
  const limpar = (s: string) => String(s).replace(/[\r\n]+/g, ' ').trim();
  const codigo = ed.texto().replace(/^\/\/ exercício: .*\n\/\/ aluno: .*\n(\/\/ ia: .*\n)?/, '');
  // No modo prova a resposta registra que a ajuda da IA estava desligada.
  const ia = ler().iaProva ? '// ia: desligada (modo prova)\n' : '';
  return `// exercício: ${limpar(exercicioAtual!.dados.titulo)}\n// aluno: ${limpar(nome)}\n${ia}${codigo}`;
}

export const nomeDoAluno = () => recordar('gandr.aluno') || '';

export function entregar(nome: string) {
  if (!exercicioAtual) return;
  lembrar('gandr.aluno', nome);
  salvarAgora();
  avisarSalvo(baixar(`${nomeDeArquivo(nome)}.gandr`, textoDaResposta(nome)), (onde) => (NATIVO ? `Resposta salva: ${onde}` : `Resposta baixada: ${onde}`));
}

async function exercicioDaUrl() {
  const param = new URLSearchParams(location.search).get('exercicio');
  if (!param) return false;
  // um exercício do banco: ?exercicio=algoritmos1/01_variaveis/01_troca, o link que o professor manda
  if (/^[a-z0-9_]+\/[a-z0-9_]+\/[a-z0-9_]+$/.test(param) && (await abrirDoBanco(param))) return true;
  let url: URL;
  try {
    url = new URL(param, location.href);
  } catch {
    aviso('O endereço do exercício é inválido.', 6000);
    return false;
  }
  if (url.origin !== location.origin) {
    aviso('Por segurança, o exercício precisa estar no mesmo site do editor.', 7000);
    return false;
  }
  try {
    const r = await fetch(url.href, { cache: 'no-cache' });
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    abrirExercicio(await r.json(), url.href);
    return true;
  } catch (e) {
    aviso(`Não foi possível abrir o exercício: ${(e as Error).message}`, 7000);
    return false;
  }
}

turma.ligarTurma({ aviso, abrir: abrirExercicio, chaveAtual: () => exercicioAtual?.chave || null, salvar: salvarAgora });

const fmtNota = (n: number) => Number(n).toLocaleString('pt-BR', { maximumFractionDigits: 2 });

/** O que sobra de tentativas, numa frase (sem limite: nada). */
function frasesDasTentativas(restantes: number | null | undefined) {
  if (restantes === null || restantes === undefined) return '';
  if (restantes === 0) return 'Acabaram as tentativas.';
  return restantes === 1 ? 'Resta 1 tentativa.' : `Restam ${restantes} tentativas.`;
}

/** Entrega a resposta da tela na atividade da turma e mostra a nota. */
export async function entregarAtividade() {
  if (!turma.atividade || !exercicioAtual || ler().rodando) return;
  definir({ exEntrega: 'Corrigindo a resposta...' });
  salvarAgora();
  try {
    const j = await turma.entregar(ed.texto());
    turma.marcarEntregue();
    const nota = `Nota ${fmtNota(j.nota)} de ${fmtNota(j.maximo)}`;
    const ocultos = j.ocultos && j.ocultos.total ? ` Testes ocultos: ${j.ocultos.passaram} de ${j.ocultos.total}.` : '';
    const melhor = j.melhor !== null && j.melhor !== undefined && j.melhor > j.nota ? ` Sua melhor nota continua ${fmtNota(j.melhor)}.` : '';
    const partes = [`${nota}, ${j.mensagem}.`, `${(j.resumo || '').trim()}${j.resumo && !/[.!?]$/.test(j.resumo.trim()) ? '.' : ''}${ocultos}`, melhor.trim(), frasesDasTentativas(j.restantes)];
    definir({ exEntrega: partes.filter(Boolean).join(' ') });
    aviso(j.guardada ? `${nota}, ${j.mensagem}` : `${nota} (teste do professor, não guardada)`, 6000);
  } catch (e) {
    definir({ exEntrega: `A entrega não foi aceita: ${(e as Error).message}. Sua resposta continua guardada neste navegador.` });
  }
}

// ===== terminal ==============================================================================

let trabalhadorTerminal: Trabalhador | null = null;
let seqLinha = 0;
const historico: string[] = [];
let posHistorico = 0;
let rascunho = '';

function linhaTerminal(classe: LinhaTerminal['classe'], texto: string) {
  definir((s) => ({ terminalLinhas: [...s.terminalLinhas, { id: ++seqLinha, classe, texto }].slice(-800) }));
}

export function abrirTerminal() {
  if (!trabalhadorTerminal) {
    trabalhadorTerminal = new Trabalhador('terminal');
    definir({ terminalIniciado: true });
    linhaTerminal('info', 'Terminal do Gandr. O que você declara aqui vale para os próximos comandos. Digite :ajuda para ver a lista de comandos.');
  }
}

const ocupado = (sim: boolean) => definir({ terminalOcupado: sim });

export async function reiniciarTerminal() {
  if (!trabalhadorTerminal) return;
  if (ler().terminalOcupado) {
    trabalhadorTerminal.reiniciar();
    ocupado(false);
  } else await trabalhadorTerminal.chamar('replReiniciar');
  linhaTerminal('info', 'O terminal foi reiniciado e as declarações anteriores foram apagadas.');
}

export const limparTelaTerminal = () => definir({ terminalLinhas: [] });

export function pararTerminal() {
  if (trabalhadorTerminal && ler().terminalOcupado) trabalhadorTerminal.reiniciar();
}

function comandoDoTerminal(t: string) {
  if (t === ':ajuda') {
    linhaTerminal('info', [
      'Digite declarações (var, const, funcao, classe...) ou expressões. O valor da expressão aparece logo abaixo.',
      'Blocos com { continuam na linha seguinte até fechar.',
      ':limpar   apaga tudo o que foi declarado',
      ':tela     limpa a tela',
      'O leia() não funciona no terminal.',
    ].join('\n'));
    return true;
  }
  if (t === ':limpar') {
    reiniciarTerminal();
    return true;
  }
  if (t === ':tela') {
    limparTelaTerminal();
    return true;
  }
  if (t === ':sair' || t === ':q') {
    linhaTerminal('info', 'Para recomeçar, use :limpar.');
    return true;
  }
  return false;
}

function lembrarComando(texto: string) {
  if (historico[historico.length - 1] !== texto) historico.push(texto);
  if (historico.length > 200) historico.shift();
  posHistorico = historico.length;
  rascunho = '';
}

/** Avalia o texto. Devolve o texto que deve ficar no campo (vazio, ou o bloco que continua). */
export async function enviarTerminal(texto: string): Promise<string> {
  if (ler().terminalOcupado || !texto.trim()) return texto;
  if (texto.trim().startsWith(':')) {
    linhaTerminal('comando', texto);
    lembrarComando(texto);
    if (!comandoDoTerminal(texto.trim())) linhaTerminal('erro', `comando desconhecido: ${texto.trim()} (veja :ajuda)`);
    return '';
  }
  abrirTerminal();
  ocupado(true);
  try {
    const r = await trabalhadorTerminal!.chamar('replAvaliar', texto, limiteDaExecucao());
    ocupado(false);
    if (r.incompleto) {
      const ultima = texto.split('\n').pop() || '';
      const recuo = ultima.match(/^\s*/)![0];
      return `${texto}\n${recuo}${/[{([]\s*$/.test(ultima) ? '    ' : ''}`;
    }
    linhaTerminal('comando', texto);
    lembrarComando(texto);
    if (r.saida) linhaTerminal('', r.saida.replace(/\n$/, ''));
    if (r.valor !== null && r.valor !== undefined) linhaTerminal('valor', r.valor);
    for (const d of (r.diagnosticos || []).filter((x: Diagnostico) => x.severidade === 'erro')) {
      const onde = texto.includes('\n') && d.linha ? `linha ${d.linha}: ` : '';
      linhaTerminal('erro', `${onde}erro ${d.codigo}: ${d.mensagem}${d.sugestao ? `\n  dica: ${d.sugestao}` : ''}`);
    }
    for (const d of (r.diagnosticos || []).filter((x: Diagnostico) => x.severidade !== 'erro')) {
      linhaTerminal('info', `${d.severidade} ${d.codigo}: ${d.mensagem}`);
    }
    return '';
  } catch (e) {
    ocupado(false);
    if ((e as ErroParado).parado) linhaTerminal('erro', 'Comando interrompido. O terminal foi reiniciado e as declarações anteriores foram apagadas.');
    else linhaTerminal('erro', `Falha: ${(e as Error).message}`);
    return texto;
  }
}

/** Setas do histórico. Devolve o texto novo ou null quando não muda. */
export function historicoTerminal(direcao: -1 | 1, atualTexto: string): string | null {
  if (direcao < 0) {
    if (posHistorico === 0) return null;
    if (posHistorico === historico.length) rascunho = atualTexto;
    posHistorico--;
    return historico[posHistorico];
  }
  if (posHistorico >= historico.length) return null;
  posHistorico++;
  return posHistorico === historico.length ? rascunho : historico[posHistorico];
}

// ===== testes do projeto =====================================================================

function limparTestes() {
  definir({ testesResultado: null, testesTexto: '', testesTom: '' });
}

export async function rodarTestesDoProjeto(soEste: boolean, filtro: string) {
  if (ler().rodando) return;
  salvarAgora();
  const p = atual();
  if (!p) return;
  mostrarAba('Testes');
  const arquivo = soEste ? p.ativo : '';
  if (soEste && !ehArquivoDeTeste(arquivo)) return aviso('Abra um arquivo .teste.gandr para rodar só ele.');
  definirRodando(true, 'Rodando os testes...');
  definir({ testesTexto: 'Rodando os testes...', testesTom: '' });
  const inicio = performance.now();
  try {
    const r = await execucao.chamar('testarProjeto', GP().paraVm(p), arquivo, filtro.trim(), 0);
    const total = r.passou + r.falhou + r.pulado;
    const partes = [`${plural(r.passou, 'passou', 'passaram')} de ${plural(total, 'teste', 'testes')}`];
    if (r.falhou) partes.push(plural(r.falhou, 'falhou', 'falharam'));
    if (r.pulado) partes.push(plural(r.pulado, 'pulado', 'pulados'));
    if (r.com_erro) partes.push(`${plural(r.com_erro, 'arquivo', 'arquivos')} com erro`);
    const ok = !r.falhou && !r.com_erro;
    definir({
      testesResultado: r,
      testesTexto: r.arquivos.length ? `${partes.join(', ')}.` : 'Nenhum arquivo de testes para rodar.',
      testesTom: ok ? 'tudo-certo' : 'falhou',
    });
    const ms = Math.round(performance.now() - inicio);
    definirRodando(false, `Testes: ${r.passou} passaram, ${r.falhou} falharam (${ms} ms).`, ok ? 'bom' : 'ruim');
  } catch (e) {
    const texto = (e as ErroParado).parado ? 'Testes interrompidos.' : `Falha: ${(e as Error).message}`;
    definir({ testesTexto: texto, testesTom: '' });
    definirRodando(false, texto);
  }
}

/** Linha do filtro que escolhe um teste pelo nome completo. */
function filtroExato(nome: string) {
  return `=${nome.replace(/[\r\n]+/g, ' ')}`;
}

/** Recalcula as contagens de um resultado depois de juntar testes. */
function recontarTestes(r: any) {
  let passou = 0, falhou = 0, pulado = 0, comErro = 0;
  for (const a of r.arquivos) {
    for (const t of a.testes) {
      if (t.situacao === 'passou') passou++;
      else if (t.situacao === 'falhou') falhou++;
      else pulado++;
    }
    if (!a.compilou || a.erro) comErro++;
  }
  return { ...r, passou, falhou, pulado, com_erro: comErro };
}

/** Testes que falharam no último resultado (arquivo e nome completo). */
export function testesQueFalharam(): { arquivo: string; nome_completo: string }[] {
  const r = ler().testesResultado;
  if (!r) return [];
  return r.arquivos.flatMap((a: any) => a.testes.filter((t: any) => t.situacao === 'falhou').map((t: any) => ({ arquivo: a.arquivo, nome_completo: t.nome_completo })));
}

/**
 * Roda só os testes escolhidos (pelo nome completo) e troca, no resultado que
 * já está na tela, apenas esses testes: a árvore fica como estava.
 */
export async function rodarTestesEscolhidos(escolhidos: { arquivo: string; nome_completo: string }[]) {
  if (ler().rodando || !escolhidos.length) return;
  salvarAgora();
  const p = atual();
  if (!p) return;
  mostrarAba('Testes');
  const arquivos = [...new Set(escolhidos.map((e) => e.arquivo))];
  const filtro = escolhidos.map((e) => filtroExato(e.nome_completo)).join('\n');
  const n = escolhidos.length;
  definirRodando(true, n === 1 ? 'Rodando 1 teste...' : `Rodando ${n} testes...`);
  definir({ testesRodandoNomes: escolhidos.map((e) => `${e.arquivo}\u0000${e.nome_completo}`) });
  const inicio = performance.now();
  try {
    const novos: any[] = [];
    for (const arq of arquivos) {
      const r = await execucao.chamar('testarProjeto', GP().paraVm(p), arq, filtro, 0);
      novos.push(...r.arquivos);
    }
    const antigo = ler().testesResultado ?? { arquivos: [] };
    const juntos = antigo.arquivos.map((a: any) => {
      const novo = novos.find((x) => x.arquivo === a.arquivo);
      if (!novo) return a;
      if (!novo.compilou || novo.erro) return { ...novo, testes: a.testes };
      const porNome = new Map(novo.testes.map((t: any) => [t.nome_completo, t]));
      const testes = a.testes.map((t: any) => porNome.get(t.nome_completo) ?? t);
      for (const t of novo.testes) if (!a.testes.some((v: any) => v.nome_completo === t.nome_completo)) testes.push(t);
      return { ...a, compilou: true, erro: null, diagnosticos: novo.diagnosticos, testes };
    });
    for (const a of novos) if (!juntos.some((x: any) => x.arquivo === a.arquivo)) juntos.push(a);
    const r = recontarTestes({ ...antigo, arquivos: juntos });
    const daVez = novos.flatMap((a) => a.testes);
    const falhas = daVez.filter((t) => t.situacao === 'falhou').length;
    const ok = !r.falhou && !r.com_erro;
    const ms = Math.round(performance.now() - inicio);
    definir({
      testesResultado: r,
      testesTexto: `${plural(daVez.length - falhas, 'passou', 'passaram')} de ${plural(daVez.length, 'teste repetido', 'testes repetidos')}${falhas ? `, ${plural(falhas, 'falhou', 'falharam')}` : ''}. No total, ${r.passou} de ${r.passou + r.falhou + r.pulado} passam.`,
      testesTom: ok ? 'tudo-certo' : 'falhou',
      testesRodandoNomes: [],
    });
    definirRodando(false, `Testes repetidos: ${daVez.length - falhas} passaram, ${falhas} falharam (${ms} ms).`, falhas ? 'ruim' : 'bom');
  } catch (e) {
    const texto = (e as ErroParado).parado ? 'Testes interrompidos.' : `Falha: ${(e as Error).message}`;
    definir({ testesTexto: texto, testesTom: '', testesRodandoNomes: [] });
    definirRodando(false, texto);
  }
}

/** Repete só os testes que falharam na última vez. */
export function repetirFalhas() {
  const f = testesQueFalharam();
  if (!f.length) return aviso('Nenhum teste falhou na última vez.');
  return rodarTestesEscolhidos(f);
}

/** Vai para onde o teste está escrito (ou para a linha da falha). */
export function irParaTeste(t: any, arquivo: string) {
  const linha = t.local_linha || t.linha;
  if (!linha) return abrirAba(t.local_arquivo || arquivo);
  irPara(linha, 1, undefined, t.local_linha ? t.local_arquivo : t.arquivo || arquivo);
}

export function criarArquivoDeTeste() {
  if (projetoExercicio) return;
  const base = projeto.principal.replace(/\.gandr$/, '');
  const nomes = projeto.arquivos.map((a) => a.nome);
  let nome = `${base}.teste.gandr`;
  for (let i = 2; nomes.includes(nome); i++) nome = `${base}${i}.teste.gandr`;
  const modulo = nomeBase(base);
  const texto =
    'importar { teste, afirmar } de testes;\n' +
    `// importar { minhaFunção } de "${modulo}"\n\n` +
    'teste("um exemplo", funcao() {\n    afirmar.igual(1 + 1, 2);\n});\n';
  guardarEstadoAba();
  GP().criarArquivo(projeto, nome, texto);
  delete projeto.temporario;
  carregarAtivo();
  salvarAgora();
  aviso(`Arquivo criado: ${nome}`);
}

// ===== tema ==================================================================================

type ComTransicao = Document & {
  startViewTransition?: (mudar: () => void) => { ready: Promise<void>; finished: Promise<void> };
};

/** De onde o círculo da troca de tema nasce: o ponto clicado, ou o botão do tema, ou o canto de cima. */
function origemDoTema(e?: { clientX?: number; clientY?: number } | null) {
  if (e && typeof e.clientX === 'number' && typeof e.clientY === 'number' && (e.clientX || e.clientY)) {
    return { x: e.clientX, y: e.clientY };
  }
  const bt = document.getElementById('btTema');
  const r = bt && bt.offsetParent !== null ? bt.getBoundingClientRect() : null;
  if (r && r.width) return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
  return { x: window.innerWidth - 40, y: 28 };
}

/**
 * Faz uma troca de aparência. Onde o navegador tem View Transitions, a página nova entra num círculo que
 * cresce a partir do ponto clicado até cobrir a janela; sem ela, ou com movimento reduzido, a troca é direta.
 */
function trocarComCirculo(aplicar: () => void, e?: { clientX?: number; clientY?: number } | null) {
  const doc = document as ComTransicao;
  const reduzido = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  // A WebKitGTK (app de computador no Linux) cai ao fazer a transição sem composição; lá a troca é direta.
  const webkitGtk = /Linux/.test(navigator.userAgent) && /AppleWebKit/.test(navigator.userAgent) && !/Chrom/.test(navigator.userAgent);
  if (!doc.startViewTransition || reduzido || webkitGtk) {
    aplicar();
    return;
  }
  const { x, y } = origemDoTema(e);
  const raio = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y));
  document.documentElement.classList.add('trocando-tema');
  let transicao: { ready: Promise<void>; finished: Promise<void> };
  try {
    transicao = doc.startViewTransition(() => flushSync(aplicar));
  } catch {
    document.documentElement.classList.remove('trocando-tema');
    aplicar();
    return;
  }
  transicao.ready
    .then(() => {
      document.documentElement.animate(
        { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${raio}px at ${x}px ${y}px)`] },
        { duration: 560, easing: 'cubic-bezier(0.22, 1, 0.36, 1)', pseudoElement: '::view-transition-new(root)' },
      );
    })
    .catch(() => {});
  transicao.finished.finally(() => document.documentElement.classList.remove('trocando-tema'));
}

/** Troca entre o claro e o escuro da família escolhida. */
export function alternarTema(e?: { clientX?: number; clientY?: number } | null) {
  const novo = ler().tema === 'escuro' ? 'claro' : 'escuro';
  trocarComCirculo(() => {
    document.documentElement.dataset.tema = novo;
    lembrar('gandr.tema', novo);
    definir({ tema: novo });
  }, e);
}

// ===== começo ================================================================================

const BOAS_VINDAS = `// Bem-vindo ao editor do Gandr! Tudo roda no seu navegador.
// Executar${semTeclado() ? '' : ' (Ctrl+Enter)'} roda o programa; Passo a passo mostra a memória.

funcao fatorial(n: inteiro): inteiro {
    se n <= 1 {
        retorna 1;
    }
    retorna n * fatorial(n - 1);
}

var notas = [7, 9, 4];
var soma = 0;
para cada nota em notas {
    soma += nota;
}
escreva("Soma das notas: \${soma}");
escreva("5! = \${fatorial(5)}");
`;

function projetoInicial(): Projeto {
  const ultimo = ler().preferencias.ultimoProjeto && armazem.carregar(ler().preferencias.ultimoProjeto!);
  if (ultimo) return ultimo;
  const primeiro = listarProjetos()[0];
  const guardado = primeiro && armazem.carregar(primeiro.id);
  if (guardado) return guardado;
  const migrado = armazem.migrarAntigo();
  if (migrado && migrado.arquivos[0].texto.trim()) return migrado;
  return GP().novoProjeto('Meu projeto', [{ nome: 'programa.gandr', texto: BOAS_VINDAS }]);
}

let comecou = false;
/** Chamado quando o editor já está montado na página. */
export async function comecar() {
  if (comecou) return;
  comecou = true;
  definir({ preferencias: lerPreferencias() });
  mudarPreferencias({});
  prepararExemplos();
  await guarda.carregarReserva();
  projeto = GP().arrumar(projetoInicial());
  sincronizado();
  definir({ entrada: projeto.entrada || '' });
  const doLink = await projetoDoLink();
  const veioDaUrl = !doLink && (turma.atividade ? await turma.abrirAtividade() : (await exercicioDaUrl()) || (await exercicioQueEstavaAberto()));
  if (veioDaUrl) turma.acompanharDicas();
  if (!veioDaUrl && !doLink) {
    carregarAtivo();
    salvarAgora();
  }
  const painel = ler().preferencias.painel as Aba;
  if (!veioDaUrl && ler().preferencias.lembrarPainel !== false && painel !== 'Saida' && painel !== 'Exercicio' && ABAS.includes(painel)) mostrarAba(painel);
  // no telefone o programa vem primeiro; o painel de antes continua a um toque
  if (!veioDaUrl) definir({ visao: 'codigo' });
  window.addEventListener('hashchange', () => void projetoDoLink());
  vigiarGuarda();
  void lembrarDeBaixar();
  if (NATIVO) {
    void abrirDoSistema();
    void aoAbrirDoSistema(() => void abrirDoSistema());
    void aoPedirParaLigar(perguntarDoNavegador);
    setTimeout(() => void procurarVersaoNova(), 5000);
  }
}

// ===== aba Big O ===============================================================================

let pedidoBigO = 0;

/** Lê as funções do arquivo ativo com o palpite pela leitura dos laços (não roda nada). */
export async function listarComplexidade() {
  const p = atual();
  if (!p || ler().carga !== 'pronto') return;
  const pedido = ++pedidoBigO;
  try {
    const r = await auxiliar.chamar('complexidadeFuncoes', GP().paraVm(p, p.ativo));
    if (pedido !== pedidoBigO) return;
    const funcoes: FuncaoBigO[] = r.funcoes || [];
    const b = ler().bigO;
    const escolha = funcoes.some((f) => f.nome === b.escolha)
      ? b.escolha
      : (funcoes.find((f) => f.casos.length) || funcoes[0])?.nome || '';
    // as funções marcadas para comparar: as que ainda existem, ou todas as que dá para medir
    const mediveis = funcoes.filter((f) => f.casos.length).map((f) => f.nome);
    const ficam = mediveis.filter((n) => b.comparar.nomes.includes(n));
    const nomes = ficam.length ? ficam : mediveis.slice(0, MAXIMO_COMPARAR);
    definir({ bigO: { ...b, funcoes, escolha, comparar: { ...b.comparar, nomes } } });
  } catch {
    // o núcleo auxiliar reinicia sozinho; a lista fica como estava
  }
}

export function escolherFuncaoBigO(nome: string) {
  definir((s) => ({ bigO: { ...s.bigO, escolha: nome } }));
}

/** Quantas funções cabem lado a lado no gráfico da comparação. */
export const MAXIMO_COMPARAR = 6;

export function escolherModoBigO(modo: 'uma' | 'comparar') {
  definir((s) => ({ bigO: { ...s.bigO, modo } }));
}

/** Marca ou desmarca uma função na comparação, mantendo a ordem do arquivo. */
export function alternarComparacaoBigO(nome: string) {
  definir((s) => {
    const cmp = s.bigO.comparar;
    const marcada = cmp.nomes.includes(nome);
    if (!marcada && cmp.nomes.length >= MAXIMO_COMPARAR) return {};
    const nomes = s.bigO.funcoes.map((f) => f.nome).filter((n) => (n === nome ? !marcada : cmp.nomes.includes(n)));
    return { bigO: { ...s.bigO, comparar: { ...cmp, nomes } } };
  });
}

export function escolherCasoComparacao(caso: string) {
  definir((s) => ({ bigO: { ...s.bigO, comparar: { ...s.bigO.comparar, caso } } }));
}

/** O caso de uma função na comparação: o escolhido, se ela aceita; se não, o único que ela tem. */
export function casoNaComparacao(f: FuncaoBigO, caso: string) {
  return f.casos.some((k) => k.chave === caso) ? caso : f.casos[0]?.chave ?? '';
}

/** Mede as funções marcadas, uma de cada vez, com a mesma entrada. */
export async function medirComparacao() {
  const b = ler().bigO;
  const fs = b.funcoes.filter((f) => f.casos.length && b.comparar.nomes.includes(f.nome));
  if (!fs.length || ler().rodando) return;
  const p = atual();
  if (!p) return;
  salvarAgora();
  const projeto = GP().paraVm(p, p.ativo);
  const caso = b.comparar.caso;
  const casos = Object.fromEntries(fs.map((f) => [f.nome, casoNaComparacao(f, caso)]));
  definir({ bigO: { ...b, comparar: { ...b.comparar, medidas: {}, casos, medindo: fs[0].nome, erro: '', desatualizado: false } } });
  const mudar = (m: Partial<ComparacaoBigO>) => definir((s) => ({ bigO: { ...s.bigO, comparar: { ...s.bigO.comparar, ...m } } }));
  definirRodando(true, `Medindo ${fs.length} funções...`);
  try {
    for (const [i, f] of fs.entries()) {
      mudar({ medindo: f.nome });
      situacao(`Medindo ${f.nome} (${i + 1} de ${fs.length})...`);
      const r = await execucao.chamar('complexidadeMedir', projeto, f.nome, casos[f.nome]);
      const erro = r.erro || (!r.pontos ? r.diagnosticos?.[0]?.mensagem || 'o programa não compilou' : '');
      if (erro) {
        mudar({ medindo: null, erro: `${f.nome}: ${erro}` });
        definirRodando(false, `Não foi possível medir ${f.nome}.`, 'ruim');
        return;
      }
      definir((s) => ({ bigO: { ...s.bigO, comparar: { ...s.bigO.comparar, medidas: { ...s.bigO.comparar.medidas, [f.nome]: r as MedidaBigO } } } }));
    }
    mudar({ medindo: null });
    definirRodando(false, `Comparação de ${fs.length} funções concluída.`, 'bom');
  } catch (e) {
    mudar({ medindo: null });
    if ((e as ErroParado).parado) definirRodando(false, 'Medição interrompida.');
    else definirRodando(false, `Falha: ${(e as Error).message}`, 'ruim');
  }
}

/** Mede a função escolhida nos casos que ela aceita, um de cada vez, para o painel ir enchendo. */
export async function medirComplexidade() {
  const b = ler().bigO;
  const f = b.funcoes.find((x) => x.nome === b.escolha);
  if (!f || !f.casos.length || ler().rodando) return;
  const p = atual();
  if (!p) return;
  salvarAgora();
  const projeto = GP().paraVm(p, p.ativo);
  definir({ bigO: { ...b, medidaDe: f.nome, medidas: {}, medindo: f.casos[0].chave, erro: '', desatualizado: false } });
  definirRodando(true, `Medindo ${f.nome}...`);
  try {
    for (const caso of f.casos) {
      definir((s) => ({ bigO: { ...s.bigO, medindo: caso.chave } }));
      if (f.casos.length > 1) situacao(`Medindo ${f.nome} com a entrada ${caso.rotulo}...`);
      const r = await execucao.chamar('complexidadeMedir', projeto, f.nome, caso.chave);
      if (r.erro) {
        definir((s) => ({ bigO: { ...s.bigO, medindo: null, erro: r.erro } }));
        definirRodando(false, `Não foi possível medir ${f.nome}.`, 'ruim');
        return;
      }
      definir((s) => ({ bigO: { ...s.bigO, medidas: { ...s.bigO.medidas, [caso.chave]: r as MedidaBigO } } }));
    }
    definir((s) => ({ bigO: { ...s.bigO, medindo: null } }));
    definirRodando(false, `Medição de ${f.nome} concluída.`, 'bom');
  } catch (e) {
    definir((s) => ({ bigO: { ...s.bigO, medindo: null } }));
    if ((e as ErroParado).parado) definirRodando(false, 'Medição interrompida.');
    else definirRodando(false, `Falha: ${(e as Error).message}`, 'ruim');
  }
}
