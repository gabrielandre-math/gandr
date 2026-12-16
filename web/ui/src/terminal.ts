// A saída do programa guardada inteira, num formato compacto: o texto em
// blocos grandes e um índice com o começo de cada linha (4 bytes por linha).
// Dez milhões de linhas cabem em uns 80 MB de texto e 40 MB de índice, e o
// terminal (paineis/Terminal.tsx) só desenha as linhas que estão na tela.
//
// Não depende de React nem do navegador: os testes rodam no Node
// (web/testes/terminal.mjs).

import type { Trecho } from './legado';

/** Linhas que uma figura ocupa no terminal (cada uma vazia no texto). */
export const LINHAS_DA_FIGURA = 16;

/** Tamanho a partir do qual um bloco de texto fecha e outro começa. */
const BLOCO = 1 << 20;

export type Figura = Extract<Trecho, { tipo: 'figura' }>;

export class BufferSaida {
  /** Blocos de texto, na ordem; o último ainda recebe texto. */
  private blocos: string[] = [];
  /** Posição (em caracteres) onde começa cada bloco. */
  private inicioDoBloco: number[] = [];
  /** Partes do bloco aberto, juntadas quando ele fecha ou é lido. */
  private aberto: string[] = [];
  private tamanhoAberto = 0;
  /** Começo (em caracteres) de cada linha; a linha 0 começa em 0. Passa a
   *  8 bytes por linha só se a saída passar de 4 bilhões de caracteres. */
  private inicios: Uint32Array | Float64Array = new Uint32Array(1024);
  private nLinhas = 1;
  /** Total de caracteres guardados. */
  tamanho = 0;
  /** Linhas que são eco do que o aluno digitou no leia. */
  private ecos = new Set<number>();
  /** Figuras, pela primeira linha que ocupam. */
  private figuras = new Map<number, Figura>();
  /** A linha mais comprida, em caracteres (para a rolagem lateral). */
  maiorLinha = 0;
  /** Muda a cada acréscimo; o terminal redesenha quando muda. */
  versao = 0;

  /** Quantas linhas mostrar (a linha vazia depois do último \n não conta). */
  get linhas(): number {
    return this.tamanho > 0 && this.inicios[this.nLinhas - 1] === this.tamanho ? this.nLinhas - 1 : this.tamanho > 0 ? this.nLinhas : 0;
  }

  get vazio(): boolean {
    return this.tamanho === 0;
  }

  limpar() {
    this.blocos = [];
    this.inicioDoBloco = [];
    this.aberto = [];
    this.tamanhoAberto = 0;
    this.inicios = new Uint32Array(1024);
    this.nLinhas = 1;
    this.tamanho = 0;
    this.ecos.clear();
    this.figuras.clear();
    this.maiorLinha = 0;
    this.versao++;
  }

  private marcarLinha(inicio: number) {
    const largo = inicio > 0xffffffff && this.inicios instanceof Uint32Array;
    if (this.nLinhas === this.inicios.length || largo) {
      const n = this.nLinhas === this.inicios.length ? this.inicios.length * 2 : this.inicios.length;
      const maior = largo || this.inicios instanceof Float64Array ? new Float64Array(n) : new Uint32Array(n);
      maior.set(this.inicios);
      this.inicios = maior;
    }
    this.inicios[this.nLinhas++] = inicio;
  }

  private fecharBloco() {
    if (!this.aberto.length) return;
    this.blocos.push(this.aberto.length === 1 ? this.aberto[0] : this.aberto.join(''));
    this.inicioDoBloco.push(this.tamanho - this.tamanhoAberto);
    this.aberto = [];
    this.tamanhoAberto = 0;
  }

  /** Acrescenta texto escrito pelo programa. */
  escrever(texto: string) {
    if (!texto) return;
    const base = this.tamanho;
    let i = texto.indexOf('\n');
    while (i !== -1) {
      const comprimento = base + i - this.inicios[this.nLinhas - 1];
      if (comprimento > this.maiorLinha) this.maiorLinha = comprimento;
      this.marcarLinha(base + i + 1);
      i = texto.indexOf('\n', i + 1);
    }
    const resto = base + texto.length - this.inicios[this.nLinhas - 1];
    if (resto > this.maiorLinha) this.maiorLinha = resto;
    this.aberto.push(texto);
    this.tamanhoAberto += texto.length;
    this.tamanho += texto.length;
    if (this.tamanhoAberto >= BLOCO) this.fecharBloco();
    this.versao++;
  }

  /** O que o aluno digitou no leia, numa linha própria. */
  eco(texto: string) {
    this.terminarLinha();
    this.ecos.add(this.nLinhas - 1);
    this.escrever(texto.replace(/\n/g, ' ') + '\n');
  }

  /** Uma figura (gráfico, desenho): ocupa LINHAS_DA_FIGURA linhas vazias. */
  figura(f: Figura) {
    this.terminarLinha();
    this.figuras.set(this.nLinhas - 1, f);
    this.escrever('\n'.repeat(LINHAS_DA_FIGURA));
  }

  private terminarLinha() {
    if (this.tamanho > 0 && this.inicios[this.nLinhas - 1] !== this.tamanho) this.escrever('\n');
  }

  /** Recebe um pedaço do núcleo (0 texto, 1 eco, 2 figura em JSON). */
  pedaco(tipo: number, texto: string) {
    if (tipo === 1) this.eco(texto);
    else if (tipo === 2) {
      try {
        const f = JSON.parse(texto);
        this.figura({ tipo: 'figura', ...f });
      } catch {
        this.escrever(texto);
      }
    } else this.escrever(texto);
  }

  /** Acrescenta trechos no formato antigo (respostas sem fluxo). */
  trechos(lista: Trecho[]) {
    for (const t of lista) {
      if (t.tipo === 'figura') this.figura(t as Figura);
      else if (t.tipo === 'entrada') this.eco(t.texto);
      else this.escrever(t.texto);
    }
  }

  /** Texto entre duas posições (em caracteres). */
  private fatia(de: number, ate: number): string {
    if (ate <= de) return '';
    this.fecharBloco();
    // bloco que contém `de`
    let lo = 0;
    let hi = this.blocos.length - 1;
    while (lo < hi) {
      const m = (lo + hi + 1) >> 1;
      if (this.inicioDoBloco[m] <= de) lo = m;
      else hi = m - 1;
    }
    let r = '';
    for (let b = lo; b < this.blocos.length && this.inicioDoBloco[b] < ate; b++) {
      const ini = this.inicioDoBloco[b];
      r += this.blocos[b].slice(Math.max(0, de - ini), ate - ini);
    }
    return r;
  }

  /** Texto da linha (sem o \n do fim). */
  linha(i: number): string {
    if (i < 0 || i >= this.nLinhas) return '';
    const de = this.inicios[i];
    const ate = i + 1 < this.nLinhas ? this.inicios[i + 1] - 1 : this.tamanho;
    return this.fatia(de, ate);
  }

  ehEco(i: number): boolean {
    return this.ecos.has(i);
  }

  /** A figura que começa nesta linha, se houver. */
  figuraEm(i: number): Figura | undefined {
    return this.figuras.get(i);
  }

  /** A linha está dentro de uma figura (sem ser a primeira)? */
  dentroDeFigura(i: number): boolean {
    for (let k = 1; k < LINHAS_DA_FIGURA && i - k >= 0; k++) if (this.figuras.has(i - k)) return true;
    return false;
  }

  /** Linha que contém a posição (em caracteres). */
  linhaDaPosicao(pos: number): number {
    let lo = 0;
    let hi = this.nLinhas - 1;
    while (lo < hi) {
      const m = (lo + hi + 1) >> 1;
      if (this.inicios[m] <= pos) lo = m;
      else hi = m - 1;
    }
    return lo;
  }

  /**
   * Procura `busca` a partir da linha `de` (inclusive), para frente ou para
   * trás, dando a volta. Devolve a linha achada ou -1. Sem diferença entre
   * maiúsculas e minúsculas quando `exato` é falso.
   */
  procurar(busca: string, de: number, paraTras = false, exato = false): number {
    if (!busca || this.vazio) return -1;
    this.fecharBloco();
    const total = this.linhas;
    const agulha = exato ? busca : busca.toLowerCase();
    const achados = (texto: string) => (exato ? texto : texto.toLowerCase());
    // procura bloco a bloco (com uma sobra para não perder o que cruza a divisa)
    const posicoes: number[] = [];
    const sobra = agulha.length - 1;
    for (let b = 0; b < this.blocos.length; b++) {
      const ini = this.inicioDoBloco[b];
      const texto = achados(this.blocos[b] + (sobra > 0 && b + 1 < this.blocos.length ? this.blocos[b + 1].slice(0, sobra) : ''));
      let k = texto.indexOf(agulha);
      while (k !== -1) {
        if (k < this.blocos[b].length) posicoes.push(ini + k);
        k = texto.indexOf(agulha, k + 1);
      }
      if (posicoes.length > 2_000_000) break;
    }
    if (!posicoes.length) return -1;
    const linhas = posicoes.map((p) => this.linhaDaPosicao(p)).filter((l) => l < total);
    if (!linhas.length) return -1;
    if (!paraTras) return linhas.find((l) => l >= de) ?? linhas[0];
    for (let i = linhas.length - 1; i >= 0; i--) if (linhas[i] <= de) return linhas[i];
    return linhas[linhas.length - 1];
  }

  /** Partes para salvar num arquivo (sem juntar tudo numa string só). */
  partes(): string[] {
    this.fecharBloco();
    return this.blocos.slice();
  }

  /** A saída inteira numa string (só para saídas pequenas e testes). */
  texto(): string {
    return this.partes().join('');
  }
}

/**
 * Converte a rolagem de um elemento (limitado pelo navegador a alguns milhões
 * de pixels) em linhas. Até `maximo` pixels a conta é direta; acima disso a
 * barra fica proporcional e cada pixel vale mais de uma linha.
 */
export function geometria(linhas: number, alturaLinha: number, alturaVisivel: number, maximo = 8_000_000) {
  const real = linhas * alturaLinha;
  const altura = Math.min(real, maximo);
  const escala = real > maximo ? (real - alturaVisivel) / Math.max(1, altura - alturaVisivel) : 1;
  return {
    altura,
    escala,
    /** Primeira linha (fracionária) para uma rolagem. */
    linhaDoTopo(rolagem: number) {
      return (rolagem * escala) / alturaLinha;
    },
    /** Rolagem para que a linha fique no topo. */
    rolagemDaLinha(linha: number) {
      return Math.max(0, Math.min(altura - alturaVisivel, (linha * alturaLinha) / escala));
    },
  };
}
