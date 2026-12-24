// Vetor, matriz, tupla, conjunto e dicionário desenhados como o professor
// desenha no quadro: casas com o índice na borda. A casa que a linha leu fica
// com o contorno verde, a que ela escreveu com o de aviso, e as que o laço já
// percorreu com um fundo leve. As variáveis dos índices aparecem na borda, na
// posição que valem agora.
import { useEffect, useMemo, useRef } from 'react';
import { motion, LayoutGroup } from 'motion/react';
import { useMovimentoReduzido } from '../movimento';
import { useFaixa } from './faixa';
import { chavesDasCasas, ehRef, mapaDeMarcas, resumo, type Apontado, type DesenhoDeGrade, type Montao, type Valor } from './usosDaGrade';

/** Linhas e colunas de uma matriz na tela de uma vez. */
const LINHAS = 40;
const COLUNAS = 40;
/** Casas de vetor que ainda deslizam numa troca. */
const DESLIZAM = 120;

const NOME: Record<string, string> = { vetor: 'vetor', tupla: 'tupla', conjunto: 'conjunto', 'dicionário': 'dicionário' };

/** `matriz 5 por 5`, `vetor de 7`, `dicionário com 3 chaves`. */
export function descricao(d: DesenhoDeGrade, montao: Montao): string {
  const o = montao[String(d.id)] || {};
  const n = (o.itens || o.entradas || []).length;
  const num = (x: number) => x.toLocaleString('pt-BR');
  if (d.forma === 'matriz') {
    const larguras = d.grade.map((l) => montao[String(l)]?.itens?.length ?? 0);
    const maior = Math.max(0, ...larguras);
    return larguras.every((l) => l === maior) ? `matriz ${num(n)} por ${num(maior)}` : `matriz de ${num(n)} linhas`;
  }
  const nome = NOME[d.forma] || d.forma;
  if (!n) return `${nome} ${nome === 'tupla' ? 'vazia' : 'vazio'}`;
  if (d.forma === 'dicionário') return `${nome} com ${num(n)} ${n === 1 ? 'chave' : 'chaves'}`;
  return `${nome} de ${num(n)}`;
}

/** Os nomes das variáveis em cada posição do eixo. */
function porPosicao(apontados: Apontado[], eixo: number, total: number) {
  const dentro = new Map<number, string[]>();
  const fora: Apontado[] = [];
  for (const a of apontados) {
    if (a.eixo !== eixo) continue;
    if (a.valor < 0 || a.valor >= total) fora.push(a);
    else dentro.set(a.valor, [...(dentro.get(a.valor) || []), a.nome]);
  }
  return { dentro, fora };
}

function Fora({ fora, onde }: { fora: Apontado[]; onde: string }) {
  if (!fora.length) return null;
  return (
    <p className="grade-fora">
      {fora.map((a, i) => (
        <span key={a.nome}>
          {i ? ', ' : ''}
          <code>{`${a.nome} = ${a.texto ?? a.valor}`}</code>
        </span>
      ))}{' '}
      fora {onde}
    </p>
  );
}

/** Leva a casa em uso para dentro da parte visível, sem mexer na rolagem da página. */
function useCasaVisivel(chave: string) {
  const area = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = area.current;
    if (!el) return;
    const alvo = el.querySelector<HTMLElement>('.casa.escrita, .casa.lida, .casa.aqui');
    if (!alvo) return;
    const a = el.getBoundingClientRect();
    const c = alvo.getBoundingClientRect();
    const folga = 44;
    if (c.left < a.left + folga) el.scrollLeft -= a.left + folga - c.left;
    else if (c.right > a.right - 8) el.scrollLeft += c.right - a.right + 8;
    if (c.top < a.top + folga) el.scrollTop -= a.top + folga - c.top;
    else if (c.bottom > a.bottom - 8) el.scrollTop += c.bottom - a.bottom + 8;
  }, [chave]);
  return area;
}

function useChaves(textos: string[]) {
  const guardado = useRef<{ textos: string[]; chaves: number[] } | null>(null);
  const n = useRef(0);
  return useMemo(() => {
    const antes = guardado.current;
    if (antes && antes.textos === textos) return antes.chaves;
    const chaves = chavesDasCasas(textos, antes, () => n.current++);
    guardado.current = { textos, chaves };
    return chaves;
  }, [textos]);
}

/** Largura comum das casas, pelo maior texto. */
const larguraDasCasas = (textos: Iterable<string>) => {
  let n = 1;
  for (const t of textos) n = Math.max(n, [...t].length);
  return { '--casa': `max(36px, calc(${Math.min(n, 16)}ch + 18px))` } as React.CSSProperties;
};

/**
 * O andar do nome de cada posição: dois nomes que se encostariam ficam um
 * acima do outro. `casa` é a largura aproximada de uma casa, em pixels.
 */
function andares(dentro: Map<number, string[]>, casa: number): Map<number, number> {
  const m = new Map<number, number>();
  const fim = [-Infinity, -Infinity, -Infinity];
  for (const i of [...dentro.keys()].sort((a, b) => a - b)) {
    const meia = (dentro.get(i)!.join(' ').length * 7.6) / 2;
    const centro = i * (casa + 4);
    let andar = fim.findIndex((f) => centro - meia > f + 5);
    if (andar < 0) andar = 2;
    fim[andar] = centro + meia;
    m.set(i, andar);
  }
  return m;
}

function Vetor({ d, montao, passo }: { d: DesenhoDeGrade; montao: Montao; passo: number }) {
  const reduzido = useMovimentoReduzido();
  const itens: Valor[] = montao[String(d.id)]?.itens || [];
  const marcas = useMemo(() => mapaDeMarcas(d), [d]);
  const { dentro, fora } = porPosicao(d.apontados, 0, itens.length);
  const foco = d.marcas.escritas[0]?.[0] ?? d.marcas.lidas[0]?.[0] ?? [...dentro.keys()][0] ?? -1;
  const { de, ate, controle } = useFaixa(itens.length, foco, passo);
  const visiveis = useMemo(() => itens.slice(de, ate).map((v) => resumo(v, montao)), [itens, montao, de, ate]);
  const chaves = useChaves(visiveis);
  const temIndice = d.forma === 'vetor' || d.forma === 'tupla' || d.forma === 'texto';
  const temNomes = d.apontados.some((a) => a.eixo === 0);
  const desliza = visiveis.length <= DESLIZAM && !reduzido;
  const casa = Math.max(36, Math.min(16, Math.max(1, ...visiveis.map((t) => t.length))) * 7.9 + 18);
  const andar = andares(dentro, casa);
  // a altura vale para todos os passos do laço: conta os nomes, não onde eles estão agora
  const nomesDoEixo = d.apontados.filter((a) => a.eixo === 0);
  const alturas = nomesDoEixo.length > 1 && nomesDoEixo.some((a) => a.nome.length * 7.6 > casa - 4) ? Math.min(3, nomesDoEixo.length) : 1;
  return (
    <>
      {controle}
      {itens.length > 0 && (
        <LayoutGroup id={`grade${d.id}`}>
          <div className="grade-vetor" style={{ ...larguraDasCasas(visiveis), '--andares': alturas } as React.CSSProperties}>
            {visiveis.map((t, k) => {
              const i = de + k;
              const nomes = dentro.get(i);
              const classe = `casa ${marcas.get(`0:${i}`) || ''}`;
              return (
                <div key={i} className={`grade-posicao ${nomes ? 'apontada' : ''}`}>
                  {temNomes && (
                    <span className="grade-nome-lugar">
                      {nomes && <span className="grade-nome" style={{ '--andar': andar.get(i) } as React.CSSProperties}>{nomes.join(' ')}</span>}
                    </span>
                  )}
                  {desliza ? (
                    <motion.span className={classe} title={t} key={chaves[k]} layoutId={`c${chaves[k]}`} transition={{ type: 'spring', stiffness: 260, damping: 30 }}>
                      {t}
                    </motion.span>
                  ) : (
                    <span className={classe} title={t}>{t}</span>
                  )}
                  {temIndice && <span className="grade-indice">{i}</span>}
                </div>
              );
            })}
          </div>
        </LayoutGroup>
      )}
      {d.forma === 'conjunto' ? (
        // o lugar da linha fica guardado: a variável entra e sai do conjunto a cada volta
        d.apontados.length > 0 && <div className="grade-lugar-de-fora"><Fora fora={fora} onde="do conjunto" /></div>
      ) : (
        <Fora fora={fora} onde={d.forma === 'texto' ? 'do texto' : 'do vetor'} />
      )}
    </>
  );
}

function Matriz({ d, montao, passo }: { d: DesenhoDeGrade; montao: Montao; passo: number }) {
  const linhas = d.grade.map((l) => (montao[String(l)]?.itens || []) as Valor[]);
  const largura = Math.max(0, ...linhas.map((l) => l.length));
  const marcas = useMemo(() => mapaDeMarcas(d), [d]);
  const nasLinhas = porPosicao(d.apontados, 0, linhas.length);
  const nasColunas = porPosicao(d.apontados, 1, largura);
  const uso = d.marcas.escritas[0] ?? d.marcas.lidas[0];
  const linhaFoco = uso?.[0] ?? d.marcas.linhas[0] ?? [...nasLinhas.dentro.keys()][0] ?? -1;
  const colunaFoco = uso?.[1] ?? [...nasColunas.dentro.keys()][0] ?? -1;
  const l = useFaixa(linhas.length, linhaFoco, passo, LINHAS, 'linhas');
  const c = useFaixa(largura, colunaFoco, passo, COLUNAS, 'colunas');
  const area = useCasaVisivel(`${passo}:${l.de}:${c.de}`);
  const textos = linhas.slice(l.de, l.ate).map((xs) => xs.slice(c.de, c.ate).map((v) => resumo(v, montao)));
  const colunas = Array.from({ length: c.ate - c.de }, (_, k) => c.de + k);
  const temLinhas = d.apontados.some((a) => a.eixo === 0);
  const temColunas = d.apontados.some((a) => a.eixo === 1);
  // o cruzamento só diz algo com um índice em cada borda
  const [linhaAqui, colunaAqui] = nasLinhas.dentro.size === 1 && nasColunas.dentro.size === 1 ? [[...nasLinhas.dentro.keys()][0], [...nasColunas.dentro.keys()][0]] : [-1, -1];
  return (
    <>
      {l.controle}
      {c.controle}
      <div className="grade-rolagem" ref={area}>
        <table className="grade-matriz" style={larguraDasCasas(textos.flat())}>
          <thead>
            {temColunas && (
              <tr className="grade-nomes">
                {temLinhas && <td />}
                <td />
                {colunas.map((j) => (
                  <td key={j} className="grade-nome">{nasColunas.dentro.get(j)?.join(' ')}</td>
                ))}
              </tr>
            )}
            <tr>
              {temLinhas && <td />}
              <td />
              {colunas.map((j) => (
                <th key={j} scope="col" className={`grade-indice ${nasColunas.dentro.has(j) ? 'apontado' : ''}`}>{d.rotulos?.[j] ?? j}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {textos.map((xs, k) => {
              const i = l.de + k;
              return (
                <tr key={i}>
                  {temLinhas && <td className="grade-nome da-linha">{nasLinhas.dentro.get(i)?.join(' ')}</td>}
                  <th scope="row" className={`grade-indice ${nasLinhas.dentro.has(i) ? 'apontado' : ''}`}>{d.rotulos?.[i] ?? i}</th>
                  {colunas.map((j, n) => {
                    if (n >= xs.length) return <td key={j}>{j < linhas[i].length ? null : <span className="casa falta" />}</td>;
                    const marca = marcas.get(`${i}:${j}`) || (d.marcas.linhas.includes(i) ? 'lida' : '');
                    const aqui = i === linhaAqui && j === colunaAqui && marca !== 'lida' && marca !== 'escrita' ? 'aqui' : '';
                    return (
                      <td key={j}>
                        <span className={`casa ${marca} ${aqui}`} title={xs[n]}>{xs[n]}</span>
                      </td>
                    );
                  })}
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      <Fora fora={nasLinhas.fora} onde="das linhas" />
      <Fora fora={nasColunas.fora} onde="das colunas" />
    </>
  );
}

/** Itens de um valor composto que cabem na linha da chave. */
const DENTRO = 10;

/** Um vetor, tupla ou conjunto dentro de um dicionário: a mesma casa, menor, uma por item. */
function Valores({ v, d, montao, antes }: { v: Valor; d: DesenhoDeGrade; montao: Montao; antes?: Montao | null }) {
  const o = montao[String(v.ref)];
  const pares: [string, string][] = o.entradas ? o.entradas.map(([k, x]: [Valor, Valor]) => [resumo(k, montao), resumo(x, montao)]) : o.itens.map((x: Valor) => ['', resumo(x, montao)]);
  const usadas = d.dentro?.find(([id]) => id === v.ref)?.[1];
  const marcas = usadas ? mapaDeMarcas({ ...d, marcas: usadas }) : null;
  // o que entrou no fim neste passo
  const eram = antes?.[String(v.ref)];
  const tinha = eram ? (eram.itens || eram.entradas || []).length : Infinity;
  if (!pares.length) return <span className="casa mini falta-itens">vazio</span>;
  // a faixa que contém a casa em uso
  const foco = tinha < pares.length ? pares.length - 1 : (usadas?.escritas[0]?.[0] ?? usadas?.lidas[0]?.[0] ?? 0);
  const de = pares.length > DENTRO ? Math.min(Math.floor(foco / DENTRO) * DENTRO, pares.length - DENTRO) : 0;
  return (
    <>
      {de > 0 && <span className="grade-mais">{`${de} antes`}</span>}
      <span className={`casas-dentro ${o.tipo}`}>
        {pares.slice(de, de + DENTRO).map(([k, t], i) => (
          <span key={de + i} className={`casa mini ${de + i >= tinha ? 'escrita' : marcas?.get(`0:${de + i}`) || ''}`} title={k ? `${k}: ${t}` : t}>
            {k && <span className="chave-mini">{`${k}: `}</span>}
            {t}
          </span>
        ))}
      </span>
      {pares.length > de + DENTRO && <span className="grade-mais">{`mais ${pares.length - de - DENTRO}`}</span>}
    </>
  );
}

const composto = (v: Valor, montao: Montao) => {
  const o = ehRef(v) ? montao[String(v.ref)] : null;
  return !!o && !o.classe && (Array.isArray(o.itens) || Array.isArray(o.entradas));
};

function Dicionario({ d, montao, antes, passo }: { d: DesenhoDeGrade; montao: Montao; antes?: Montao | null; passo: number }) {
  const entradas: [Valor, Valor][] = montao[String(d.id)]?.entradas || [];
  const marcas = useMemo(() => mapaDeMarcas(d), [d]);
  const { dentro, fora } = porPosicao(d.apontados, 0, entradas.length);
  const foco = d.marcas.escritas[0]?.[0] ?? d.marcas.lidas[0]?.[0] ?? [...dentro.keys()][0] ?? -1;
  const { de, ate, controle } = useFaixa(entradas.length, foco, passo);
  const visiveis = entradas.slice(de, ate).map(([k, v]) => ({ k: resumo(k, montao), v, t: composto(v, montao) ? '' : resumo(v, montao) }));
  const simples = visiveis.every((x) => x.t);
  const maior = (ts: string[]) => Math.min(16, Math.max(1, ...ts.map((t) => [...t].length)));
  const nomes = Math.max(0, ...d.apontados.map((a) => a.nome.length + 2));
  // pares curtos ficam em colunas; a largura conta o nome da variável, para nada andar quando ele troca de par
  const largura = `calc(${maior(visiveis.map((x) => x.k)) + maior(visiveis.map((x) => x.t)) + nomes}ch + 84px)`;
  return (
    <>
      {controle}
      {entradas.length > 0 && (
        <dl className={`grade-pares ${simples && visiveis.length > 6 ? 'em-colunas' : ''}`} style={{ ...larguraDasCasas(visiveis.map((x) => x.k)), '--par': largura, '--valor': `calc(${maior(visiveis.map((x) => x.t))}ch + 18px)` } as React.CSSProperties}>
          {visiveis.map(({ k, v, t }, n) => {
            const marca = marcas.get(`0:${de + n}`) || '';
            const quem = dentro.get(de + n);
            return (
              <div key={k} className="grade-par">
                <dt className={`casa chave ${marca}`} title={k}>{k}</dt>
                <span className="grade-liga" aria-hidden />
                {t ? (
                  <dd className={`casa ${marca}`} title={t}>{t}</dd>
                ) : (
                  <dd className="grade-valor-composto">
                    <Valores v={v} d={d} montao={montao} antes={antes} />
                  </dd>
                )}
                {quem && <span className="grade-nome ao-lado">{`← ${quem.join(' ')}`}</span>}
              </div>
            );
          })}
        </dl>
      )}
      {d.apontados.length > 0 && <div className="grade-lugar-de-fora"><Fora fora={fora} onde="do dicionário" /></div>}
    </>
  );
}

/** A grade inteira. `passo` muda a cada passo mostrado, para a faixa e a rolagem acompanharem. */
export function Grade({ d, montao, antes, passo }: { d: DesenhoDeGrade; montao: Montao; antes?: Montao | null; passo: number }) {
  if (d.forma === 'matriz') return <Matriz d={d} montao={montao} passo={passo} />;
  if (d.forma === 'dicionário') return <Dicionario d={d} montao={montao} antes={antes} passo={passo} />;
  return <Vetor d={d} montao={montao} passo={passo} />;
}
