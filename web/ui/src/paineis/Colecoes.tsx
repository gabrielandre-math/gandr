// As estruturas que a página desenha a partir da memória, além da grade: a
// tabela de objetos da mesma classe (uma linha para cada, uma coluna por
// campo), o texto que o programa percorre letra por letra e os valores da
// biblioteca (tabela de dados, série, imagem, gráfico).
import { useEffect, useMemo, useRef } from 'react';
import { useFaixa } from './faixa';
import { Grade } from './Grade';
import { Miudo } from './Miudo';
import { fraseDoPasso, mapaDeMarcas, mesmoValor, type DesenhoDeGrade, type Montao, type Valor } from './usosDaGrade';
import { emCasa, semDono } from './valores';

const num = (n: number) => n.toLocaleString('pt-BR');
const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
const plural = (n: number, um: string, varios: string) => `${num(n)} ${n === 1 ? um : varios}`;

// ----- tabela de objetos -----------------------------------------------------------------

interface TabelaDoPasso {
  classe: string;
  registro: boolean;
  colunas: string[];
  faltam: number;
  linhas: (number | null)[];
  /** `[linha, coluna, escrita]` */
  celulas: [number, number, boolean][];
  nomes: { nome: string; valor: number }[];
}

/** O valor de uma coluna, seja a linha um objeto, uma tupla ou um dicionário. */
function celula(o: any, coluna: string, j: number): Valor | undefined {
  if (o?.campos) return o.campos[coluna];
  if (o?.itens) return o.itens[j];
  return o?.entradas?.find(([k]: [Valor]) => String(k?.texto).replace(/^"|"$/g, '') === coluna)?.[1];
}

function TabelaDeObjetos({ d, t, montao, passo }: { d: DesenhoDeGrade; t: TabelaDoPasso; montao: Montao; passo: number }) {
  const marcas = useMemo(() => mapaDeMarcas(d), [d]);
  const usadas = useMemo(() => new Map(t.celulas.map(([i, j, escrita]) => [`${i}:${j}`, escrita ? 'escrita' : 'lida'])), [t]);
  const nomes = new Map<number, string[]>();
  const por = (nome: string, i: number) => {
    if (i >= 0 && i < t.linhas.length && !nomes.get(i)?.includes(nome)) nomes.set(i, [...(nomes.get(i) || []), nome]);
  };
  for (const a of d.apontados) if (a.eixo === 0) por(a.nome, a.valor);
  for (const n of t.nomes) por(n.nome, n.valor);
  const foco = t.celulas[0]?.[0] ?? d.marcas.escritas[0]?.[0] ?? d.marcas.lidas[0]?.[0] ?? [...nomes.keys()][0] ?? -1;
  const { de, ate, controle } = useFaixa(t.linhas.length, foco, passo, 60, 'linhas');
  const temNomes = nomes.size > 0;
  const chaves: Valor[] | null = d.forma === 'dicionário' ? (montao[String(d.id)]?.entradas || []).map(([k]: [Valor]) => k) : null;
  const indices = d.forma === 'vetor' || d.forma === 'tupla';
  const area = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = area.current;
    const alvo = el?.querySelector<HTMLElement>('.casa.escrita, .casa.lida');
    if (!el || !alvo) return;
    const [a, c] = [el.getBoundingClientRect(), alvo.getBoundingClientRect()];
    if (c.top < a.top + 34) el.scrollTop -= a.top + 34 - c.top;
    else if (c.bottom > a.bottom - 8) el.scrollTop += c.bottom - a.bottom + 8;
    if (c.left < a.left) el.scrollLeft -= a.left - c.left + 8;
    else if (c.right > a.right) el.scrollLeft += c.right - a.right + 8;
  }, [passo, de]);
  return (
    <>
      {controle}
      <div className="grade-rolagem" ref={area}>
        <table className="grade-matriz grade-objetos">
          <thead>
            <tr>
              {temNomes && <td />}
              {(indices || chaves) && <td />}
              {t.colunas.map((c) => (
                // o campo de uma tupla se lê com ponto: `t.0`
                <th key={c} scope="col" className="grade-campo">{/^\d+$/.test(c) ? `.${c}` : c}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {t.linhas.slice(de, ate).map((id, k) => {
              const i = de + k;
              const o = id === null ? null : montao[String(id)];
              const daLinha = marcas.get(`0:${i}`) || '';
              const temCelula = t.colunas.some((_, j) => usadas.has(`${i}:${j}`));
              // com uma célula em uso, o resto da linha fica leve: o olho vai para ela
              const resto = temCelula ? 'passada' : daLinha;
              return (
                <tr key={i} data-linha={i}>
                  {temNomes && <td className="grade-nome da-linha">{nomes.get(i)?.join(' ')}</td>}
                  {indices && <th scope="row" className={`grade-indice ${nomes.has(i) ? 'apontado' : ''}`}>{i}</th>}
                  {chaves && (
                    <th scope="row" className="grade-chave">
                      <span className={`casa chave ${daLinha}`}>{emCasa(chaves[i], montao)}</span>
                    </th>
                  )}
                  {o ? (
                    t.colunas.map((c, j) => {
                      const v = celula(o, c, j);
                      return <td key={c}>{v === undefined ? null : <Miudo v={v} montao={montao} marca={usadas.get(`${i}:${j}`) || resto} />}</td>;
                    })
                  ) : (
                    <td colSpan={t.colunas.length}>
                      <span className={`casa nula ${daLinha}`}>nulo</span>
                    </td>
                  )}
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {t.faltam > 0 && <p className="grade-fora">mais {plural(t.faltam, 'campo', 'campos')} em cada linha</p>}
    </>
  );
}

function descricaoDaTabela(d: DesenhoDeGrade, t: TabelaDoPasso, montao: Montao): string {
  const dic = d.forma === 'dicionário';
  const n = t.linhas.length;
  const de = t.classe ? semDono(t.classe) : montao[String(t.linhas.find((l) => l !== null))]?.itens ? 'tuplas' : 'dicionários';
  if (dic) return `dicionário com ${plural(n, 'chave', 'chaves')}, cada uma com ${t.classe ? `um ${de}` : 'os mesmos campos'}`;
  return t.classe ? `${d.forma} com ${n === 1 ? `um ${de}` : `${num(n)} objetos ${de}`}` : `${d.forma} de ${num(n)} ${de}`;
}

/** `turma[2].nota passou de 6 para 7`, `Leu nota de turma[1]: 8`. */
function fraseDaTabela(d: DesenhoDeGrade, t: TabelaDoPasso, montao: Montao, antes: Montao | null, comparou: boolean): string {
  const nome = d.nomes[0];
  const chaves: [Valor, Valor][] = montao[String(d.id)]?.entradas || [];
  const daLinha = (i: number) => {
    const v = t.nomes.find((n) => n.valor === i);
    if (v) return v.nome;
    return d.forma === 'conjunto' ? semDono(t.classe) : `${nome}[${d.forma === 'dicionário' ? emCasa(chaves[i]?.[0], montao) : i}]`;
  };
  const tupla = !t.classe && !!montao[String(t.linhas.find((l) => l !== null))]?.itens;
  const onde = (i: number, j: number) => (tupla ? `${daLinha(i)}.${t.colunas[j]}` : t.classe ? `${daLinha(i)}.${t.colunas[j]}` : `${daLinha(i)}["${t.colunas[j]}"]`);
  const valor = (m: Montao | null, i: number, j: number) => celula(m?.[String(t.linhas[i])], t.colunas[j], j);
  const escritas = t.celulas.filter((c) => c[2]);
  if (escritas.length > 3) return `Mudou ${num(escritas.length)} campos.`;
  if (escritas.length === 1 || escritas.some(([i, j]) => !mesmoValor(valor(montao, i, j), valor(antes, i, j))))
    return `${escritas
      .filter(([i, j]) => escritas.length === 1 || !mesmoValor(valor(montao, i, j), valor(antes, i, j)))
      .map(([i, j]) => {
        const [agora, velho] = [valor(montao, i, j), valor(antes, i, j)];
        if (velho === undefined) return `${onde(i, j)} recebeu ${emCasa(agora, montao)}`;
        return mudou(onde(i, j), velho, agora, antes || {}, montao);
      })
      .join('; ')}.`;
  // entrou, saiu ou trocou uma linha inteira: a frase da grade já sabe dizer
  if (d.marcas.escritas.length || (antes && !antes[String(d.id)])) return fraseDoPasso(d, montao, antes, comparou);
  const tamanho = (m: Montao) => (m[String(d.id)]?.itens || m[String(d.id)]?.entradas || []).length;
  if (antes && tamanho(antes) !== tamanho(montao)) return fraseDoPasso(d, montao, antes, comparou);
  const lidas = t.celulas.filter((c) => !c[2]);
  if (lidas.length > 3) return `Leu ${num(lidas.length)} campos.`;
  if (lidas.length) {
    const verbo = comparou ? 'Comparou' : 'Leu';
    const quais = lidas.map(([i, j]) => onde(i, j));
    const valores = lidas.map(([i, j]) => emCasa(valor(montao, i, j), montao));
    return quais.length === 1 ? `${verbo} ${quais[0]}, que vale ${valores[0]}.` : `${verbo} ${lista(quais)}: ${lista(valores)}.`;
  }
  return fraseDoPasso(d, montao, antes, comparou);
}

/** `saldo passou de 100 para 80` (números), `nome foi de "Ana" para "Bia"` (o resto). */
export function mudou(nome: string, velho: Valor, agora: Valor, antes: Montao, montao: Montao): string {
  const [a, b] = [emCasa(velho, antes), emCasa(agora, montao)];
  if (mesmoValor(velho, agora)) return `${nome} continuou ${b}`;
  const numeros = [velho, agora].every((v) => v?.tipo === 'inteiro' || v?.tipo === 'real');
  return `${nome} ${numeros ? 'passou' : 'foi'} de ${a} para ${b}`;
}

// ----- texto percorrido -----------------------------------------------------------------------

/** Um texto letra por letra, com a mesma casa, índice e nomes do vetor. */
function comoVetor(d: any, itens: string[], tipo: string): Montao {
  return { [String(d.id)]: { tipo: 'vetor', itens: itens.map((t) => ({ tipo, texto: t === ' ' ? '\u2423' : t })) } };
}

// ----- valores da biblioteca --------------------------------------------------------------------

function TabelaDeDados({ n }: { n: any }) {
  const linhas: string[][] = n.linhas || [];
  const [a, b] = [n.totalLinhas - linhas.length, n.totalColunas - n.colunas.length];
  if (!n.colunas.length) return null;
  return (
    <>
      <div className="grade-rolagem">
        <table className="grade-matriz grade-objetos">
          <thead>
            <tr>
              <td />
              {n.colunas.map((c: string, j: number) => (
                <th key={j} scope="col" className="grade-campo">{c}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {linhas.map((xs, i) => (
              <tr key={i}>
                <th scope="row" className="grade-indice">{i}</th>
                {xs.map((x, j) => (
                  <td key={j}>
                    <span className={`casa ${x === 'nulo' ? 'nula' : ''}`} title={x}>{x}</span>
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {(a > 0 || b > 0) && <p className="grade-fora">mais {[a > 0 && plural(a, 'linha', 'linhas'), b > 0 && plural(b, 'coluna', 'colunas')].filter(Boolean).join(' e ')}</p>}
    </>
  );
}

/** A imagem de verdade. Pequena, cresce com os pontos inteiros à vista. */
function Imagem({ n }: { n: any }) {
  const maior = Math.max(n.largura, n.altura, 1);
  const pontos = n.tipo === 'imagem' && maior <= 48;
  const vezes = pontos ? Math.max(1, Math.floor(168 / maior)) : Math.min(1, 300 / maior);
  return <img className={`nativo-imagem ${pontos ? 'em-pontos' : ''}`} src={n.imagem} width={Math.round(n.largura * vezes)} height={Math.round(n.altura * vezes)} alt={n.curto} />;
}

function descricaoDoNativo(n: any): string {
  if (n.colunas) {
    if (n.tipo === 'agrupamento') return `agrupamento com ${plural(n.totalLinhas, 'grupo', 'grupos')}`;
    return `tabela com ${plural(n.totalLinhas, 'linha', 'linhas')} e ${plural(n.totalColunas, 'coluna', 'colunas')}`;
  }
  if (n.itens) return `série de ${num(n.total)}${n.nome ? `, da coluna ${n.nome}` : ''}`;
  return `${n.tipo} de ${num(n.largura)} por ${num(n.altura)}${n.tipo === 'imagem' ? ' pontos' : ''}`;
}

// ----- a figura inteira ---------------------------------------------------------------------------

/** O nome, a descrição, a frase do passo e o desenho; `null` se a estrutura não é daqui. */
export function partesDaColecao(d: any, montao: Montao, antes: Montao | null, velho: any | null, comparou: boolean, passo: number) {
  if (d.tabela) {
    return {
      descricao: descricaoDaTabela(d, d.tabela, montao),
      frase: fraseDaTabela(d, d.tabela, montao, antes, comparou),
      corpo: <TabelaDeObjetos d={d} t={d.tabela} montao={montao} passo={passo} />,
    };
  }
  if (d.letras) {
    const m = comoVetor(d, d.letras, 'caractere');
    return {
      descricao: d.letras.length ? `texto de ${plural(d.letras.length, 'letra', 'letras')}` : 'texto vazio',
      frase: d.marcas.lidas.length ? fraseDoPasso(d, m, null, comparou) : '',
      corpo: <Grade d={d} montao={m} passo={passo} />,
    };
  }
  if (d.nativo) {
    const n = d.nativo;
    const semMarcas = { lidas: [], escritas: [], passadas: [], linhas: [] };
    const dv: DesenhoDeGrade = { id: d.id, forma: 'vetor', nomes: d.nomes, grade: [], marcas: semMarcas, apontados: [] };
    const mudouAgora = velho?.nativo && JSON.stringify(velho.nativo) !== JSON.stringify(n);
    return {
      descricao: descricaoDoNativo(n),
      frase: antes && !velho ? 'Criada neste passo.' : mudouAgora ? 'Mudou neste passo.' : '',
      corpo: n.colunas ? (
        <TabelaDeDados n={n} />
      ) : n.itens ? (
        <>
          <Grade d={dv} montao={comoVetor(d, n.itens, 'outro')} passo={passo} />
          {n.total > n.itens.length && <p className="grade-fora">mais {num(n.total - n.itens.length)}</p>}
        </>
      ) : (
        <Imagem n={n} />
      ),
    };
  }
  return null;
}
