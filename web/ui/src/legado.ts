// Módulos de apoio carregados por <script> no index.html (os mesmos que os
// testes no Node usam com require): projetos, links, exemplos, markdown e
// figuras.

export interface Arquivo {
  nome: string;
  texto: string;
}

export interface Projeto {
  id: string;
  nome: string;
  principal: string;
  ativo: string;
  arquivos: Arquivo[];
  alterado?: number;
  entrada?: string;
  temporario?: boolean;
  /** App de computador: a pasta do projeto no disco. */
  pasta?: string;
  /** App de computador: o texto de cada arquivo como está no disco (o que o app leu ou gravou por último). */
  disco?: Record<string, string>;
}

export interface ItemDoArmazem {
  id: string;
  nome: string;
  alterado?: number;
}

export interface Armazem {
  listar(): ItemDoArmazem[];
  carregar(id: string): Projeto | null;
  salvar(p: Projeto): void;
  apagar(id: string): void;
  migrarAntigo(): Projeto | null;
}

export interface Exemplo {
  id: string;
  titulo: string;
  arquivos: string[];
  raiz?: string;
  entrada?: string;
  nivel?: string;
}

export interface GrupoDeExemplos {
  titulo: string;
  exemplos: Exemplo[];
}

interface ApiProjeto {
  validarNomeArquivo(t: string, nomes: string[], antigo?: string): { nome?: string; erro?: string };
  ehDados(nome: string): boolean;
  textoInicial(nivel: string): string;
  novoProjeto(nome: string, arquivos: Arquivo[], principal?: string): Projeto;
  acharArquivo(p: Projeto, nome: string): Arquivo | null;
  arrumar(p: Projeto): Projeto;
  criarArquivo(p: Projeto, nome: string, texto: string): void;
  renomearArquivo(p: Projeto, antigo: string, novo: string): void;
  apagarArquivo(p: Projeto, nome: string): void;
  paraVm(p: Projeto, ativo?: string): unknown;
  exportarJson(p: Projeto): string;
  importarJson(t: string): Projeto;
  criarZip(p: Projeto): Uint8Array;
  importarZip(bytes: Uint8Array): Promise<Projeto>;
  criarArmazem(s: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>): Armazem;
}

interface ApiExemplos {
  grupos(indice: unknown): GrupoDeExemplos[];
  lerIndice(texto: string): unknown;
  nomesNoProjeto(ex: Exemplo): { caminho: string; nome: string }[];
  acharExemplo(g: GrupoDeExemplos[], id: string): Exemplo | null;
}

interface ApiCompartilhar {
  fragmentoDoProjeto(p: Projeto, opcoes: { arquivo: string | null; entrada: string }): Promise<string>;
  projetoDoFragmento(hash: string): Promise<{ nome: string; principal: string; entrada: string; arquivos: Arquivo[] } | null>;
}

export interface Figura {
  formato: string;
  conteudo: string;
  inicio?: number;
  fim?: number;
}

interface ApiDesenhos {
  cenaParaSvg(cena: unknown, titulo: string): string;
  pedacosDaSaida(saida: string, figuras: Figura[]): Trecho[];
  elementoDaFigura(doc: Document, f: unknown): HTMLElement;
}

export type Trecho =
  | { tipo: 'saida'; texto: string }
  | { tipo: 'entrada'; texto: string }
  | { tipo: 'figura'; formato: string; conteudo: string; [k: string]: unknown };

interface ApiMarkdown {
  renderizarMarkdown(t: string): string;
}

declare global {
  interface Window {
    GandrProjeto: ApiProjeto;
    GandrExemplos: ApiExemplos;
    GandrCompartilhar: ApiCompartilhar;
    GandrDesenhos: ApiDesenhos;
    GandrMarkdown: ApiMarkdown;
  }
}

export const GP = () => window.GandrProjeto;
export const GE = () => window.GandrExemplos;
export const GC = () => window.GandrCompartilhar;
export const GD = () => window.GandrDesenhos;
export const GM = () => window.GandrMarkdown;
