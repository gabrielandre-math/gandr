import { create } from 'zustand';
import type { GrupoDeExemplos } from './legado';
import type { Flutuante } from './editor/selecao';
import { recordar } from './util';
import type { SituacaoDaGuarda } from './guarda';

export type Severidade = 'erro' | 'aviso' | 'dica';
export interface Posicao {
  linha: number;
  coluna: number;
}
export interface Diagnostico {
  codigo: string;
  severidade: Severidade;
  mensagem: string;
  sugestao?: string;
  explicacao?: string;
  linha?: number;
  coluna?: number;
  fim?: Posicao;
  arquivo?: string;
  pilha?: { funcao: string; linha: number; coluna: number; arquivo?: string }[];
  proibida?: boolean;
  execucao?: boolean;
}

export interface ErroDoPrograma {
  codigo: string;
  mensagem: string;
  linha?: number;
  coluna?: number;
  arquivo?: string;
}

/** O que a caixa de erro embaixo da saída mostra. */
export type CaixaDeErro =
  | { tipo: 'compilacao'; erros: Diagnostico[]; titulo?: string }
  | { tipo: 'execucao'; erro: ErroDoPrograma; diagnosticos: Diagnostico[]; titulo?: string };

export const ABAS = ['Saida', 'Problemas', 'Memoria', 'Fluxo', 'Mesa', 'Complexidade', 'Diagramas', 'Terminal', 'Testes', 'Exercicio'] as const;
export type Aba = (typeof ABAS)[number];

/** Os sons de teclado que dá para escolher (nomes e receitas em editor/digitacao.ts). */
export const TIMBRES_DIGITACAO = ['suave', 'mecanico', 'madeira', 'maquina', 'gota'] as const;
export type TimbreDigitacao = (typeof TIMBRES_DIGITACAO)[number];

export interface Preferencias {
  ultimoProjeto: string | null;
  nivelPadrao: string;
  entradaInterativa: boolean;
  tamanhoFonte: number;
  mostrarEntrada: boolean;
  lembrarPainel: boolean;
  painel: string;
  familia: string;
  fonteInterface: string;
  fonteCodigo: string;
  ligaduras: boolean;
  /** Tipo depois de `var` e nome do parâmetro no meio do código, em cinza. */
  dicasNoCodigo: boolean;
  densidade: 'confortavel' | 'compacta';
  barraSoIcones: boolean;
  guiaVisto: boolean;
  /** Troca as animações por mudanças diretas, mesmo sem o pedido do sistema. */
  reduzirAnimacoes: boolean;
  /** As letras novas surgem com um fade curto e o cursor desliza. */
  animarDigitacao: boolean;
  /** Som de teclado bem baixo ao digitar (mudo no modo prova). */
  somDigitacao: boolean;
  /** Volume do som de teclado, de 0 a 100. */
  volumeDigitacao: number;
  /** Qual som de teclado toca (Suave, Mecânico, Madeira, Máquina de escrever, Gota). */
  timbreDigitacao: TimbreDigitacao;
  /** O app de computador avisa quando sai uma versão nova. */
  avisarVersaoNova: boolean;
  /** Passos por segundo do botão Reproduzir. */
  velocidade: number;
  /** A Memória mostra também o montão com as setas do que já está desenhado. */
  verReferencias: boolean;
  /** Ajuda da IA: desligada até o aluno ligar e escolher um provedor. */
  iaLigada: boolean;
  iaProvedor: string;
  /** Endereço escrito pelo aluno (vazio: o padrão do provedor). */
  iaEndereco: string;
  iaModelo: string;
  /** Esforço de raciocínio do modelo ('' fica com o padrão dele). */
  iaEsforco: string;
  iaNivel: NivelIa;
  /** Provedores e destinos cujo aviso de envio o aluno já aceitou ("anthropic api.anthropic.com"). */
  iaAvisados: string[];
  /** O mascote que explica no Assistir ('' enquanto ninguém escolheu) e os nomes que o aluno deu. */
  mascote: string;
  mascoteNomes: Record<string, string>;
  /** Ele aparece nas outras telas do editor (tela vazia, exercício, Aprender). */
  mascoteNoEditor: boolean;
  /** Lê a explicação em voz alta assim que ela chega. */
  lerExplicacao: boolean;
  /** Trechos do usuário: o gatilho aparece no autocompletar e expande o corpo com campos. */
  trechos: TrechoUsuario[];
}

export interface TrechoUsuario {
  gatilho: string;
  corpo: string;
  descricao?: string;
}

export type NivelIa = 'pistas' | 'medio' | 'completo';

/** Um provedor da ajuda da IA (a lista vem do núcleo, gandr_cli::ia). */
export interface ProvedorIa {
  id: string;
  nome: string;
  endereco: string;
  chave: boolean;
  onde_criar: string;
  descricao: string;
  local: boolean;
  /** Entra com a conta do plano (ChatGPT, Claude Code): só no app. */
  conta: boolean;
}

/** As contas dos planos no app: a entrada com o ChatGPT e o Claude Code deste computador. */
export interface ContasIa {
  chatgpt: { conectado: boolean; email: string; plano: boolean } | null;
  claude: { instalado: boolean; pronto: boolean; nota: string } | null;
  /** Esperando a volta do navegador. */
  entrando: boolean;
  /** O que a última tentativa disse (erro ou aviso). */
  nota: string;
}

/** O que a ajuda da IA mostra agora. */
export interface RespostaIa {
  /** Qual pedido: explicar um erro, um trecho ou dar uma dica. */
  tipo: 'erro' | 'trecho' | 'dica';
  titulo: string;
  /** Em que painel a resposta aparece. */
  lugar: 'Problemas' | 'Exercicio' | 'Editor';
  estado: 'pensando' | 'pronto' | 'erro';
  texto: string;
  /** No erro: o que falta se resolve em Preferências (o balão mostra o botão que abre a parte da IA). */
  acao?: 'preferencias';
  /** Quem respondeu, para o rodapé da resposta ("Ollama, qwen2.5-coder:7b"). */
  origem: string;
  nivel: NivelIa;
  id: number;
}

/** As velocidades do botão Reproduzir, em passos por segundo. */
export const VELOCIDADES = [1, 2, 4, 8, 16] as const;

/**
 * Um fluxograma do quadro: o desenho de uma função por onde a execução
 * passa, com quantas vezes cada caixa e cada seta rodou até o passo.
 */
export interface CartaoFluxo {
  /** `"<arquivo>:<função>"` (função vazia: o programa principal). */
  chave: string;
  titulo: string;
  svg: string;
  /** Uma contagem por `data-no` do desenho (`null`: sem instrução). */
  nos: (number | null)[];
  /** Uma contagem por `data-aresta` do desenho. */
  arestas: (number | null)[];
  /** A caixa que vai rodar (só na função ativa). */
  atual: number | null;
  /** As caixas das chamadas que ainda não voltaram. */
  esperando: number[];
  erro: string;
}

/** Um degrau da pilha de chamadas no quadro (recursões juntas em `vezes`). */
export interface DegrauFluxo {
  chave: string;
  /** A caixa da chamada que ainda não voltou (`null` na função ativa). */
  no: number | null;
  vezes: number;
}

/** O quadro do fluxograma vivo: todas as funções lado a lado. */
export interface FluxoVivo {
  rastro: number;
  passo: number;
  /** A chave da função que está rodando no passo. */
  ativa: string;
  pilha: DegrauFluxo[];
  cartoes: CartaoFluxo[];
  erro: string;
}

/**
 * A gravação do passo a passo. Os passos ficam no núcleo (no trabalhador de
 * execução) e vêm aos pedaços: `total` conta os gravados mais o passo final.
 */
export interface Rastro {
  id: number;
  total: number;
  saida?: string;
  erro?: ErroDoPrograma;
  truncado?: boolean;
  gravados: number;
  /** O primeiro passo do código do aluno (os de antes são da biblioteca importada). */
  primeiro: number;
}

/** Uma célula do teste de mesa: o valor como aparece no código. */
export interface CelulaMesa {
  coluna: string;
  texto: string;
  grade?: { tipo: 'vetor'; itens: string[] } | { tipo: 'matriz'; linhas: string[][] };
}

/** Uma linha do teste de mesa: o que a linha de código mudou ou escreveu. */
export interface LinhaMesa {
  passo: number;
  linha: number;
  arquivo: string;
  valores: CelulaMesa[];
  saida: string;
}

export interface Mesa {
  rastro: number;
  linhas: LinhaMesa[];
  colunas: string[];
  proximo: number | null;
  carregando: boolean;
}

/** Um caso de entrada da aba Big O: `aleatoria`, `ordenada`, `invertida`, `n` ou `gerada`. */
export interface CasoBigO {
  chave: string;
  rotulo: string;
}

/** Uma função do arquivo, como a aba Big O a lê (sem rodar). */
export interface FuncaoBigO {
  nome: string;
  linha: number;
  parametros: { nome: string; tipo: string; entrada: string | null }[];
  /** Casos que dá para medir; vazio quando não dá para gerar as entradas. */
  casos: CasoBigO[];
  motivo: string | null;
  gerador: string | null;
  /** O palpite pela leitura dos laços e da recursão. */
  palpite: { notacao: string; nome: string; motivo: string; linhas: number[] };
  /** Funções da biblioteca usadas: o que roda lá dentro não conta. */
  biblioteca: string[];
}

export interface PontoBigO {
  n: number;
  operacoes: number;
  comparacoes: number;
  atribuicoes: number;
  acessos: number;
  chamadas: number;
  alocacoes: number;
  passos: number;
  ms: number;
}

/** A medida de uma função num caso. */
export interface MedidaBigO {
  caso: CasoBigO;
  pontos: PontoBigO[];
  ajuste: { notacao: string; nome: string; indice: number; a: number; b: number; erro: number } | null;
  parada: { tipo: string; n: number; texto: string } | null;
  funcoes: { nome: string; proprias: number[]; total: number[]; chamadas: number[]; ordem_propria: string | null; ordem_total: string | null }[];
  aviso_topo: string | null;
  orcamento: number;
}

export interface BigO {
  funcoes: FuncaoBigO[];
  /** A função escolhida no seletor. */
  escolha: string;
  /** A função das medidas abaixo ('' sem medida). */
  medidaDe: string;
  medidas: Record<string, MedidaBigO>;
  /** O caso que está sendo medido agora. */
  medindo: string | null;
  erro: string;
  /** O código mudou depois da medida. */
  desatualizado: boolean;
  /** Uma função com os seus casos, ou várias funções lado a lado. */
  modo: 'uma' | 'comparar';
  comparar: ComparacaoBigO;
}

/** Várias funções medidas com a mesma entrada, para ver qual cresce mais rápido. */
export interface ComparacaoBigO {
  /** As funções marcadas, na ordem da lista. */
  nomes: string[];
  /** A entrada usada nas funções que recebem vetor. */
  caso: string;
  /** Medida de cada função (chave: o nome da função). */
  medidas: Record<string, MedidaBigO>;
  /** O caso usado em cada função medida. */
  casos: Record<string, string>;
  medindo: string | null;
  erro: string;
  desatualizado: boolean;
}

export interface LinhaTerminal {
  id: number;
  classe: '' | 'comando' | 'valor' | 'erro' | 'info';
  texto: string;
}

export interface ResultadoTesteExercicio {
  nome: string;
  peso: number;
  entrada: string;
  esperado: string;
  obtido: string;
  compilou: boolean;
  erro?: ErroDoPrograma;
  passou: boolean;
}

export interface DadosExercicio {
  /** Exercício do banco do editor: "algoritmos1/01_variaveis/01_troca". */
  id?: string;
  formato: string;
  titulo: string;
  enunciado?: string;
  nivel?: string;
  limite_passos?: number;
  arquivo_inicial?: string;
  testes: { nome?: string; entrada?: string; saida?: string; peso?: number; oculto?: boolean }[];
  funcoes_proibidas: string[];
  /** Modo prova: nível travado, cada correção registrada e a IA desligada. */
  modo_prova?: boolean;
  /** Até onde a IA pode ajudar neste exercício (o professor escolhe no painel). */
  ia?: 'nada' | NivelIa;
}

/** Uma dica que o professor mandou pelo painel. */
export interface DicaDoProfessor {
  texto: string;
  autor: string;
  quando: number;
}

/** A atividade da turma aberta no editor (`?atividade=ID`). */
export interface AtividadeAberta {
  id: number;
  tipo: 'exercicio' | 'prova';
  titulo: string;
  turma: string;
  turmaId: string;
  /** O professor da turma abrindo para testar: a nota não fica guardada. */
  professor: boolean;
  momento: 'antes' | 'no_prazo' | 'atrasada' | 'encerrada';
  prazo: number | null;
  /** Relógio do servidor menos o do navegador, em segundos. */
  desvio: number;
  notaMaxima: number;
  /** 0 é sem limite. */
  tentativas: number;
  restantes: number | null;
  aceitaAtraso: boolean;
  desconto: number;
  melhor: number | null;
}

/** A prova de uma atividade da turma, do lado do aluno. */
export interface ProvaDoAluno {
  titulo: string;
  inicio: number;
  fim: number;
  /** Relógio do servidor menos o do navegador, em segundos. */
  desvio: number;
  bloquearColar: boolean;
  situacao: 'espera' | 'aberta' | 'terminou';
  questoes: { id: string; titulo: string; entregue: boolean }[];
  atual: string | null;
  entregando: boolean;
}

export interface UsoProibido {
  nome: string;
  linha: number;
  coluna: number;
}

export type Dialogo =
  | { tipo: 'nome'; titulo: string; rotulo: string; valor: string; botao: string; validar?: (t: string) => { nome?: string; erro?: string }; resolver: (v: string | null) => void }
  | { tipo: 'projetos' }
  | { tipo: 'historico'; arquivo: string }
  | { tipo: 'compartilhar' }
  | { tipo: 'traducao' }
  | { tipo: 'preferencias'; secao?: string }
  | { tipo: 'aluno' }
  | { tipo: 'problema' }
  | { tipo: 'assinatura'; posicao: { line: number; character: number }; texto: string }
  | null;

export interface Confirmacao {
  titulo: string;
  texto: string;
  botao: string;
  perigo?: boolean;
  /** O botão que não faz a ação (padrão: Cancelar). */
  cancelar?: string;
  resolver: (sim: boolean) => void;
}

export interface Estado {
  /** No telefone: o que ocupa a tela, o código ou o painel aberto. */
  visao: 'codigo' | 'painel';
  /** O modo que mostra o algoritmo acontecendo, em tela cheia, está aberto. */
  assistindo: boolean;
  /** O programa lê alguma coisa? `null` até abrir o projeto. */
  usaLeia: boolean | null;
  /** O cursor está no código (no telefone, o teclado está aberto). */
  noCodigo: boolean;
  carga: 'carregando' | 'pronto' | 'falhou';
  erroCarga: string;
  /** Quanto do Gandr já baixou, de 0 a 100 (null: ainda não começou). */
  baixado: number | null;
  versao: string;

  projetoNome: string;
  arquivos: string[];
  ativo: string;
  principal: string;
  emExercicio: boolean;
  /** Onde foi parar a última gravação do código (veja guarda.ts). */
  situacaoDaGuarda: SituacaoDaGuarda;
  /** Há uma versão nova do editor esperando a pessoa aceitar (offline.ts). */
  versaoNova: boolean;
  semInternet: boolean;
  guardaBloqueada: boolean;
  /** O mesmo arquivo mudou nesta aba e em outra: esta segue na cópia, a outra ficou no projeto original. */
  duasAbas: { arquivos: string[]; original: { id: string; nome: string }; copia: string } | null;
  /** Se o navegador prometeu não apagar o que está guardado (null: ele não diz). */
  persistente: boolean | null;

  painel: Aba;
  rodando: boolean;
  situacao: { texto: string; tom: '' | 'bom' | 'ruim' };
  /** Muda quando a saída do programa (controle.saidaDoPrograma) muda. */
  saidaVersao: number;
  /** O código mudou depois da execução que escreveu a saída mostrada. */
  saidaAntiga: boolean;
  /** Linhas sem efeito (W0117) quando o programa rodou e não escreveu nada. */
  saidaAvisos: Diagnostico[];
  execucaoId: number;
  caixaErro: CaixaDeErro | null;
  pedindoEntrada: boolean;
  entrada: string;

  diagnosticos: Diagnostico[];
  verificacao: { texto: string; tom: '' | 'bom' | 'ruim' };
  problemaDaLinha: Diagnostico | null;
  cursor: { linha: number; coluna: number; selecionados: number };
  explicacao: { codigo: string; titulo: string; texto: string } | null;

  rastro: Rastro | null;
  passo: number;
  /** O passo mostrado e o anterior (o painel compara os dois). */
  passoVisto: any | null;
  passoAntes: any | null;
  mesa: Mesa | null;
  avisoRastro: string;
  tocando: boolean;
  /** Linhas marcadas para parar (contagem, para os botões mostrarem o estado). */
  paradas: number;
  /** Mensagens dos pontos de registro já passados na gravação, com o passo. */
  registros: { passo: number; texto: string }[];
  /** Expressões do painel de observação (ficam entre execuções). */
  observar: string[];
  fluxo: FluxoVivo | null;
  bigO: BigO;

  diagramaOpcoes: { valor: string; rotulo: string; grupo?: string }[];
  /** Muda quando os arquivos do projeto podem ter mudado (o editor UML relê o seu). */
  umlRevisao: number;
  diagramaEscolha: string;
  diagramaSvg: string;
  diagramaNota: string;
  diagramaEstado: 'vazio' | 'carregando' | 'pronto' | 'erro';
  diagramaErro: string;
  diagramaErros: Diagnostico[];

  terminalIniciado: boolean;
  terminalLinhas: LinhaTerminal[];
  terminalOcupado: boolean;

  testesResultado: any | null;
  testesTexto: string;
  testesTom: '' | 'tudo-certo' | 'falhou';
  /** Testes que estão rodando agora (arquivo, NUL e nome completo). */
  testesRodandoNomes: string[];

  exercicio: DadosExercicio | null;
  exResultados: ResultadoTesteExercicio[] | null;
  exRodando: boolean;
  exUsos: UsoProibido[];
  exEntrega: string;
  exDicas: DicaDoProfessor[];
  prova: ProvaDoAluno | null;
  atividade: AtividadeAberta | null;

  preferencias: Preferencias;
  exemplos: GrupoDeExemplos[];
  tema: 'claro' | 'escuro';

  dialogo: Dialogo;
  confirmacao: Confirmacao | null;
  paleta: boolean;
  /** Com o que a paleta abre escrita (o menu Exemplos do telefone). */
  paletaBusca: string;
  /** Estrutura do arquivo ou símbolos do projeto (null: fechado). */
  simbolos: 'arquivo' | 'projeto' | null;
  /** Guia de primeiros passos: null fechado, -1 convite, 0 a 4 o passo atual. */
  guia: number | null;

  iaProvedores: ProvedorIa[];
  /** Os últimos quatro caracteres da chave guardada, por provedor (null: nenhuma). */
  iaFinais: Record<string, string | null>;
  iaResposta: RespostaIa | null;
  /** Onde ficam o botão Explicar da seleção e o balão da explicação (o editor mede). */
  flutuante: Flutuante | null;
  /** Modo prova: a IA não existe até o app fechar (ou a aba recarregar, no navegador). */
  iaProva: boolean;
  /** Os modelos que o provedor listou (Preferências). */
  iaModelos: { provedor: string; lista: string[]; sugerido: string; erro: string; buscando: boolean };
  iaContas: ContasIa;
}

export const PREFERENCIAS_PADRAO: Preferencias = {
  ultimoProjeto: null, // id do projeto aberto por último (reaberto ao começar)
  nivelPadrao: 'completo', // nível dos arquivos e projetos novos
  entradaInterativa: true, // leia pergunta na Saída quando o campo de entrada acaba
  tamanhoFonte: 14, // px do código, da saída e do terminal
  mostrarEntrada: true, // campo de entrada embaixo do editor
  lembrarPainel: true, // abrir no último painel usado
  painel: 'Saida', // o último painel usado
  familia: 'gandr', // família de cores; cada uma tem versão clara e escura
  fonteInterface: 'onest',
  fonteCodigo: 'jetbrains',
  ligaduras: true, // => e != juntos nas fontes que têm ligaduras
  dicasNoCodigo: true, // tipo de var e nome do parâmetro em cinza no código
  densidade: 'confortavel',
  barraSoIcones: false, // barra de cima só com ícones
  guiaVisto: false, // o guia de primeiros passos já foi visto ou pulado
  reduzirAnimacoes: false, // sem movimento nas trocas de estrutura e de painel
  animarDigitacao: true, // letras novas com fade curto e cursor que desliza
  somDigitacao: false, // som de teclado: opcional, começa desligado
  volumeDigitacao: 35, // de 0 a 100; a curva é quadrática, então 35 já é baixo
  timbreDigitacao: 'suave', // o estalo abafado; os outros sons ficam nas Preferências
  avisarVersaoNova: true, // só no app: olha a página de lançamentos uma vez por dia
  velocidade: 2, // passos por segundo do Reproduzir
  verReferencias: false,
  iaLigada: false, // a ajuda da IA é opcional e começa desligada
  iaProvedor: 'ollama', // local por padrão: nada sai do computador
  iaEndereco: '',
  iaModelo: '',
  iaEsforco: '',
  iaNivel: 'medio',
  iaAvisados: [],
  mascote: '',
  mascoteNomes: {},
  mascoteNoEditor: true,
  lerExplicacao: false, // a voz começa desligada: a aula pode estar em silêncio
  trechos: [
    { gatilho: 'leia', corpo: 'var ${1:nome} = leia("${2:Digite}: ");\n$0', descricao: 'ler um valor' },
    { gatilho: 'esc', corpo: 'escreva(${1:valor});$0', descricao: 'escrever na saída' },
  ],
};

/** As expressões do painel de observação guardadas da última vez. */
function lerObservar(): string[] {
  try {
    const v = JSON.parse(recordar('gandr.observar') || '[]');
    return Array.isArray(v) ? v.filter((x) => typeof x === 'string').slice(0, 50) : [];
  } catch {
    return [];
  }
}

export const useEstado = create<Estado>(() => ({
  baixado: null,
  visao: 'codigo',
  assistindo: false,
  usaLeia: null,
  noCodigo: false,
  carga: 'carregando',
  erroCarga: '',
  versao: '',
  projetoNome: '',
  arquivos: [],
  ativo: '',
  principal: '',
  emExercicio: false,
  situacaoDaGuarda: 'ok',
  versaoNova: false,
  semInternet: false,
  guardaBloqueada: false,
  duasAbas: null,
  persistente: null,
  painel: 'Saida',
  rodando: false,
  situacao: { texto: 'Pronto para executar.', tom: '' },
  saidaVersao: 0,
  saidaAntiga: false,
  saidaAvisos: [],
  execucaoId: 0,
  caixaErro: null,
  pedindoEntrada: false,
  entrada: '',
  diagnosticos: [],
  verificacao: { texto: '', tom: '' },
  problemaDaLinha: null,
  cursor: { linha: 1, coluna: 1, selecionados: 0 },
  explicacao: null,
  rastro: null,
  passo: 0,
  passoVisto: null,
  passoAntes: null,
  mesa: null,
  avisoRastro: '',
  tocando: false,
  paradas: 0,
  registros: [],
  observar: lerObservar(),
  fluxo: null,
  bigO: {
    funcoes: [],
    escolha: '',
    medidaDe: '',
    medidas: {},
    medindo: null,
    erro: '',
    desatualizado: false,
    modo: 'uma',
    comparar: { nomes: [], caso: 'aleatoria', medidas: {}, casos: {}, medindo: null, erro: '', desatualizado: false },
  },
  diagramaOpcoes: [],
  diagramaEscolha: 'uml:classes',
  umlRevisao: 0,
  diagramaSvg: '',
  diagramaNota: '',
  diagramaEstado: 'vazio',
  diagramaErro: '',
  diagramaErros: [],
  terminalIniciado: false,
  terminalLinhas: [],
  terminalOcupado: false,
  testesResultado: null,
  testesTexto: '',
  testesTom: '',
  testesRodandoNomes: [],
  exercicio: null,
  exResultados: null,
  exRodando: false,
  exUsos: [],
  exEntrega: '',
  exDicas: [],
  prova: null,
  atividade: null,
  preferencias: { ...PREFERENCIAS_PADRAO },
  exemplos: [],
  tema: (document.documentElement.dataset.tema as 'claro' | 'escuro') || 'claro',
  dialogo: null,
  confirmacao: null,
  paleta: false,
  paletaBusca: '',
  simbolos: null,
  guia: null,
  iaProvedores: [],
  iaFinais: {},
  iaResposta: null,
  flutuante: null,
  iaProva: false,
  iaModelos: { provedor: '', lista: [], sugerido: '', erro: '', buscando: false },
  iaContas: { chatgpt: null, claude: null, entrando: false, nota: '' },
}));

export const definir = useEstado.setState;
export const ler = useEstado.getState;
