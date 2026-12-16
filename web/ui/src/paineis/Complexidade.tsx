// Aba Big O: quantas operações uma função faz para cada tamanho de entrada.
// A IDE gera as entradas (n de 10 a 100.000; aleatória, já ordenada e
// invertida para vetores de inteiros), conta comparações, atribuições e
// acessos de cada chamada e ajusta uma ordem aos pontos. Ao lado fica o
// palpite pela leitura dos laços; quando os dois discordam, a tela mostra os dois.
import { Fragment, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { motion } from 'motion/react';
import * as Select from '@radix-ui/react-select';
import { ChevronDown, Check, Gauge, ChartSpline, TriangleAlert } from 'lucide-react';
import { useEstado, type CasoBigO, type FuncaoBigO, type MedidaBigO } from '../estado';
import * as c from '../controle';
import { Botao } from '../componentes/ui';
import { Vazio, LinkLinha } from './comum';

/** Cor de cada caso no gráfico e nos títulos (variáveis do tema). */
const COR: Record<string, string> = {
  aleatoria: 'var(--c-num)',
  ordenada: 'var(--verde)',
  invertida: 'var(--c-txt)',
  n: 'var(--verde)',
  gerada: 'var(--verde)',
};

/** O que cada caso é para o algoritmo, quando a entrada é um vetor. */
const PAPEL: Record<string, string> = {
  aleatoria: 'caso médio',
  ordenada: 'em geral o melhor caso',
  invertida: 'em geral o pior caso',
};

const milhar = (n: number) => Math.round(n).toLocaleString('pt-BR');

/** Rótulo curto de uma potência de 10 no eixo. */
function potencia(v: number) {
  if (v >= 1e9) return `${milhar(v / 1e9)} bi`;
  if (v >= 1e6) return `${milhar(v / 1e6)} mi`;
  return milhar(v);
}

function ms(v: number) {
  if (v < 1) return `${v.toLocaleString('pt-BR', { maximumFractionDigits: 2 })} ms`;
  if (v < 1000) return `${v.toLocaleString('pt-BR', { maximumFractionDigits: 0 })} ms`;
  return `${(v / 1000).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} s`;
}

/** f(n) de cada ordem, na mesma numeração do núcleo. */
function valorDaOrdem(k: number, n: number) {
  const lg = Math.max(1, Math.log2(n));
  return [1, lg, n, n * Math.log2(Math.max(2, n)), n * n, n * n * n, 2 ** n][k] ?? n;
}

/** Posição de cada ordem, para saber se a medida ficou abaixo ou acima do palpite. */
const ORDENS = ['O(1)', 'O(log n)', 'O(n)', 'O(n log n)', 'O(n²)', 'O(n³)', 'O(2ⁿ)'];
const posicao = (notacao: string) => ORDENS.indexOf(notacao);

function useLargura<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [largura, setLargura] = useState(640);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const medir = () => setLargura(Math.max(320, el.clientWidth));
    medir();
    if (typeof ResizeObserver !== 'function') return;
    const ro = new ResizeObserver(medir);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return [ref, largura] as const;
}

/** Operações por n nos casos medidos, em escala logarítmica nos dois eixos. */
function Grafico({ medidas, ordem }: { medidas: MedidaBigO[]; ordem: string[] }) {
  const [ref, largura] = useLargura<HTMLDivElement>();
  const altura = 250;
  const m = { esq: 58, dir: 150, cima: 14, baixo: 30 };
  const pontos = medidas.flatMap((x) => x.pontos);
  if (!pontos.length) return <div ref={ref} className="bigo-grafico" />;
  const nMin = Math.min(...pontos.map((p) => p.n));
  const nMax = Math.max(...pontos.map((p) => p.n));
  const oMin = Math.max(1, Math.min(...pontos.map((p) => p.operacoes)));
  const oMax = Math.max(...pontos.map((p) => p.operacoes));
  const x0 = Math.floor(Math.log10(nMin));
  const x1 = Math.max(x0 + 1, Math.ceil(Math.log10(nMax)));
  const y0 = Math.floor(Math.log10(oMin));
  const y1 = Math.max(y0 + 1, Math.ceil(Math.log10(oMax)));
  const w = largura - m.esq - m.dir;
  const h = altura - m.cima - m.baixo;
  const X = (n: number) => m.esq + ((Math.log10(n) - x0) / (x1 - x0)) * w;
  const Y = (o: number) => m.cima + h - ((Math.log10(Math.max(1, o)) - y0) / (y1 - y0)) * h;
  const passoY = Math.max(1, Math.ceil((y1 - y0) / 6));

  // rótulos no fim de cada linha, afastados para não se encostarem
  const fins = medidas
    .filter((x) => x.pontos.length)
    .map((x) => {
      const u = x.pontos[x.pontos.length - 1];
      return { chave: x.caso.chave, x: X(u.n), y: Y(u.operacoes), texto: `${x.caso.rotulo}${x.ajuste ? `, ${x.ajuste.notacao}` : ''}` };
    })
    .sort((a, b) => a.y - b.y);
  for (let i = 1; i < fins.length; i++) if (fins[i].y - fins[i - 1].y < 15) fins[i].y = fins[i - 1].y + 15;

  const ordenadas = ordem.map((k) => medidas.find((x) => x.caso.chave === k)).filter(Boolean) as MedidaBigO[];
  return (
    <div ref={ref} className="bigo-grafico">
      <svg width={largura} height={altura} role="img" aria-label="Operações por tamanho da entrada, escala logarítmica">
        {Array.from({ length: x1 - x0 + 1 }, (_, i) => x0 + i).map((e) => (
          <g key={`x${e}`}>
            <line className="bigo-grade" x1={X(10 ** e)} x2={X(10 ** e)} y1={m.cima} y2={m.cima + h} />
            <text className="bigo-eixo" x={X(10 ** e)} y={altura - 10} textAnchor="middle">{potencia(10 ** e)}</text>
          </g>
        ))}
        {Array.from({ length: y1 - y0 + 1 }, (_, i) => y0 + i)
          .filter((e) => (e - y0) % passoY === 0)
          .map((e) => (
            <g key={`y${e}`}>
              <line className="bigo-grade" x1={m.esq} x2={m.esq + w} y1={Y(10 ** e)} y2={Y(10 ** e)} />
              <text className="bigo-eixo" x={m.esq - 8} y={Y(10 ** e) + 4} textAnchor="end">{potencia(10 ** e)}</text>
            </g>
          ))}
        <text className="bigo-eixo bigo-eixo-nome" x={m.esq + w} y={altura - 10} textAnchor="start" dx={30}>n</text>
        <text className="bigo-eixo bigo-eixo-nome" x={m.esq} y={m.cima - 2} textAnchor="start" dx={-50}>operações</text>
        {ordenadas.map((x) => {
          const cor = COR[x.caso.chave] || 'var(--verde)';
          const linha = x.pontos.map((p, i) => `${i ? 'L' : 'M'}${X(p.n).toFixed(1)},${Y(p.operacoes).toFixed(1)}`).join(' ');
          let curva = '';
          const a = x.ajuste;
          if (a && a.indice < 6 && x.pontos.length > 1) {
            const n0 = x.pontos[0].n;
            const n1 = x.pontos[x.pontos.length - 1].n;
            curva = Array.from({ length: 41 }, (_, i) => {
              const n = n0 * (n1 / n0) ** (i / 40);
              return `${i ? 'L' : 'M'}${X(n).toFixed(1)},${Y(a.a * valorDaOrdem(a.indice, n) + a.b).toFixed(1)}`;
            }).join(' ');
          }
          return (
            <g key={x.caso.chave} style={{ color: cor }} data-caso={x.caso.chave}>
              {curva && <path className="bigo-ajuste" d={curva} />}
              <motion.path className="bigo-linha" d={linha} initial={{ pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: 0.6, ease: [0.22, 1, 0.36, 1] }} />
              {x.pontos.map((p) => (
                <circle key={p.n} className="bigo-ponto" cx={X(p.n)} cy={Y(p.operacoes)} r={3}>
                  <title>{`n = ${milhar(p.n)}: ${milhar(p.operacoes)} operações`}</title>
                </circle>
              ))}
            </g>
          );
        })}
        {fins.map((f) => (
          <text key={f.chave} className="bigo-rotulo" x={f.x + 8} y={f.y + 4} style={{ fill: COR[f.chave] || 'var(--verde)' }}>
            {f.texto}
          </text>
        ))}
      </svg>
    </div>
  );
}

/** Resumo curto de onde a medida parou, para caber na coluna do caso. */
function paradaCurta(p: NonNullable<MedidaBigO['parada']>) {
  if (p.tipo === 'orcamento') return `parou antes de n\u00a0=\u00a0${milhar(p.n)}`;
  if (p.tipo === 'estourou') return `parou em n\u00a0=\u00a0${milhar(p.n)}`;
  return `falhou com n\u00a0=\u00a0${milhar(p.n)}`;
}

/** Um caso medido: a ordem e até onde mediu. Os números ficam na tabela única. */
function Caso({ chave, rotulo, medida, medindo }: { chave: string; rotulo: string; medida?: MedidaBigO; medindo: boolean }) {
  const ultimo = medida?.pontos[medida.pontos.length - 1];
  return (
    <section className="bigo-caso" data-caso={chave} aria-busy={medindo}>
      <header>
        <span className="bigo-caso-nome" style={{ color: COR[chave] }}>{rotulo}</span>
        {PAPEL[chave] && <span className="bigo-caso-papel">{PAPEL[chave]}</span>}
      </header>
      {medida ? (
        <>
          <div className="bigo-ordem">
            <strong>{medida.ajuste ? medida.ajuste.notacao : 'sem ordem'}</strong>
            <span>{medida.ajuste ? medida.ajuste.nome : 'poucos tamanhos medidos'}</span>
          </div>
          {ultimo && (
            <p className="bigo-ate">
              {milhar(ultimo.operacoes)} operações com n = {milhar(ultimo.n)}
            </p>
          )}
          {medida.parada && <p className={`bigo-parada${medida.parada.tipo === 'erro' ? ' bigo-falhou' : ''}`}>{paradaCurta(medida.parada)}</p>}
        </>
      ) : (
        <p className="bigo-esperando">{medindo ? 'medindo...' : 'na fila'}</p>
      )}
    </section>
  );
}

/** Uma tabela só com os três casos lado a lado, uma linha por tamanho de entrada. */
function Tabela({ casos, medidas }: { casos: CasoBigO[]; medidas: Record<string, MedidaBigO> }) {
  const tamanhos = [...new Set(casos.flatMap((k) => medidas[k.chave]?.pontos.map((p) => p.n) ?? []))].sort((a, b) => a - b);
  if (!tamanhos.length) return null;
  const paradas = casos.filter((k) => medidas[k.chave]?.parada);
  return (
    <section className="bigo-numeros">
      <div className="bigo-rolagem">
        <table className="bigo-tabela bigo-tabela-casos" id="bigoTabela">
          <thead>
            <tr>
              <th scope="col" rowSpan={2}>n</th>
              {casos.map((k) => (
                <th key={k.chave} scope="colgroup" colSpan={2} className="bigo-grupo" style={{ color: COR[k.chave] }}>{k.rotulo}</th>
              ))}
            </tr>
            <tr>
              {casos.map((k) => (
                <Fragment key={k.chave}>
                  <th scope="col" className="bigo-inicio-grupo">operações</th>
                  <th scope="col">tempo</th>
                </Fragment>
              ))}
            </tr>
          </thead>
          <tbody>
            {tamanhos.map((n) => (
              <tr key={n}>
                <td>{milhar(n)}</td>
                {casos.map((k) => {
                  const m = medidas[k.chave];
                  const p = m?.pontos.find((x) => x.n === n);
                  if (p) {
                    return (
                      <Fragment key={k.chave}>
                        <td className="bigo-inicio-grupo" title={`${milhar(p.comparacoes)} comparações, ${milhar(p.atribuicoes)} atribuições, ${milhar(p.acessos)} acessos, ${milhar(p.chamadas)} chamadas`}>
                          {milhar(p.operacoes)}
                        </td>
                        <td className="bigo-tempo">{ms(p.ms)}</td>
                      </Fragment>
                    );
                  }
                  const ultimoN = m?.pontos[m.pontos.length - 1]?.n ?? 0;
                  const primeiraFalta = !!m?.parada && n === tamanhos.find((t) => t > ultimoN);
                  return (
                    <td key={k.chave} colSpan={2} className="bigo-inicio-grupo bigo-vazio">
                      {primeiraFalta ? (m!.parada!.tipo === 'erro' ? 'falhou' : 'parou') : ''}
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {paradas.length > 0 && (
        <ul className="bigo-paradas" id="bigoParadas">
          {paradas.map((k) => (
            <li key={k.chave}>
              <span style={{ color: COR[k.chave] }}>{k.rotulo}</span>: {medidas[k.chave].parada!.texto}.
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** O palpite pela leitura e, quando a medida discorda, as duas lado a lado. */
function Palpite({ f, medidas }: { f: FuncaoBigO; medidas: MedidaBigO[] }) {
  const linhas = f.palpite.linhas;
  const discordam = medidas.filter((m) => m.ajuste && m.ajuste.notacao !== f.palpite.notacao);
  return (
    <div className="bigo-palpite" id="bigoPalpite">
      <p>
        <span className="bigo-rotulo-texto">Palpite pela leitura do código</span>{' '}
        <strong>{f.palpite.notacao}</strong>, {f.palpite.motivo}
        {linhas.length > 0 && (
          <>
            {' '}(
            {linhas.map((l, i) => (
              <span key={l}>
                {i > 0 && (i === linhas.length - 1 ? ' e ' : ', ')}
                <LinkLinha linha={l}>{i === 0 ? `linha${linhas.length > 1 ? 's' : ''} ${l}` : String(l)}</LinkLinha>
              </span>
            ))}
            )
          </>
        )}
        .
      </p>
      {discordam.map((m) => {
        const abaixo = posicao(m.ajuste!.notacao) < posicao(f.palpite.notacao);
        return (
          <p key={m.caso.chave} className="bigo-discorda" data-caso={m.caso.chave}>
            Com a entrada {m.caso.rotulo}, a medida dá <strong>{m.ajuste!.notacao}</strong> e a leitura dá <strong>{f.palpite.notacao}</strong>.{' '}
            {abaixo
              ? 'A leitura supõe que cada laço roda até o fim; com esta entrada algum laço para antes.'
              : 'A medida cresce mais rápido do que os laços sugerem: confira a recursão e as funções chamadas.'}
          </p>
        );
      })}
    </div>
  );
}

/** Onde as operações acontecem: cada função do programa chamada na medida. */
function PorFuncao({ medida }: { medida: MedidaBigO }) {
  if (medida.funcoes.length < 2) return null;
  const i = medida.pontos.length - 1;
  const n = medida.pontos[i]?.n ?? 0;
  return (
    <section className="bigo-funcoes" id="bigoFuncoes">
      <h3>
        Onde as operações acontecem <span>entrada {medida.caso.rotulo}, n = {milhar(n)}</span>
      </h3>
      <table className="bigo-tabela">
        <thead>
          <tr>
            <th scope="col">função</th>
            <th scope="col">chamadas</th>
            <th scope="col">próprias</th>
            <th scope="col">com as chamadas</th>
            <th scope="col">ordem das próprias</th>
          </tr>
        </thead>
        <tbody>
          {medida.funcoes.map((f) => (
            <tr key={f.nome}>
              <td className="bigo-nome-funcao">{f.nome}</td>
              <td>{milhar(f.chamadas[i] ?? 0)}</td>
              <td>{milhar(f.proprias[i] ?? 0)}</td>
              <td>{milhar(f.total[i] ?? 0)}</td>
              <td>{f.ordem_propria ?? ''}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

function Notas({ f, medidas }: { f: FuncaoBigO; medidas: MedidaBigO[] }) {
  const exponencial = medidas.some((m) => m.ajuste?.notacao === 'O(2ⁿ)') || f.palpite.notacao === 'O(2ⁿ)';
  const topo = medidas.find((m) => m.aviso_topo)?.aviso_topo;
  const orcamento = medidas[0]?.orcamento;
  return (
    <ul className="bigo-notas" id="bigoNotas">
      <li>A ordem medida é um ajuste aos pontos medidos, não uma prova. Operações são comparações, atribuições e acessos a vetores e campos.</li>
      {f.biblioteca.length > 0 && (
        <li>
          O que roda dentro de {f.biblioteca.map((b, i) => (
            <span key={b}>{i > 0 && (i === f.biblioteca.length - 1 ? ' e ' : ', ')}<code>{b}</code></span>
          ))} é da biblioteca e não entra na conta.
        </li>
      )}
      <li>O tempo depende da máquina e do navegador; a ordem sai das contagens, não do tempo.</li>
      {exponencial && <li>O(2ⁿ) só aparece com n pequeno: a medida para quando o próximo n passaria do limite.</li>}
      {orcamento && medidas.some((m) => m.parada?.tipo !== 'erro' && m.parada) && (
        <li>Cada medida pode gastar até {milhar(orcamento)} passos da máquina; casos lentos param antes de 100.000.</li>
      )}
      {topo && <li>O código de fora das funções parou com erro ({topo}). As funções declaradas antes dele foram medidas assim mesmo.</li>}
    </ul>
  );
}

function Entradas({ f }: { f: FuncaoBigO }) {
  if (f.gerador) {
    return (
      <p className="bigo-entradas">
        Entradas geradas por <code>{f.gerador}</code>.
      </p>
    );
  }
  return (
    <p className="bigo-entradas">
      {f.parametros.map((p, i) => (
        <span key={p.nome}>
          {i > 0 && '; '}
          <code>{p.nome}</code> recebe {p.entrada}
        </span>
      ))}
    </p>
  );
}

export function Complexidade() {
  const bigO = useEstado((s) => s.bigO);
  const rodando = useEstado((s) => s.rodando);
  const carga = useEstado((s) => s.carga);
  useEffect(() => {
    if (carga === 'pronto') void c.listarComplexidade();
  }, [carga]);

  const f = bigO.funcoes.find((x) => x.nome === bigO.escolha);
  const daEscolha = f && bigO.medidaDe === f.nome;
  const medidas = useMemo(
    () => (daEscolha && f ? f.casos.map((k) => bigO.medidas[k.chave]).filter(Boolean) : []),
    [daEscolha, f, bigO.medidas],
  );

  if (!bigO.funcoes.length) {
    return (
      <div className="painel-bigo" id="bigoVazio">
        <Vazio icone={<ChartSpline size={22} />} titulo="Meça o Big O das suas funções">
          <p>
            Escreva uma função que receba um vetor de inteiros ou um inteiro n. A IDE roda a função com n de 10 a 100.000, conta as operações e compara com o que os laços do código sugerem.
          </p>
        </Vazio>
      </div>
    );
  }

  const ordem = f ? f.casos.map((k) => k.chave) : [];
  return (
    <div className="painel-bigo">
      <div className="cabeca-painel">
        <Select.Root value={bigO.escolha} onValueChange={c.escolherFuncaoBigO}>
          <Select.Trigger className="seletor" id="selFuncaoBigO" aria-label="Função">
            <Select.Value />
            <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
          </Select.Trigger>
          <Select.Portal>
            <Select.Content className="menu menu-select" position="popper" sideOffset={6} collisionPadding={10}>
              <Select.Viewport>
                {bigO.funcoes.map((o) => (
                  <Select.Item key={o.nome} value={o.nome} className="menu-item">
                    <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                    <Select.ItemText>{o.nome}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Viewport>
            </Select.Content>
          </Select.Portal>
        </Select.Root>
        <Botao variante="primario" tamanho="p" id="btMedirBigO" icone={<Gauge size={14} />} onClick={c.medirComplexidade} disabled={rodando || !f || !f.casos.length}>
          {bigO.medindo ? 'Medindo...' : 'Medir'}
        </Botao>
        <span className="espaco" />
        {f && <LinkLinha linha={f.linha}>linha {f.linha}</LinkLinha>}
      </div>

      {f && (
        <div className="bigo-corpo">
          <p className="bigo-assinatura">
            <code>
              {f.nome}({f.parametros.map((p) => (p.tipo ? `${p.nome}: ${p.tipo}` : p.nome)).join(', ')})
            </code>
          </p>
          {f.casos.length ? <Entradas f={f} /> : (
            <div className="bigo-sem-entrada" id="bigoSemEntrada">
              <p>Não dá para medir esta função ainda: {f.motivo}.</p>
              <pre>
                <code>{`função entrada${f.nome[0].toUpperCase()}${f.nome.slice(1)}(n: inteiro, ordem: texto) {\n    // ordem é "aleatória", "ordenada" ou "invertida"\n    retorna ...\n}`}</code>
              </pre>
            </div>
          )}

          <Palpite f={f} medidas={medidas} />

          {bigO.erro && daEscolha && (
            <p className="bigo-erro" role="alert"><TriangleAlert size={14} /> {bigO.erro}</p>
          )}
          {daEscolha && bigO.desatualizado && <p className="nota" id="bigoDesatualizado">O código mudou depois desta medida. Clique em Medir de novo para ver a versão atual.</p>}

          {daEscolha && (medidas.length > 0 || bigO.medindo) && (
            <>
              <Grafico medidas={medidas} ordem={ordem} />
              <p className="nota bigo-escala">Os dois eixos estão em escala logarítmica: cada potência de n vira uma reta, mais inclinada quanto maior a potência. A linha tracejada é a ordem ajustada; quando ela some, é porque passa por cima dos pontos medidos.</p>
              <div className={`bigo-casos casos-${f.casos.length}`} id="bigoCasos">
                {f.casos.map((k) => (
                  <Caso key={k.chave} chave={k.chave} rotulo={k.rotulo} medida={bigO.medidas[k.chave]} medindo={bigO.medindo === k.chave} />
                ))}
              </div>
              <Tabela casos={f.casos} medidas={daEscolha ? bigO.medidas : {}} />
              {medidas[0] && <PorFuncao medida={medidas[0]} />}
              <Notas f={f} medidas={medidas} />
            </>
          )}
        </div>
      )}
    </div>
  );
}
