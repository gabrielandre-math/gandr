// Aba Big O: quantas operações uma função faz para cada tamanho de entrada.
// A IDE gera as entradas (n de 10 a 100.000; aleatória, já ordenada e
// invertida para vetores de inteiros), conta comparações, atribuições e
// acessos de cada chamada e ajusta uma ordem aos pontos. Ao lado fica o
// palpite pela leitura dos laços; quando os dois discordam, a tela mostra os dois.
import { Fragment, useEffect, useMemo } from 'react';
import * as Select from '@radix-ui/react-select';
import { ChevronDown, Check, Gauge, ChartSpline, TriangleAlert } from 'lucide-react';
import { useEstado, type BigO, type CasoBigO, type FuncaoBigO, type MedidaBigO } from '../estado';
import * as c from '../controle';
import { Botao } from '../componentes/ui';
import { Vazio, LinkLinha } from './comum';
import { GraficoBigO } from './GraficoBigO';
import { AnaliseBigO, marcasDosCruzamentos, type SerieBigO } from './AnaliseBigO';
import { geradorDeExemplo } from './contasBigO';

/** Cor de cada caso no gráfico e nos títulos (variáveis do tema). */
const COR: Record<string, string> = {
  aleatoria: 'var(--c-num)',
  ordenada: 'var(--verde)',
  invertida: 'var(--c-txt)',
  n: 'var(--verde)',
  gerada: 'var(--verde)',
};

/** Cores das funções na comparação, na ordem em que aparecem no arquivo. */
const PALETA = ['var(--verde)', 'var(--c-num)', 'var(--c-txt)', 'var(--c-fun)', 'var(--c-lit)', 'var(--c-tip)'];

/** Os casos de vetor, na ordem em que aparecem para escolher na comparação. */
const CASOS_VETOR: CasoBigO[] = [
  { chave: 'aleatoria', rotulo: 'aleatória' },
  { chave: 'ordenada', rotulo: 'ordenada' },
  { chave: 'invertida', rotulo: 'invertida' },
];

/** O que cada caso é para o algoritmo, quando a entrada é um vetor. */
const PAPEL: Record<string, string> = {
  aleatoria: 'caso médio',
  ordenada: 'em geral o melhor caso',
  invertida: 'em geral o pior caso',
};

const milhar = (n: number) => Math.round(n).toLocaleString('pt-BR');

function ms(v: number) {
  if (v < 1) return `${v.toLocaleString('pt-BR', { maximumFractionDigits: 2 })} ms`;
  if (v < 1000) return `${v.toLocaleString('pt-BR', { maximumFractionDigits: 0 })} ms`;
  return `${(v / 1000).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} s`;
}

/** Posição de cada ordem, para saber se a medida ficou abaixo ou acima do palpite. */
const ORDENS = ['O(1)', 'O(log n)', 'O(n)', 'O(n log n)', 'O(n²)', 'O(n³)', 'O(2ⁿ)'];
const posicao = (notacao: string) => ORDENS.indexOf(notacao);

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
        <span className="bigo-rotulo-texto">Estimativa pelo código</span>{' '}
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
            Com a entrada {m.caso.rotulo}, a medição deu <strong>{m.ajuste!.notacao}</strong> e a estimativa pelo código é <strong>{f.palpite.notacao}</strong>.{' '}
            {abaixo
              ? 'A estimativa considera que todos os laços vão até o fim, e com esta entrada algum deles para antes.'
              : 'O número de operações cresceu mais do que a estimativa. Veja se a função usa recursão ou chama outras funções.'}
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
      <li>A ordem é uma estimativa feita com os pontos medidos. Contam como operações as comparações, as atribuições e os acessos a vetores e campos.</li>
      {f.biblioteca.length > 0 && (
        <li>
          As operações de {f.biblioteca.map((b, i) => (
            <span key={b}>{i > 0 && (i === f.biblioteca.length - 1 ? ' e ' : ', ')}<code>{b}</code></span>
          ))} são da biblioteca e não entram na conta.
        </li>
      )}
      <li>O tempo depende do computador e do navegador. A ordem é calculada só pelo número de operações.</li>
      {exponencial && <li>Funções O(2ⁿ) só são medidas com n pequeno, porque passam logo do limite.</li>}
      {orcamento && medidas.some((m) => m.parada?.tipo !== 'erro' && m.parada) && (
        <li>Cada medição tem um limite de {milhar(orcamento)} passos, então funções lentas param antes de n = 100.000.</li>
      )}
      {topo && <li>O código de fora das funções parou com erro ({topo}). As funções declaradas antes dele foram medidas mesmo assim.</li>}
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

function Modo({ modo }: { modo: BigO['modo'] }) {
  return (
    <div className="bigo-escalas bigo-modo" role="radiogroup" aria-label="O que medir">
      {(['uma', 'comparar'] as const).map((k) => (
        <button key={k} type="button" role="radio" aria-checked={modo === k} className={modo === k ? 'ativo' : ''} id={`bigoModo-${k}`} onClick={() => c.escolherModoBigO(k)}>
          {k === 'uma' ? 'Uma função' : 'Comparar funções'}
        </button>
      ))}
    </div>
  );
}

/** Uma amostra da cor da curva: um traço curto, como no gráfico. */
function Traco({ cor }: { cor: string }) {
  return (
    <svg className="bigo-traco" width="18" height="8" aria-hidden="true" style={{ color: cor }}>
      <line x1="1" y1="4" x2="17" y2="4" />
    </svg>
  );
}

/** As funções que o editor não sabe medir sozinho: o motivo de cada uma e um gerador de exemplo para a primeira. */
function ForaDaMedida({ funcoes }: { funcoes: FuncaoBigO[] }) {
  const fora = funcoes.filter((f) => !f.casos.length);
  if (!fora.length) return null;
  const exemplo = fora.find((f) => f.parametros.length > 0);
  return (
    <div className="bigo-sem-entrada bigo-fora" id="bigoForaDaMedida">
      <p>
        {fora.length > 1 ? 'Estas funções não entram' : 'Esta função não entra'} porque o editor só cria a entrada automaticamente quando ela é um vetor de inteiros ou um inteiro n. Para os outros casos, escreva uma função que cria a entrada.
      </p>
      <ul>
        {fora.map((f) => (
          <li key={f.nome}>
            <code>{f.nome}</code>: {f.motivo}.
          </li>
        ))}
      </ul>
      {exemplo && (
        <>
          <p>
            Para medir <code>{exemplo.nome}</code>, cole esta função no arquivo. A lista é atualizada automaticamente.
          </p>
          <pre>
            <code>{geradorDeExemplo(exemplo.nome, exemplo.parametros)}</code>
          </pre>
        </>
      )}
    </div>
  );
}

/** Várias funções medidas com a mesma entrada, no mesmo gráfico, com a análise lado a lado. */
function Comparar({ bigO, rodando }: { bigO: BigO; rodando: boolean }) {
  const cmp = bigO.comparar;
  const mediveis = bigO.funcoes.filter((f) => f.casos.length);
  const marcadas = mediveis.filter((f) => cmp.nomes.includes(f.nome));
  const cor = (nome: string) => PALETA[Math.max(0, cmp.nomes.indexOf(nome)) % PALETA.length];
  const comVetor = marcadas.some((f) => f.casos.some((k) => k.chave === 'aleatoria'));
  const outrasEntradas = marcadas.filter((f) => !f.casos.some((k) => k.chave === cmp.caso));
  const lotado = cmp.nomes.length >= c.MAXIMO_COMPARAR;

  // as medidas viram curvas: a chave de cada uma é o nome da função
  const medidas: MedidaBigO[] = [];
  const series: SerieBigO[] = [];
  for (const nome of cmp.nomes) {
    const m = cmp.medidas[nome];
    if (!m) continue;
    const comoCurva = { ...m, caso: { chave: nome, rotulo: nome } };
    medidas.push(comoCurva);
    series.push({ chave: nome, nome, cor: cor(nome), medida: comoCurva, codigo: true });
  }
  const cores = Object.fromEntries(cmp.nomes.map((n) => [n, cor(n)]));
  const casoUsado = CASOS_VETOR.find((k) => k.chave === cmp.caso);

  return (
    <div className="bigo-corpo" id="bigoComparar">
      <fieldset className="bigo-escolha" id="bigoEscolha">
        <legend>
          Funções <span>{cmp.nomes.length} de no máximo {c.MAXIMO_COMPARAR}</span>
        </legend>
        <ul>
          {bigO.funcoes.map((f) => {
            const marcada = cmp.nomes.includes(f.nome);
            const pode = f.casos.length > 0;
            return (
              <li key={f.nome} className={pode ? '' : 'bigo-escolha-fora'}>
                <label title={pode ? undefined : `Não dá para medir: ${f.motivo}`}>
                  <input
                    type="checkbox"
                    checked={marcada}
                    disabled={!pode || rodando || (!marcada && lotado)}
                    onChange={() => c.alternarComparacaoBigO(f.nome)}
                    data-funcao={f.nome}
                  />
                  {marcada ? <Traco cor={cor(f.nome)} /> : <span className="bigo-traco" />}
                  <code>{f.nome}</code>
                  <span className="bigo-escolha-palpite">{pode ? `estimativa ${f.palpite.notacao}` : 'não dá para medir'}</span>
                </label>
              </li>
            );
          })}
        </ul>
      </fieldset>

      <ForaDaMedida funcoes={bigO.funcoes} />

      {comVetor && (
        <div className="bigo-entrada-comum">
          <span className="bigo-rotulo-texto">Entrada dos vetores</span>
          <div className="bigo-escalas" role="radiogroup" aria-label="Entrada dos vetores">
            {CASOS_VETOR.map((k) => (
              <button key={k.chave} type="button" role="radio" aria-checked={cmp.caso === k.chave} className={cmp.caso === k.chave ? 'ativo' : ''} id={`bigoEntrada-${k.chave}`} disabled={rodando} onClick={() => c.escolherCasoComparacao(k.chave)}>
                {k.rotulo}
              </button>
            ))}
          </div>
          <span className="bigo-caso-papel">{PAPEL[cmp.caso]}</span>
        </div>
      )}
      {comVetor && outrasEntradas.length > 0 && (
        <p className="nota">
          {outrasEntradas.map((f, i) => (
            <span key={f.nome}>
              {i > 0 && (i === outrasEntradas.length - 1 ? ' e ' : ', ')}
              <code>{f.nome}</code>
            </span>
          ))}{' '}
          {outrasEntradas.length > 1 ? 'não usam' : 'não usa'} esta opção, porque {outrasEntradas.length > 1 ? 'têm' : 'tem'} outro tipo de entrada.
        </p>
      )}

      <div className="bigo-acao">
        <Botao variante="primario" tamanho="p" id="btCompararBigO" icone={<Gauge size={14} />} onClick={c.medirComparacao} disabled={rodando || marcadas.length < 1}>
          {cmp.medindo ? 'Medindo...' : marcadas.length > 1 ? `Medir e comparar ${marcadas.length}` : 'Medir'}
        </Botao>
        {cmp.medindo && <span className="bigo-medindo">medindo <code>{cmp.medindo}</code></span>}
      </div>

      {cmp.erro && (
        <p className="bigo-erro" role="alert"><TriangleAlert size={14} /> {cmp.erro}</p>
      )}
      {cmp.desatualizado && <p className="nota" id="bigoCompararDesatualizado">O código mudou depois desta comparação. Clique em Medir de novo para ver a versão atual.</p>}

      {medidas.length > 0 ? (
        <>
          <GraficoBigO
            medidas={medidas}
            ordem={cmp.nomes}
            cores={cores}
            chave={`comparar:${Object.keys(cmp.casos).join(',')}:${cmp.caso}`}
            marcas={marcasDosCruzamentos(series)}
          />
          <p className="nota bigo-escala">
            Cada curva é uma função{casoUsado && comVetor ? `, com vetores na ordem ${casoUsado.rotulo}` : ''}. Os pontos são os valores medidos, a linha grossa é a ordem estimada e as linhas finas servem de comparação. Na escala logarítmica, quanto mais inclinada a curva, mais rápido ela cresce. Quando duas curvas se cruzam, a função que fazia menos operações passa a fazer mais.
          </p>
          <AnaliseBigO series={series} ladoALado />
        </>
      ) : (
        !cmp.medindo && (
          <p className="nota" id="bigoCompararVazio">
            Marque as funções e clique em Medir. Todas rodam com a mesma entrada, com n de 10 a 100.000, e o gráfico mostra qual cresce mais rápido.
          </p>
        )
      )}
    </div>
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
            Escreva uma função que receba um vetor de inteiros ou um inteiro n. O editor roda a função com n de 10 a 100.000, conta as operações e calcula o Big O.
          </p>
        </Vazio>
      </div>
    );
  }

  const ordem = f ? f.casos.map((k) => k.chave) : [];
  if (bigO.modo === 'comparar') {
    return (
      <div className="painel-bigo">
        <div className="cabeca-painel">
          <Modo modo={bigO.modo} />
        </div>
        <Comparar bigO={bigO} rodando={rodando} />
      </div>
    );
  }
  const series: SerieBigO[] = medidas.map((m) => ({ chave: m.caso.chave, nome: m.caso.rotulo, prefixo: 'a entrada ', cor: COR[m.caso.chave] || 'var(--verde)', medida: m }));
  return (
    <div className="painel-bigo">
      <div className="cabeca-painel">
        <Modo modo={bigO.modo} />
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
              {f.parametros.length > 0 && (
                <>
                  <p>Cole no arquivo uma função que cria a entrada de tamanho n, como esta. Depois disso, a função pode ser medida.</p>
                  <pre>
                    <code>{geradorDeExemplo(f.nome, f.parametros)}</code>
                  </pre>
                </>
              )}
            </div>
          )}

          <Palpite f={f} medidas={medidas} />

          {bigO.erro && daEscolha && (
            <p className="bigo-erro" role="alert"><TriangleAlert size={14} /> {bigO.erro}</p>
          )}
          {daEscolha && bigO.desatualizado && <p className="nota" id="bigoDesatualizado">O código mudou depois desta medida. Clique em Medir de novo para ver a versão atual.</p>}

          {daEscolha && (medidas.length > 0 || bigO.medindo) && (
            <>
              <GraficoBigO medidas={medidas} ordem={ordem} cores={COR} chave={f.nome} marcas={marcasDosCruzamentos(series)} />
              <p className="nota bigo-escala">
                Os pontos são os valores medidos e a linha grossa é a ordem estimada. As linhas finas, O(1), O(log n), O(n), O(n log n) e O(n²), servem de comparação. Na escala logarítmica, quanto mais inclinada a curva, mais rápido ela cresce.
              </p>
              <div className={`bigo-casos casos-${f.casos.length}`} id="bigoCasos">
                {f.casos.map((k) => (
                  <Caso key={k.chave} chave={k.chave} rotulo={k.rotulo} medida={bigO.medidas[k.chave]} medindo={bigO.medindo === k.chave} />
                ))}
              </div>
              <Tabela casos={f.casos} medidas={daEscolha ? bigO.medidas : {}} />
              {!bigO.medindo && <AnaliseBigO series={series} ladoALado={false} />}
              {medidas[0] && <PorFuncao medida={medidas[0]} />}
              <Notas f={f} medidas={medidas} />
            </>
          )}
        </div>
      )}
    </div>
  );
}
