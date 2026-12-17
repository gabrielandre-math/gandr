// A análise abaixo do gráfico do Big O: para cada curva, a ordem ajustada, o
// expoente medido, o R², quanto cresce quando n cresce 10 vezes e a projeção
// para n = 1 milhão; com duas ou mais curvas, a tabela lado a lado e as
// conclusões (quem cresce mais rápido, onde as curvas se cruzam, a distância
// entre elas no maior n medido).
import { Fragment } from 'react';
import type { MedidaBigO } from '../estado';
import {
  ORDENS,
  arredondar,
  cruzamentos,
  duracao,
  expoente,
  fatorDez,
  grandeza,
  projecao,
  r2,
  tempoEstimado,
  type Cruzamento,
} from './contasBigO';
import type { MarcaBigO } from './GraficoBigO';

/** Uma curva do gráfico: um caso de uma função, ou uma função na comparação. */
export interface SerieBigO {
  chave: string;
  nome: string;
  /** O que vem antes do nome numa frase: "a entrada " para "a entrada invertida". */
  prefixo?: string;
  cor: string;
  medida: MedidaBigO;
  /** Mostra o nome em fonte de código (nome de função). */
  codigo?: boolean;
}

const PROJETAR = 1_000_000;
const milhar = (n: number) => Math.round(n).toLocaleString('pt-BR');
const decimal = (v: number, casas = 2) => v.toLocaleString('pt-BR', { minimumFractionDigits: casas, maximumFractionDigits: casas });
const vezes = (v: number) => (v >= 100 ? grandeza(arredondar(v)) : v.toLocaleString('pt-BR', { maximumSignificantDigits: 2 }));
/** "1,8 trilhão de operações", "4.500 operações". */
const operacoes = (v: number) => `${grandeza(v)}${/milh|bilh|trilh|quatrilh/.test(grandeza(v)) ? ' de' : ''} operações`;

/** Ordena da curva que cresce mais devagar para a mais rápida: pela ordem ajustada e, no empate, por quantas operações faz no maior n. */
function compararCrescimento(a: SerieBigO, b: SerieBigO) {
  const pos = (s: SerieBigO) => {
    const i = s.medida.ajuste ? ORDENS.indexOf(s.medida.ajuste.notacao) : -1;
    return i < 0 ? 2.5 : i;
  };
  if (pos(a) !== pos(b)) return pos(a) - pos(b);
  const fim = (s: SerieBigO) => projecao(s.medida, PROJETAR) ?? s.medida.pontos[s.medida.pontos.length - 1]?.operacoes ?? 0;
  return fim(a) - fim(b);
}

function Nome({ s }: { s: SerieBigO }) {
  return (
    <span className="bigo-serie" style={{ color: s.cor }}>
      <svg width="16" height="8" aria-hidden="true">
        <line x1="1" y1="4" x2="15" y2="4" />
      </svg>
      {s.codigo ? <code>{s.nome}</code> : s.nome}
    </span>
  );
}

/** O nome dentro de uma frase, com o prefixo. */
function Ref({ s }: { s: SerieBigO }) {
  return (
    <>
      {s.prefixo}
      <Nome s={s} />
    </>
  );
}

/** Os cruzamentos de todos os pares, para marcar no gráfico e contar nas conclusões. */
export function todosCruzamentos(series: SerieBigO[]) {
  const lista: (Cruzamento & { a: SerieBigO; b: SerieBigO })[] = [];
  for (let i = 0; i < series.length; i++) {
    for (let j = i + 1; j < series.length; j++) {
      for (const c of cruzamentos(series[i].medida, series[j].medida, series[i].chave, series[j].chave)) {
        lista.push({ ...c, a: series[i], b: series[j] });
      }
    }
  }
  return lista.sort((x, y) => x.n - y.n);
}

/** As marcas do gráfico: até três cruzamentos. */
export function marcasDosCruzamentos(series: SerieBigO[]): MarcaBigO[] {
  return todosCruzamentos(series)
    .slice(0, 3)
    .map((c) => ({ n: c.n, operacoes: c.operacoes, texto: `cruzam em n ≈ ${milhar(arredondar(c.n))}` }));
}

function Conclusoes({ series }: { series: SerieBigO[] }) {
  const porChave = new Map(series.map((s) => [s.chave, s]));
  const ranking = [...series].sort(compararCrescimento);
  const cruz = todosCruzamentos(series);
  const linhas: React.ReactNode[] = [];

  linhas.push(
    <li key="ranking">
      Da que cresce mais devagar para a que cresce mais rápido:{' '}
      {ranking.map((s, i) => (
        <Fragment key={s.chave}>
          {i > 0 && (i === ranking.length - 1 ? ' e ' : ', ')}
          <Ref s={s} /> ({s.medida.ajuste?.notacao ?? 'sem ordem'})
        </Fragment>
      ))}
      .
    </li>,
  );

  // cruzamentos: até quando a mais rápida para n grande ainda perde
  for (const c of cruz.slice(0, 3)) {
    const antes = porChave.get(c.antes)!;
    const depois = porChave.get(c.depois)!;
    const comuns = antes.medida.pontos.filter((p) => depois.medida.pontos.some((q) => q.n === p.n));
    const ultimo = comuns[comuns.length - 1];
    const outro = ultimo && depois.medida.pontos.find((q) => q.n === ultimo.n);
    const razao = ultimo && outro && outro.operacoes > 0 ? ultimo.operacoes / outro.operacoes : null;
    linhas.push(
      <li key={`c${c.antes}${c.depois}${c.n}`}>
        Até n ≈ {milhar(arredondar(c.n))}, <Ref s={antes} /> faz menos operações que <Ref s={depois} />. Daí em diante é o contrário
        {razao && razao > 1 ? (
          <>
            : com n = {milhar(ultimo.n)}, <Ref s={antes} /> já faz {vezes(razao)} vezes mais.
          </>
        ) : (
          '.'
        )}
      </li>,
    );
  }

  // vizinhos no ranking que não se cruzam: a distância no maior n que os dois mediram
  for (let i = 1; i < ranking.length; i++) {
    const lento = ranking[i];
    const rapido = ranking[i - 1];
    if (cruz.some((c) => (c.antes === lento.chave && c.depois === rapido.chave) || (c.antes === rapido.chave && c.depois === lento.chave))) continue;
    const comuns = lento.medida.pontos.filter((p) => rapido.medida.pontos.some((q) => q.n === p.n));
    const u = comuns[comuns.length - 1];
    const q = u && rapido.medida.pontos.find((x) => x.n === u.n);
    if (!u || !q || q.operacoes <= 0) continue;
    const razao = u.operacoes / q.operacoes;
    if (razao < 1.05 && razao > 1 / 1.05) {
      linhas.push(
        <li key={`v${i}`}>
          Com n = {milhar(u.n)}, <Ref s={lento} /> e <Ref s={rapido} /> fazem quase o mesmo número de operações.
        </li>,
      );
    } else {
      const [mais, menos] = razao >= 1 ? [lento, rapido] : [rapido, lento];
      linhas.push(
        <li key={`v${i}`}>
          Com n = {milhar(u.n)}, <Ref s={mais} /> faz {vezes(Math.max(razao, 1 / razao))} vezes mais operações que <Ref s={menos} />
          {comuns.length > 1 && mais === lento ? ', e a diferença só aumenta com n.' : '.'}
        </li>,
      );
    }
  }

  // projeção para um n que não foi medido
  const proj = ranking
    .map((s) => ({ s, v: projecao(s.medida, PROJETAR) }))
    .filter((x): x is { s: SerieBigO; v: number } => x.v !== null && x.v > 0);
  if (proj.length) {
    linhas.push(
      <li key="proj">
        Pelas curvas ajustadas, com n = {milhar(PROJETAR)}:{' '}
        {proj.map(({ s, v }, i) => {
          const t = tempoEstimado(s.medida, v);
          return (
            <Fragment key={s.chave}>
              {i > 0 && (i === proj.length - 1 ? ' e ' : '; ')}
              <Ref s={s} /> faria cerca de {operacoes(v)}
              {t !== null && <> (uns {duracao(t)} nesta máquina)</>}
            </Fragment>
          );
        })}
        .
      </li>,
    );
  }

  // medidas que pararam antes de 100.000, juntas quando pararam no mesmo n
  const pararam = new Map<number, SerieBigO[]>();
  for (const s of series) {
    const u = s.medida.pontos[s.medida.pontos.length - 1];
    if (!u || !s.medida.parada || s.medida.parada.tipo === 'erro') continue;
    pararam.set(u.n, [...(pararam.get(u.n) ?? []), s]);
  }
  for (const [n, lista] of pararam) {
    linhas.push(
      <li key={`p${n}`}>
        Com{' '}
        {lista.map((s, i) => (
          <Fragment key={s.chave}>
            {i > 0 && (i === lista.length - 1 ? ' e ' : ', ')}
            <Ref s={s} />
          </Fragment>
        ))}
        , a medida foi até n = {milhar(n)}; acima disso os números vêm da curva ajustada, não da medida.
      </li>,
    );
  }

  return (
    <ul className="bigo-conclusoes" id="bigoConclusoes">
      {linhas}
    </ul>
  );
}

/** A tabela lado a lado: operações de cada curva por n, com a menor de cada linha em destaque. */
function LadoALado({ series }: { series: SerieBigO[] }) {
  const tamanhos = [...new Set(series.flatMap((s) => s.medida.pontos.map((p) => p.n)))].sort((a, b) => a - b);
  return (
    <div className="bigo-rolagem">
      <table className="bigo-tabela bigo-lado" id="bigoLadoALado">
        <thead>
          <tr>
            <th scope="col">n</th>
            {series.map((s) => (
              <th scope="col" key={s.chave}>
                <Nome s={s} />
              </th>
            ))}
            <th scope="col" title="a que mais faz dividida pela que menos faz, neste n">maior ÷ menor</th>
          </tr>
        </thead>
        <tbody>
          {tamanhos.map((n) => {
            const valores = series.map((s) => s.medida.pontos.find((p) => p.n === n)?.operacoes ?? null);
            const medidos = valores.filter((v): v is number => v !== null && v > 0);
            const menor = medidos.length > 1 ? Math.min(...medidos) : null;
            const maior = medidos.length > 1 ? Math.max(...medidos) : null;
            return (
              <tr key={n}>
                <td>{milhar(n)}</td>
                {valores.map((v, i) => (
                  <td key={series[i].chave} className={v !== null && v === menor ? 'bigo-menor' : v === null ? 'bigo-vazio' : ''}>
                    {v === null ? '' : milhar(v)}
                  </td>
                ))}
                <td className="bigo-razao">{menor && maior ? `${vezes(maior / menor)}×` : ''}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

export function AnaliseBigO({ series, ladoALado }: { series: SerieBigO[]; ladoALado: boolean }) {
  const medidas = series.filter((s) => s.medida.pontos.length > 0);
  if (!medidas.length) return null;
  return (
    <section className="bigo-analise" id="bigoAnalise">
      <h3>Como cada uma cresce</h3>
      <div className="bigo-rolagem">
        <table className="bigo-tabela bigo-ajustes" id="bigoAjustes">
          <thead>
            <tr>
              <th scope="col">curva</th>
              <th scope="col">ordem ajustada</th>
              <th scope="col" title="inclinação da reta que passa pelos pontos na escala logarítmica">expoente k</th>
              <th scope="col" title="quanto a ordem ajustada explica dos pontos, na escala logarítmica">R²</th>
              <th scope="col">n × 10 dá operações ×</th>
              <th scope="col">com n = 1 milhão</th>
            </tr>
          </thead>
          <tbody>
            {medidas.map((s) => {
              const k = expoente(s.medida.pontos);
              const r = r2(s.medida);
              const f = fatorDez(s.medida.pontos);
              const v = projecao(s.medida, PROJETAR);
              const t = v !== null && v > 0 ? tempoEstimado(s.medida, v) : null;
              return (
                <tr key={s.chave}>
                  <td>
                    <Nome s={s} />
                  </td>
                  <td>
                    <strong>{s.medida.ajuste?.notacao ?? 'sem ordem'}</strong>
                  </td>
                  <td>{k === null ? '' : decimal(k)}</td>
                  <td>{r === null ? '' : decimal(r, 3)}</td>
                  <td title={f ? `de n = ${milhar(f.de)} para n = ${milhar(f.ate)}` : undefined}>{f ? `${vezes(f.fator)}×` : ''}</td>
                  <td>
                    {v !== null && v > 0 ? grandeza(v) : ''}
                    {t !== null && <span className="bigo-tempo-estimado"> uns {duracao(t)}</span>}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {ladoALado && medidas.length > 1 && <LadoALado series={medidas} />}
      {medidas.length > 1 ? <Conclusoes series={medidas} /> : null}
      <p className="nota bigo-metodo" id="bigoMetodo">
        O expoente k é a inclinação da reta que passa pelos pontos na escala logarítmica (mínimos quadrados de log das operações contra log n, nos
        maiores tamanhos medidos). Perto de 0 indica O(1) ou O(log n), perto de 1 indica O(n), um pouco acima de 1 indica O(n log n) e perto de 2
        indica O(n²). O R² diz quanto a ordem ajustada explica dos pontos na mesma escala: 1 é encaixe perfeito. Quando n cresce 10 vezes, O(n) faz
        10 vezes mais operações, O(n²) faz 100 vezes mais e O(log n) quase não muda. O tempo estimado usa a velocidade do último tamanho medido.
      </p>
    </section>
  );
}
