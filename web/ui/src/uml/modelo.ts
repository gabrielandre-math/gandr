// Modelo dos diagramas UML do editor: o mesmo JSON "gandr-uml" que o núcleo
// escreve (crates/gandr_diagramas/src/uml/json.rs). O editor lê, muda e grava
// esse JSON; nada aqui conhece o desenho, que fica em desenho.ts.
import { larguraCaixa, alturaCaixa, larguraTexto, TAMANHO, CABECA_VIDA } from './medida';
import { encaixar, religar, type Caixa } from './encaixe';

export interface Linha { texto: string; sublinhado?: boolean; italico?: boolean }

export interface No {
  id: string;
  forma: string;
  nome: string;
  estereotipo: string | null;
  x: number;
  y: number;
  l: number;
  a: number;
  secoes: Linha[][];
  pai?: string;
  italico?: boolean;
  sublinhado?: boolean;
  divisoes?: number[];
  serie?: [number, number][];
}

export interface Mensagem { texto: string; ida: boolean }

export interface Ligacao {
  id: string;
  tipo: string;
  de: string;
  para: string;
  rotulo: string | null;
  multDe: string | null;
  multPara: string | null;
  y?: number;
  pontos?: [number, number][];
  mensagens?: Mensagem[];
}

export type Origem = 'codigo' | 'execucao' | 'rascunho';

export interface Diagrama {
  formato: 'gandr-uml';
  versao: 1;
  tipo: string;
  titulo: string;
  origem: Origem;
  nos: No[];
  ligacoes: Ligacao[];
  avisos: string[];
}

export interface TipoDiagrama {
  id: string;
  nome: string;
  /** Nome curto, para a lista e os botões. */
  curto: string;
  moldura: string;
  execucao: boolean;
  grupo: 'estrutura' | 'comportamento';
  /** O que o campo "foco" escolhe, quando o diagrama tem um. */
  foco?: string;
}

/** Os 14 diagramas da UML 2.5, na ordem da especificação (a mesma de gandr_diagramas::uml::TIPOS). */
export const TIPOS: TipoDiagrama[] = [
  { id: 'classes', nome: 'Diagrama de classes', curto: 'Classes', moldura: 'pkg', execucao: false, grupo: 'estrutura' },
  { id: 'objetos', nome: 'Diagrama de objetos', curto: 'Objetos', moldura: 'pkg', execucao: true, grupo: 'estrutura', foco: 'Parar na chamada' },
  { id: 'pacotes', nome: 'Diagrama de pacotes', curto: 'Pacotes', moldura: 'pkg', execucao: false, grupo: 'estrutura' },
  { id: 'componentes', nome: 'Diagrama de componentes', curto: 'Componentes', moldura: 'cmp', execucao: false, grupo: 'estrutura' },
  { id: 'estrutura', nome: 'Diagrama de estrutura composta', curto: 'Estrutura composta', moldura: 'class', execucao: false, grupo: 'estrutura', foco: 'Classe' },
  { id: 'implantacao', nome: 'Diagrama de implantação', curto: 'Implantação', moldura: 'dep', execucao: false, grupo: 'estrutura' },
  { id: 'perfil', nome: 'Diagrama de perfil', curto: 'Perfil', moldura: 'profile', execucao: false, grupo: 'estrutura' },
  { id: 'casos_de_uso', nome: 'Diagrama de casos de uso', curto: 'Casos de uso', moldura: 'uc', execucao: false, grupo: 'comportamento' },
  { id: 'atividade', nome: 'Diagrama de atividade', curto: 'Atividade', moldura: 'act', execucao: false, grupo: 'comportamento', foco: 'Função' },
  { id: 'estados', nome: 'Diagrama de máquina de estados', curto: 'Máquina de estados', moldura: 'stm', execucao: true, grupo: 'comportamento', foco: 'Classe' },
  { id: 'sequencia', nome: 'Diagrama de sequência', curto: 'Sequência', moldura: 'sd', execucao: true, grupo: 'comportamento', foco: 'Método' },
  { id: 'comunicacao', nome: 'Diagrama de comunicação', curto: 'Comunicação', moldura: 'sd', execucao: true, grupo: 'comportamento', foco: 'Método' },
  { id: 'visao_geral', nome: 'Diagrama de visão geral da interação', curto: 'Visão geral da interação', moldura: 'sd', execucao: false, grupo: 'comportamento' },
  { id: 'tempo', nome: 'Diagrama de tempo', curto: 'Tempo', moldura: 'sd', execucao: true, grupo: 'comportamento', foco: 'Classe' },
];

export const tipoDe = (id: string) => TIPOS.find((t) => t.id === id) ?? TIPOS[0]!;

// ===== peças de cada diagrama =====================================================================

export interface Peca {
  forma: string;
  rotulo: string;
  /** Nome que o elemento novo recebe. */
  nome: string;
  estereotipo?: string;
  secoes?: string[][];
  sublinhado?: boolean;
}

const NOTA: Peca = { forma: 'nota', rotulo: 'Nota', nome: 'Escreva aqui' };

export const PECAS: Record<string, Peca[]> = {
  classes: [
    { forma: 'classe', rotulo: 'Classe', nome: 'Classe', secoes: [['- atributo: Texto'], ['+ operacao(): Nada']] },
    { forma: 'interface', rotulo: 'Interface', nome: 'Interface', estereotipo: 'interface', secoes: [[], ['+ operacao(): Nada']] },
    { forma: 'enumeracao', rotulo: 'Enumeração', nome: 'Enumeracao', estereotipo: 'enumeração', secoes: [['PRIMEIRO', 'SEGUNDO']] },
    { forma: 'pacote', rotulo: 'Pacote', nome: 'pacote' },
    NOTA,
  ],
  objetos: [
    { forma: 'objeto', rotulo: 'Objeto', nome: 'objeto: Classe', sublinhado: true, secoes: [['campo = valor']] },
    NOTA,
  ],
  pacotes: [
    { forma: 'pacote', rotulo: 'Pacote', nome: 'pacote' },
    { forma: 'classe', rotulo: 'Classe', nome: 'Classe', secoes: [] },
    NOTA,
  ],
  componentes: [
    { forma: 'componente', rotulo: 'Componente', nome: 'Componente', estereotipo: 'componente', secoes: [] },
    { forma: 'bola', rotulo: 'Interface oferecida', nome: 'Servico' },
    { forma: 'soquete', rotulo: 'Interface exigida', nome: 'Servico' },
    { forma: 'artefato', rotulo: 'Artefato', nome: 'programa.gandr', estereotipo: 'artefato' },
    { forma: 'porta', rotulo: 'Porta', nome: '' },
    { forma: 'pacote', rotulo: 'Pacote', nome: 'pacote' },
    NOTA,
  ],
  estrutura: [
    { forma: 'classe', rotulo: 'Classe', nome: 'Todo', secoes: [] },
    { forma: 'parte', rotulo: 'Parte', nome: 'parte: Tipo' },
    { forma: 'porta', rotulo: 'Porta', nome: '' },
    { forma: 'colaboracao', rotulo: 'Colaboração', nome: 'Colaboracao' },
    NOTA,
  ],
  implantacao: [
    { forma: 'no_implantacao', rotulo: 'Nó', nome: 'Servidor', estereotipo: 'dispositivo' },
    { forma: 'artefato', rotulo: 'Artefato', nome: 'programa.gandr', estereotipo: 'artefato' },
    { forma: 'componente', rotulo: 'Componente', nome: 'Componente', estereotipo: 'componente', secoes: [] },
    NOTA,
  ],
  perfil: [
    { forma: 'pacote', rotulo: 'Perfil', nome: 'Perfil', estereotipo: 'perfil' },
    { forma: 'estereotipo', rotulo: 'Estereótipo', nome: 'Entidade', estereotipo: 'estereótipo', secoes: [[]] },
    { forma: 'metaclasse', rotulo: 'Metaclasse', nome: 'Class', estereotipo: 'metaclasse', secoes: [] },
    NOTA,
  ],
  casos_de_uso: [
    { forma: 'ator', rotulo: 'Ator', nome: 'Ator' },
    { forma: 'caso_uso', rotulo: 'Caso de uso', nome: 'Fazer algo' },
    { forma: 'sistema', rotulo: 'Sistema', nome: 'Sistema' },
    NOTA,
  ],
  atividade: [
    { forma: 'inicial', rotulo: 'Início', nome: '' },
    { forma: 'acao', rotulo: 'Ação', nome: 'Fazer algo' },
    { forma: 'acao_chamada', rotulo: 'Chamada', nome: 'chamar()' },
    { forma: 'decisao', rotulo: 'Decisão', nome: '' },
    { forma: 'barra', rotulo: 'Bifurcação', nome: '' },
    { forma: 'envio', rotulo: 'Enviar sinal', nome: 'escreva' },
    { forma: 'recepcao', rotulo: 'Receber sinal', nome: 'leia' },
    { forma: 'no_objeto', rotulo: 'Objeto', nome: 'Pedido', secoes: [] },
    { forma: 'particao', rotulo: 'Partição', nome: 'Responsável' },
    { forma: 'final', rotulo: 'Fim', nome: '' },
    { forma: 'final_fluxo', rotulo: 'Fim de fluxo', nome: '' },
    NOTA,
  ],
  estados: [
    { forma: 'inicial', rotulo: 'Inicial', nome: '' },
    { forma: 'estado', rotulo: 'Estado', nome: 'Estado', secoes: [] },
    { forma: 'escolha', rotulo: 'Escolha', nome: '' },
    { forma: 'barra', rotulo: 'Bifurcação', nome: '' },
    { forma: 'historico', rotulo: 'Histórico', nome: 'H' },
    { forma: 'final', rotulo: 'Final', nome: '' },
    { forma: 'terminar', rotulo: 'Terminar', nome: '' },
    NOTA,
  ],
  sequencia: [
    { forma: 'linha_vida', rotulo: 'Linha de vida', nome: 'obj: Classe' },
    { forma: 'linha_vida_ator', rotulo: 'Ator', nome: 'Usuário' },
    { forma: 'ativacao', rotulo: 'Ativação', nome: '' },
    { forma: 'fragmento', rotulo: 'Fragmento', nome: 'alt', secoes: [['[condição]', '[senão]']] },
    { forma: 'ref', rotulo: 'Referência', nome: 'Outra interação' },
    NOTA,
  ],
  comunicacao: [
    { forma: 'objeto', rotulo: 'Objeto', nome: 'obj: Classe', sublinhado: true, secoes: [] },
    { forma: 'ator', rotulo: 'Ator', nome: 'Usuário' },
    NOTA,
  ],
  visao_geral: [
    { forma: 'inicial', rotulo: 'Início', nome: '' },
    { forma: 'ref', rotulo: 'Referência', nome: 'Interação' },
    { forma: 'moldura', rotulo: 'Interação', nome: 'a -> b: pedir()' },
    { forma: 'decisao', rotulo: 'Decisão', nome: '' },
    { forma: 'barra', rotulo: 'Bifurcação', nome: '' },
    { forma: 'final', rotulo: 'Fim', nome: '' },
    NOTA,
  ],
  tempo: [
    { forma: 'linha_tempo', rotulo: 'Linha do tempo', nome: 'objeto', secoes: [['Ligado', 'Desligado'], ['', 'desligar']] },
    NOTA,
  ],
};

export interface TipoLigacao { id: string; rotulo: string; padrao?: string }

const ANCORA: TipoLigacao = { id: 'ancora', rotulo: 'Âncora de nota' };

/** Tipos de ligação que cada diagrama aceita; o primeiro é o que a ligação nova recebe. */
export const LIGACOES: Record<string, TipoLigacao[]> = {
  classes: [
    { id: 'associacao', rotulo: 'Associação' },
    { id: 'associacao_dirigida', rotulo: 'Associação dirigida' },
    { id: 'agregacao', rotulo: 'Agregação' },
    { id: 'composicao', rotulo: 'Composição' },
    { id: 'aninhamento', rotulo: 'Aninhamento' },
    { id: 'heranca', rotulo: 'Herança' },
    { id: 'realizacao', rotulo: 'Realização' },
    { id: 'dependencia', rotulo: 'Dependência' },
    ANCORA,
  ],
  objetos: [{ id: 'ligacao_objeto', rotulo: 'Vínculo' }, ANCORA],
  pacotes: [
    { id: 'dependencia', rotulo: 'Importação', padrao: '«importa»' },
    { id: 'dependencia', rotulo: 'Dependência' },
    ANCORA,
  ],
  componentes: [
    { id: 'conector', rotulo: 'Conector' },
    { id: 'dependencia', rotulo: 'Dependência', padrao: '«usa»' },
    { id: 'realizacao', rotulo: 'Realização' },
    ANCORA,
  ],
  estrutura: [{ id: 'conector', rotulo: 'Conector' }, { id: 'dependencia', rotulo: 'Dependência' }, ANCORA],
  implantacao: [
    { id: 'associacao', rotulo: 'Comunicação' },
    { id: 'dependencia', rotulo: 'Manifestação', padrao: '«manifesta»' },
    { id: 'dependencia', rotulo: 'Implanta', padrao: '«implanta»' },
    ANCORA,
  ],
  perfil: [
    { id: 'extensao_perfil', rotulo: 'Extensão' },
    { id: 'heranca', rotulo: 'Generalização' },
    { id: 'dependencia', rotulo: 'Aplicação', padrao: '«aplica»' },
    ANCORA,
  ],
  casos_de_uso: [
    { id: 'associacao', rotulo: 'Associação' },
    { id: 'inclusao', rotulo: 'Inclusão', padrao: '«include»' },
    { id: 'extensao', rotulo: 'Extensão', padrao: '«extend»' },
    { id: 'generalizacao_uc', rotulo: 'Generalização' },
    ANCORA,
  ],
  atividade: [{ id: 'fluxo', rotulo: 'Fluxo' }, ANCORA],
  estados: [{ id: 'transicao', rotulo: 'Transição' }, ANCORA],
  sequencia: [
    { id: 'mensagem', rotulo: 'Mensagem' },
    { id: 'assincrona', rotulo: 'Mensagem assíncrona' },
    { id: 'resposta', rotulo: 'Resposta' },
    { id: 'criacao', rotulo: 'Criação', padrao: '«cria»' },
  ],
  comunicacao: [{ id: 'ligacao_objeto', rotulo: 'Vínculo' }, ANCORA],
  visao_geral: [{ id: 'fluxo', rotulo: 'Fluxo' }, ANCORA],
  tempo: [ANCORA],
};

/** Nome de cada forma, para o inspetor. */
export function nomeDaForma(forma: string): string {
  for (const lista of Object.values(PECAS)) {
    const p = lista.find((x) => x.forma === forma);
    if (p) return p.rotulo;
  }
  const outros: Record<string, string> = {
    tipo_dado: 'Tipo de dado',
    parte_ref: 'Parte por referência',
    escolha: 'Escolha',
    moldura: 'Interação',
  };
  return outros[forma] ?? forma;
}

export function rotuloDaLigacao(tipo: string): string {
  for (const lista of Object.values(LIGACOES)) {
    const t = lista.find((x) => x.id === tipo);
    if (t) return t.rotulo;
  }
  const outros: Record<string, string> = { ligacao_objeto: 'Vínculo', mensagem: 'Mensagem' };
  return outros[tipo] ?? tipo;
}

// ===== formas e o que cada uma aceita ==============================================================

/** Formas que guardam outras dentro (o elemento solto dentro delas passa a ser filho). */
const CONTEINERES = new Set(['pacote', 'sistema', 'particao', 'no_implantacao', 'componente', 'linha_vida', 'linha_vida_ator']);

/** O nó `c` pode guardar o nó `n` dentro dele (soltar `n` sobre `c` o põe lá). */
export function podeConter(d: Diagrama, c: No, n: No): boolean {
  if (c.id === n.id) return false;
  const vida = c.forma === 'linha_vida' || c.forma === 'linha_vida_ator';
  if (n.forma === 'ativacao') return vida;
  if (vida || n.forma === 'nota') return false;
  if (c.forma === 'classe') return d.tipo === 'estrutura' && ['parte', 'parte_ref', 'porta'].includes(n.forma);
  return CONTEINERES.has(c.forma);
}

/** O contêiner mais justo que cobre o centro de `n` (ou nenhum). */
export function conteinerPara(d: Diagrama, n: No): No | null {
  const cx = n.x + n.l / 2;
  const cy = n.y + n.a / 2;
  const fora = new Set([n.id, ...descendentes(d, n.id)]);
  let melhor: No | null = null;
  for (const c of d.nos) {
    if (fora.has(c.id) || !podeConter(d, c, n)) continue;
    const vida = c.forma.startsWith('linha_vida');
    const dentro = vida
      ? Math.abs(cx - (c.x + c.l / 2)) <= Math.max(c.l / 2, 14) && cy >= c.y + CABECA_VIDA && cy <= c.y + c.a
      : cx >= c.x && cx <= c.x + c.l && cy >= c.y && cy <= c.y + c.a;
    if (dentro && (!melhor || c.l * c.a < melhor.l * melhor.a)) melhor = c;
  }
  return melhor;
}

/** Formas com compartimentos de linhas (atributos, operações, valores). */
export const COM_SECOES = new Set(['classe', 'interface', 'enumeracao', 'tipo_dado', 'objeto', 'componente', 'estereotipo', 'metaclasse', 'estado', 'no_objeto', 'fragmento', 'linha_tempo']);

/** Formas de tamanho fixo (o cabo de redimensionar não aparece). */
export const TAMANHO_FIXO = new Set(['inicial', 'final', 'final_fluxo', 'historico', 'porta', 'bola', 'soquete', 'ator', 'terminar', 'decisao', 'escolha']);

/** Formas cujo tamanho acompanha o texto. */
const AUTOMATICO = new Set(['classe', 'interface', 'enumeracao', 'tipo_dado', 'objeto', 'estereotipo', 'metaclasse', 'no_objeto']);

/** Rótulos dos compartimentos de cada forma, para o inspetor. */
export function nomesDasSecoes(forma: string): string[] {
  switch (forma) {
    case 'classe':
    case 'tipo_dado':
    case 'interface':
      return ['Atributos', 'Operações'];
    case 'enumeracao':
      return ['Valores', 'Operações'];
    case 'objeto':
    case 'no_objeto':
      return ['Valores dos campos'];
    case 'estereotipo':
      return ['Etiquetas'];
    case 'estado':
      return ['Atividades internas'];
    case 'fragmento':
      return ['Guardas dos operandos'];
    case 'linha_tempo':
      return ['Estados', 'Eventos'];
    case 'componente':
    case 'metaclasse':
      return ['Linhas'];
    default:
      return [];
  }
}

/** Operadores dos fragmentos combinados (UML 2.5, 17.6.3). */
export const OPERADORES = ['alt', 'opt', 'loop', 'par', 'break', 'critical', 'neg', 'assert', 'strict', 'seq', 'ignore', 'consider'];

// ===== medidas ======================================================================================

/** Tamanho que a forma pede para o texto que tem. */
export function tamanhoPedido(n: No): { l: number; a: number } | null {
  switch (n.forma) {
    case 'classe':
    case 'interface':
    case 'enumeracao':
    case 'tipo_dado':
    case 'objeto':
    case 'estereotipo':
    case 'metaclasse':
    case 'no_objeto':
    case 'componente':
      return { l: larguraCaixa(n.nome, n.estereotipo, n.secoes), a: alturaCaixa(!!n.estereotipo, n.secoes) };
    case 'estado':
      if (n.secoes.every((s) => !s.length)) return { l: Math.ceil(Math.max(larguraTexto(n.nome, TAMANHO) + 48, 120)), a: 48 };
      return { l: larguraCaixa(n.nome, null, n.secoes), a: alturaCaixa(false, n.secoes) };
    case 'acao':
    case 'acao_chamada':
    case 'envio':
    case 'recepcao': {
      const linhas = n.nome.split('\n');
      const w = Math.max(...linhas.map((l) => larguraTexto(l, TAMANHO)));
      return { l: Math.ceil(Math.max(w + 32 + (n.forma === 'acao' ? 0 : 16), 110)), a: Math.max(linhas.length * 18 + 20, 40) };
    }
    case 'caso_uso':
      return { l: Math.max(larguraTexto(n.nome, TAMANHO) + 56, 150), a: 50 };
    case 'parte':
      return { l: Math.max(larguraTexto(n.nome, TAMANHO) + 32, 120), a: 44 };
    case 'artefato':
      return { l: Math.max(larguraTexto(n.nome, TAMANHO) + 56, 150), a: 56 };
    case 'linha_vida':
      return { l: Math.max(larguraTexto(n.nome, TAMANHO) + 28, 96), a: n.a };
    case 'nota': {
      const linhas = n.nome.split('\n');
      return { l: Math.max(...linhas.map((l) => larguraTexto(l, TAMANHO))) + 36, a: linhas.length * 18 + 22 };
    }
    case 'ref':
    case 'moldura': {
      const linhas = n.nome.split('\n');
      return { l: Math.max(Math.max(...linhas.map((l) => larguraTexto(l, TAMANHO))) + 48, 150), a: Math.max(linhas.length * 18 + 40, 60) };
    }
    default:
      return null;
  }
}

/** Ajusta o tamanho ao texto: as caixas de classificador seguem o texto, as demais só crescem. */
export function ajustarTamanho(n: No) {
  const t = tamanhoPedido(n);
  if (!t) return;
  if (AUTOMATICO.has(n.forma)) {
    n.l = t.l;
    n.a = t.a;
  } else {
    n.l = Math.max(n.l, t.l);
    n.a = Math.max(n.a, t.a);
  }
}

function tamanhoInicial(p: Peca, n: No) {
  const fixos: Record<string, [number, number]> = {
    inicial: [26, 26],
    final: [26, 26],
    final_fluxo: [26, 26],
    historico: [28, 28],
    decisao: [34, 34],
    escolha: [34, 34],
    barra: [140, 8],
    terminar: [20, 20],
    porta: [14, 14],
    bola: [18, 18],
    soquete: [20, 20],
    ator: [44, 78],
    pacote: [220, 150],
    sistema: [360, 300],
    particao: [240, 360],
    no_implantacao: [240, 160],
    colaboracao: [200, 84],
    linha_vida: [120, 360],
    linha_vida_ator: [60, 360],
    ativacao: [12, 80],
    fragmento: [320, 160],
    linha_tempo: [520, 120],
  };
  const f = fixos[p.forma];
  if (f) {
    n.l = f[0];
    n.a = f[1];
  }
  const t = tamanhoPedido(n);
  if (t) {
    n.l = Math.max(n.l, t.l);
    n.a = p.forma === 'linha_vida' ? n.a : Math.max(n.a, t.a);
  }
  if (p.forma === 'componente') {
    n.l = Math.max(n.l, 180);
    n.a = Math.max(n.a, 72);
  }
  if (p.forma === 'classe' && !p.secoes?.length) {
    n.l = Math.max(n.l, 120);
  }
  if (p.forma === 'fragmento') n.divisoes = [n.y + 80];
  if (p.forma === 'linha_tempo') n.serie = [[0, 0], [200, 1]];
  if (p.forma === 'linha_vida_ator') n.a = 360;
}

// ===== criar e mudar ================================================================================

export function novoId(d: Diagrama, prefixo: string): string {
  const usados = new Set([...d.nos.map((n) => n.id), ...d.ligacoes.map((g) => g.id)]);
  let i = d.nos.length + d.ligacoes.length + 1;
  while (usados.has(`${prefixo}${i}`)) i++;
  return `${prefixo}${i}`;
}

/** Elemento novo da peça `p`, com o centro em (x, y). */
export function novoNo(d: Diagrama, p: Peca, x: number, y: number): No {
  const n: No = {
    id: novoId(d, 'e'),
    forma: p.forma,
    nome: p.nome,
    estereotipo: p.estereotipo ?? null,
    x: 0,
    y: 0,
    l: 120,
    a: 60,
    secoes: (p.secoes ?? []).map((s) => s.map((texto) => ({ texto }))),
  };
  if (p.sublinhado) n.sublinhado = true;
  tamanhoInicial(p, n);
  n.x = Math.round(x - n.l / 2);
  n.y = Math.round(y - n.a / 2);
  if (n.divisoes) n.divisoes = [n.y + Math.round(n.a / 2)];
  return n;
}

export function novaLigacao(d: Diagrama, tipo: TipoLigacao, de: string, para: string): Ligacao {
  return { id: novoId(d, 'r'), tipo: tipo.id, de, para, rotulo: tipo.padrao ?? null, multDe: null, multPara: null };
}

export function vazio(tipo: string): Diagrama {
  return { formato: 'gandr-uml', versao: 1, tipo, titulo: tipoDe(tipo).nome, origem: 'rascunho', nos: [], ligacoes: [], avisos: [] };
}

export const copia = (d: Diagrama): Diagrama => structuredClone(d);

/** Os descendentes de um nó (filhos, netos...). */
export function descendentes(d: Diagrama, id: string): string[] {
  const r: string[] = [];
  const fila = [id];
  while (fila.length) {
    const atual = fila.shift()!;
    for (const n of d.nos) {
      if (n.pai === atual && !r.includes(n.id) && n.id !== id) {
        r.push(n.id);
        fila.push(n.id);
      }
    }
  }
  return r;
}

/** Tira os nós e tudo o que depende deles (filhos e ligações). */
export function apagar(d: Diagrama, ids: Iterable<string>) {
  const fora = new Set<string>();
  for (const id of ids) {
    fora.add(id);
    for (const f of descendentes(d, id)) fora.add(f);
  }
  d.nos = d.nos.filter((n) => !fora.has(n.id));
  d.ligacoes = d.ligacoes.filter((g) => !fora.has(g.id) && !fora.has(g.de) && !fora.has(g.para));
}

/** Retângulo que cobre o diagrama. */
export function limites(d: Diagrama): { x0: number; y0: number; x1: number; y1: number } {
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (const n of d.nos) {
    x0 = Math.min(x0, n.x);
    y0 = Math.min(y0, n.y);
    x1 = Math.max(x1, n.x + n.l);
    y1 = Math.max(y1, n.y + n.a);
  }
  for (const g of d.ligacoes) {
    for (const [x, y] of g.pontos ?? []) {
      x0 = Math.min(x0, x);
      y0 = Math.min(y0, y);
      x1 = Math.max(x1, x);
      y1 = Math.max(y1, y);
    }
  }
  if (!Number.isFinite(x0)) return { x0: 0, y0: 0, x1: 0, y1: 0 };
  return { x0, y0, x1, y1 };
}

/**
 * Junta um diagrama gerado de novo com o que a pessoa já tinha: quem tem o
 * mesmo id e a mesma forma fica onde ela deixou (com o texto novo do código),
 * e o resto vem do diagrama novo, num lugar livre. Os nomes conferem quando o
 * id mudou.
 */
export function juntar(antigo: Diagrama | null, novo: Diagrama): Diagrama {
  if (!antigo || antigo.tipo !== novo.tipo || !antigo.nos.length) return novo;
  const { r, antes } = manterPosicoes(antigo, novo);
  return acomodar(r, antes, antigo, novo);
}

/** Encaixa os nós novos entre os que ficaram e acerta as dobras das ligações. */
function acomodar(r: Diagrama, antes: Map<string, Caixa>, antigo: Diagrama, novo: Diagrama): Diagrama {
  encaixar(r, antes);
  religar(r, antigo, new Map(novo.nos.map((n) => [n.id, n])), chaveDoNo);
  return r;
}

function manterPosicoes(antigo: Diagrama, novo: Diagrama): { r: Diagrama; antes: Map<string, Caixa> } {
  const r = copia(novo);
  const antes = new Map<string, Caixa>();
  const porId = new Map(antigo.nos.map((n) => [n.id, n]));
  const porNome = new Map(antigo.nos.map((n) => [`${n.forma}\u0000${n.nome}`, n]));
  const deslocados = new Map<string, { dx: number; dy: number }>();
  for (const n of r.nos) {
    const v = porId.get(n.id)?.forma === n.forma && porId.get(n.id)?.nome === n.nome ? porId.get(n.id) : porNome.get(`${n.forma}\u0000${n.nome}`);
    if (!v || n.forma === 'ativacao') continue;
    antes.set(n.id, { x: v.x, y: v.y, l: v.l, a: v.a });
    // na sequência, a linha de vida só anda na horizontal: a altura vem da execução
    const dx = v.x - n.x;
    const dy = n.forma.startsWith('linha_vida') ? 0 : v.y - n.y;
    n.x = v.x;
    if (dy) n.y = v.y;
    deslocados.set(n.id, { dx, dy });
    if (n.forma !== 'linha_vida' && n.forma !== 'linha_vida_ator' && !AUTOMATICO.has(n.forma) && tamanhoPedido(n) === null) {
      n.l = v.l;
      n.a = v.a;
    }
  }
  // as ativações andam com a linha de vida
  for (const n of r.nos) {
    if (n.forma === 'ativacao' && n.pai && deslocados.has(n.pai)) {
      n.x += deslocados.get(n.pai)!.dx;
    }
  }
  return { r, antes };
}

export const chaveDoNo = (n: No) => `${n.forma}\u0000${n.nome}`;

/**
 * Atualização automática (ao executar, salvar ou abrir a aba): junta como o
 * `juntar`, mas o que a pessoa desenhou à mão e não veio de nenhum gerar
 * (`gerados` são as chaves do último gerar) fica, com as ligações dele.
 * Só sai o que veio do código e deixou de existir nele.
 */
export function juntarAuto(antigo: Diagrama | null, novo: Diagrama, gerados: Set<string>): Diagrama {
  if (!antigo || antigo.tipo !== novo.tipo || !antigo.nos.length) return novo;
  const { r, antes } = manterPosicoes(antigo, novo);
  const ficam = new Set(r.nos.map(chaveDoNo));
  const manuais = antigo.nos.filter((n) => !ficam.has(chaveDoNo(n)) && !gerados.has(chaveDoNo(n)));
  // ids do antigo para os do resultado: os gerados pela chave, os manuais com id novo se colidir
  const ids = new Map<string, string>();
  const porChave = new Map(r.nos.map((n) => [chaveDoNo(n), n.id]));
  for (const n of antigo.nos) {
    const id = porChave.get(chaveDoNo(n));
    if (id) ids.set(n.id, id);
  }
  for (const n of manuais) {
    const c = structuredClone(n);
    if (r.nos.some((x) => x.id === c.id) || r.ligacoes.some((g) => g.id === c.id)) c.id = novoId(r, 'e');
    ids.set(n.id, c.id);
    antes.set(c.id, { x: c.x, y: c.y, l: c.l, a: c.a });
    r.nos.push(c);
  }
  for (const n of manuais) {
    const novoNo = r.nos.find((x) => x.id === ids.get(n.id))!;
    if (novoNo.pai) {
      const p = ids.get(novoNo.pai);
      if (p) novoNo.pai = p;
      else delete novoNo.pai;
    }
  }
  const ehManual = new Set(manuais.map((n) => n.id));
  for (const g of antigo.ligacoes) {
    if (!ehManual.has(g.de) && !ehManual.has(g.para)) continue;
    const de = ids.get(g.de);
    const para = ids.get(g.para);
    if (!de || !para) continue;
    const c = structuredClone(g);
    c.de = de;
    c.para = para;
    if (r.nos.some((x) => x.id === c.id) || r.ligacoes.some((x) => x.id === c.id)) c.id = novoId(r, 'r');
    r.ligacoes.push(c);
  }
  return acomodar(r, antes, antigo, novo);
}

// ===== JSON =========================================================================================

const texto = (v: unknown, padrao = '') => (typeof v === 'string' ? v : padrao);
const numero = (v: unknown, padrao = 0) => (typeof v === 'number' && Number.isFinite(v) ? v : padrao);
const opcional = (v: unknown) => (typeof v === 'string' && v !== '' ? v : null);

function lerLinha(v: unknown): Linha {
  const o = (v && typeof v === 'object' ? v : {}) as Record<string, unknown>;
  const l: Linha = { texto: texto(o.texto) };
  if (o.sublinhado === true) l.sublinhado = true;
  if (o.italico === true) l.italico = true;
  return l;
}

/** Lê o JSON "gandr-uml" (texto ou objeto), conferindo cada campo. */
export function ler(entrada: string | unknown): Diagrama {
  const d = (typeof entrada === 'string' ? JSON.parse(entrada) : entrada) as Record<string, unknown>;
  if (!d || typeof d !== 'object' || d.formato !== 'gandr-uml') throw new Error('o arquivo não é um diagrama do Gandr (formato gandr-uml)');
  const tipo = TIPOS.some((t) => t.id === d.tipo) ? (d.tipo as string) : 'classes';
  const nos: No[] = (Array.isArray(d.nos) ? d.nos : []).flatMap((v: unknown) => {
    const o = (v && typeof v === 'object' ? v : null) as Record<string, unknown> | null;
    if (!o || typeof o.id !== 'string' || typeof o.forma !== 'string') return [];
    const n: No = {
      id: o.id,
      forma: o.forma,
      nome: texto(o.nome),
      estereotipo: opcional(o.estereotipo),
      x: numero(o.x),
      y: numero(o.y),
      l: Math.max(4, numero(o.l, 120)),
      a: Math.max(4, numero(o.a, 60)),
      secoes: (Array.isArray(o.secoes) ? o.secoes : []).map((s: unknown) => (Array.isArray(s) ? s.map(lerLinha) : [])),
    };
    if (typeof o.pai === 'string') n.pai = o.pai;
    if (o.italico === true) n.italico = true;
    if (o.sublinhado === true) n.sublinhado = true;
    if (Array.isArray(o.divisoes)) n.divisoes = o.divisoes.map((x: unknown) => numero(x));
    if (Array.isArray(o.serie)) {
      n.serie = o.serie.flatMap((p: unknown) => (Array.isArray(p) && p.length === 2 ? [[numero(p[0]), Math.max(0, Math.floor(numero(p[1])))] as [number, number]] : []));
    }
    return [n];
  });
  const ids = new Set(nos.map((n) => n.id));
  const ligacoes: Ligacao[] = (Array.isArray(d.ligacoes) ? d.ligacoes : []).flatMap((v: unknown) => {
    const o = (v && typeof v === 'object' ? v : null) as Record<string, unknown> | null;
    if (!o || typeof o.id !== 'string' || typeof o.tipo !== 'string') return [];
    if (!ids.has(o.de as string) || !ids.has(o.para as string)) return [];
    const g: Ligacao = {
      id: o.id,
      tipo: o.tipo,
      de: o.de as string,
      para: o.para as string,
      rotulo: opcional(o.rotulo),
      multDe: opcional(o.multDe),
      multPara: opcional(o.multPara),
    };
    if (typeof o.y === 'number') g.y = o.y;
    if (Array.isArray(o.pontos)) {
      g.pontos = o.pontos.flatMap((p: unknown) => (Array.isArray(p) && p.length === 2 ? [[numero(p[0]), numero(p[1])] as [number, number]] : []));
    }
    if (Array.isArray(o.mensagens)) {
      g.mensagens = o.mensagens.flatMap((m: unknown) => {
        const x = (m && typeof m === 'object' ? m : null) as Record<string, unknown> | null;
        return x ? [{ texto: texto(x.texto), ida: x.ida !== false }] : [];
      });
    }
    return [g];
  });
  const origem = (['codigo', 'execucao', 'rascunho'] as const).find((o) => o === d.origem) ?? 'rascunho';
  return {
    formato: 'gandr-uml',
    versao: 1,
    tipo,
    titulo: texto(d.titulo, tipoDe(tipo).nome),
    origem,
    nos,
    ligacoes,
    avisos: (Array.isArray(d.avisos) ? d.avisos : []).filter((a: unknown): a is string => typeof a === 'string'),
  };
}

/** JSON para gravar (com recuo, para o arquivo ficar legível num diff). */
export function gravar(d: Diagrama): string {
  const arredondar = (v: number) => Math.round(v * 10) / 10;
  const limpo = {
    ...d,
    nos: d.nos.map((n) => ({ ...n, x: arredondar(n.x), y: arredondar(n.y), l: arredondar(n.l), a: arredondar(n.a) })),
  };
  return `${JSON.stringify(limpo, null, 1)}\n`;
}
