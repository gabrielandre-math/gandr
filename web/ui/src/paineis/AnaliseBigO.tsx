// A análise abaixo do gráfico do Big O. Primeiro o resumo, em poucas frases
// curtas: qual cresce mais rápido, a partir de que n uma passa a outra e a
// distância entre elas com n = 1 milhão. Depois a tabela com a ordem de cada
// curva. As operações por n e as contas (expoente, R²) ficam em blocos que o
// aluno abre quando quiser.
import { Fragment, type ReactNode } from 'react';
import type { MedidaBigO } from '../estado';
import {
  ORDENS,
  arredondar,
  cruzamentos,
  duracao,
  duracaoPorExtenso,
  expoente,
  fatorDez,
  grandeza,
  operacoesRedondas,
  projecao,
  r2,
  redondo,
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
/** Quantas vezes, redondo para uma frase: 31 vira 30, 2.600 vira 3 mil. */
const vezesRedondo = (v: number) => (v < 10 ? v.toLocaleString('pt-BR', { maximumSignificantDigits: 2 }) : redondo(Number(v.toPrecision(1))));

/** Posição da ordem ajustada na lista, da que cresce mais devagar para a mais rápida. */
const posicao = (s: SerieBigO) => {
  const i = s.medida.ajuste ? ORDENS.indexOf(s.medida.ajuste.notacao) : -1;
  return i < 0 ? 2.5 : i;
};

/** Ordena da curva que cresce mais devagar para a mais rápida: pela ordem ajustada e, no empate, por quantas operações faria com n grande. */
function compararCrescimento(a: SerieBigO, b: SerieBigO) {
  if (posicao(a) !== posicao(b)) return posicao(a) - posicao(b);
  const fim = (s: SerieBigO) => projecao(s.medida, PROJETAR) ?? s.medida.pontos[s.medida.pontos.length - 1]?.operacoes ?? 0;
  return fim(a) - fim(b);
}

/** O nome com o traço da cor: a legenda, nas tabelas. */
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

/** O nome dentro de uma frase: só a cor, sem o traço, com o prefixo antes. */
function Ref({ s }: { s: SerieBigO }) {
  return (
    <>
      {s.prefixo}
      <strong className={s.codigo ? 'bigo-nome bigo-nome-codigo' : 'bigo-nome'} style={{ color: s.cor }}>
        {s.nome}
      </strong>
    </>
  );
}

/** Os cruzamentos de todos os pares, para marcar no gráfico e contar no resumo. */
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

/** O maior n que as duas mediram e a razão entre as operações delas nele. */
function distancia(a: SerieBigO, b: SerieBigO) {
  const comuns = a.medida.pontos.filter((p) => b.medida.pontos.some((q) => q.n === p.n && q.operacoes > 0));
  const u = comuns[comuns.length - 1];
  const q = u && b.medida.pontos.find((x) => x.n === u.n);
  return u && q ? { n: u.n, razao: u.operacoes / q.operacoes } : null;
}

/** O resumo: poucas frases curtas, a conclusão principal primeiro. */
function Resumo({ series }: { series: SerieBigO[] }) {
  const casos = series.some((s) => s.prefixo);
  const porChave = new Map(series.map((s) => [s.chave, s]));
  const ranking = [...series].sort(compararCrescimento);
  const devagar = ranking[0];
  const rapido = ranking[ranking.length - 1];
  const linhas: ReactNode[] = [];

  // 1. quem cresce mais rápido e quem cresce mais devagar
  if (posicao(devagar) !== posicao(rapido)) {
    linhas.push(
      casos ? (
        <li key="ordem">
          O pior caso é <Ref s={rapido} />, que cresce como {rapido.medida.ajuste?.notacao}. O melhor é <Ref s={devagar} />, que cresce como{' '}
          {devagar.medida.ajuste?.notacao}.
        </li>
      ) : (
        <li key="ordem">
          A que cresce mais rápido é <Ref s={rapido} />, como {rapido.medida.ajuste?.notacao}. A que cresce mais devagar é <Ref s={devagar} />, como{' '}
          {devagar.medida.ajuste?.notacao}.
        </li>
      ),
    );
  } else {
    const d = distancia(rapido, devagar);
    const quantas = series.length === 2 ? 'As duas' : series.length === 3 ? 'As três' : 'Todas';
    linhas.push(
      <li key="ordem">
        {quantas} crescem do mesmo jeito, como {devagar.medida.ajuste?.notacao ?? 'a mesma ordem'}.
        {d && d.razao > 1.05 ? (
          <>
            {' '}
            Muda só a quantidade: com n = {milhar(d.n)}, <Ref s={rapido} /> faz {vezesRedondo(d.razao)} vezes mais operações que <Ref s={devagar} />.
          </>
        ) : (
          ' Fazem quase o mesmo número de operações.'
        )}
      </li>,
    );
  }

  // 2. onde uma passa a outra: a partir de que n vale trocar
  for (const c of todosCruzamentos(series).slice(0, 2)) {
    const antes = porChave.get(c.antes)!;
    const depois = porChave.get(c.depois)!;
    const d = distancia(antes, depois);
    linhas.push(
      <li key={`c${c.antes}${c.depois}${c.n}`}>
        Com n até uns {milhar(arredondar(c.n))}, <Ref s={antes} /> faz menos operações que <Ref s={depois} />. Acima disso, <Ref s={depois} /> ganha
        {d && d.razao > 1.5 ? `: com n = ${milhar(d.n)}, faz ${vezesRedondo(d.razao)} vezes menos.` : '.'}
      </li>,
    );
  }

  // 3. a distância concreta entre a mais rápida e a mais lenta, com n = 1 milhão
  const vr = projecao(rapido.medida, PROJETAR);
  const vd = projecao(devagar.medida, PROJETAR);
  if (rapido !== devagar && vr !== null && vd !== null && vr > 0 && vd > 0 && vr / vd > 1.5) {
    const tr = tempoEstimado(rapido.medida, vr);
    const td = tempoEstimado(devagar.medida, vd);
    linhas.push(
      tr !== null && td !== null && tr >= 1000 ? (
        <li key="milhao">
          Com n = 1 milhão, <Ref s={rapido} /> levaria cerca de {duracaoPorExtenso(tr)} nesta máquina, e <Ref s={devagar} />, {duracaoPorExtenso(td)}.
        </li>
      ) : (
        <li key="milhao">
          Com n = 1 milhão, <Ref s={rapido} /> faria cerca de {operacoesRedondas(vr)}, e <Ref s={devagar} />, cerca de {redondo(vd)}.
        </li>
      ),
    );
  }

  // 4. medidas que pararam cedo, juntas quando pararam no mesmo n: o resto vem da curva
  const pararam = new Map<number, SerieBigO[]>();
  for (const s of series) {
    const u = s.medida.pontos[s.medida.pontos.length - 1];
    if (!u || !s.medida.parada || s.medida.parada.tipo === 'erro') continue;
    pararam.set(u.n, [...(pararam.get(u.n) ?? []), s]);
  }
  for (const [n, lista] of pararam) {
    const varias = lista.length > 1;
    const nomes = lista.map((s, i) => (
      <Fragment key={s.chave}>
        {i > 0 && (i === lista.length - 1 ? ' e ' : ', ')}
        <Ref s={varias ? { ...s, prefixo: undefined } : s} />
      </Fragment>
    ));
    linhas.push(
      <li key={`p${n}`}>
        {varias ? 'As medidas ' : 'A medida '}
        {casos ? (varias ? 'com as entradas ' : 'com ') : 'de '}
        {nomes} {varias ? 'pararam' : 'parou'} em n = {milhar(n)} para não demorar. Daí para cima, os números são estimados pela curva.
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

/** Como as contas são feitas, com o expoente e o R² de cada curva. Fechado até o aluno abrir. */
function Metodo({ series }: { series: SerieBigO[] }) {
  return (
    <details className="bigo-detalhes" id="bigoMetodo">
      <summary>Como isso é calculado</summary>
      <div className="bigo-detalhes-corpo">
        <p>
          Para cada n, a função roda de verdade e o editor conta as operações: comparações, atribuições, acessos ao vetor e chamadas. Depois ele procura
          a ordem que melhor explica esses números.
        </p>
        <p>
          <strong>Expoente k.</strong> Na escala logarítmica do gráfico, cada curva vira quase uma reta, e k é a inclinação dela. Perto de 0 é O(1) ou
          O(log n), perto de 1 é O(n), um pouco acima de 1 é O(n log n) e perto de 2 é O(n²).
        </p>
        <p>
          <strong>R².</strong> Vai de 0 a 1 e diz o quanto a ordem escolhida encaixa nos pontos medidos. Perto de 1, encaixa bem.
        </p>
        <p>
          <strong>n 10 vezes maior.</strong> Compara duas medidas: em O(n) as operações crescem 10 vezes, em O(n²) crescem 100 vezes e em O(log n)
          quase não mudam. O tempo nesta máquina usa a velocidade da última medida, então é uma estimativa.
        </p>
        <div className="bigo-rolagem">
          <table className="bigo-tabela bigo-ajustes-tecnico">
            <thead>
              <tr>
                <th scope="col">{series.some((s) => s.prefixo) ? 'entrada' : 'função'}</th>
                <th scope="col">expoente k</th>
                <th scope="col">R²</th>
              </tr>
            </thead>
            <tbody>
              {series.map((s) => {
                const k = expoente(s.medida.pontos);
                const r = r2(s.medida);
                return (
                  <tr key={s.chave}>
                    <td>
                      <Nome s={s} />
                    </td>
                    <td>{k === null ? '' : decimal(k)}</td>
                    <td>{r === null ? '' : decimal(r, 3)}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </details>
  );
}

export function AnaliseBigO({ series, ladoALado }: { series: SerieBigO[]; ladoALado: boolean }) {
  const medidas = series.filter((s) => s.medida.pontos.length > 0);
  if (!medidas.length) return null;
  const casos = medidas.some((s) => s.prefixo);
  return (
    <section className="bigo-analise" id="bigoAnalise">
      {medidas.length > 1 && (
        <>
          <h3>O que dá para concluir</h3>
          <Resumo series={medidas} />
        </>
      )}
      <h3>Como cada uma cresce</h3>
      <div className="bigo-rolagem">
        <table className="bigo-tabela bigo-ajustes" id="bigoAjustes">
          <thead>
            <tr>
              <th scope="col">{casos ? 'entrada' : 'função'}</th>
              <th scope="col">ordem</th>
              <th scope="col">com n 10 vezes maior, as operações</th>
              <th scope="col">com n = 1 milhão</th>
            </tr>
          </thead>
          <tbody>
            {medidas.map((s) => {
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
                  <td title={f ? `de n = ${milhar(f.de)} para n = ${milhar(f.ate)}` : undefined}>
                    {f ? (f.fator < 1.5 ? 'quase não mudam' : `crescem ${vezes(f.fator)} vezes`) : ''}
                  </td>
                  <td>
                    {v !== null && v > 0 ? operacoesRedondas(v) : ''}
                    {t !== null && <span className="bigo-tempo-estimado">uns {duracao(t)}</span>}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {ladoALado && medidas.length > 1 && (
        <details className="bigo-detalhes" id="bigoNumeros">
          <summary>Operações medidas em cada n</summary>
          <div className="bigo-detalhes-corpo">
            <LadoALado series={medidas} />
          </div>
        </details>
      )}
      <Metodo series={medidas} />
    </section>
  );
}
