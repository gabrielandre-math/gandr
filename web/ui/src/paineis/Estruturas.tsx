// As estruturas de um passo (vetor, matriz, pilha, lista, árvore, grafo...),
// cada uma com o nome que tem no programa, o desenho do passo e, ao lado do
// nome, o que a linha que acabou de rodar fez nela, em palavras. A Memória e o
// Teste de mesa usam.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { CenaAnimada } from './CenaAnimada';
import { partesDaColecao } from './Colecoes';
import { Grade, descricao } from './Grade';
import { DE_NOS, fraseDaCena } from './frasesDaCena';
import { fraseDeRede } from './frasesDeRede';
import { DE_CARTOES } from './frasesDosCartoes';
import { mudancasDaCena } from './mudancasDaCena';
import { fraseDoPasso, type DesenhoDeGrade, type Montao } from './usosDaGrade';

/** `v e notas`: os nomes que dão na mesma estrutura. */
function Nome({ nomes, titulo }: { nomes?: string[]; titulo: string }) {
  if (!nomes?.length) return <strong className="estrutura-nome">{titulo}</strong>;
  return (
    <strong className="estrutura-nome" title={nomes.length > 1 ? 'Nomes diferentes da mesma estrutura' : undefined}>
      {nomes.join(' e ')}
    </strong>
  );
}

/** A matriz de adjacência e a lista de arestas falam do grafo quando o passo olhou uma ligação dele. */
const fraseDaRede = (d: any, antes: any | null) => (d.rede && antes?.rede ? fraseDeRede(d.rede, antes.rede, false, true) : '');
const vistaComoGrafo = (d: any) => (d.rede ? `, ${d.forma === 'matriz' ? 'vista' : 'visto'} como grafo: ${d.rede.porque}` : '');

/** As casas de um grafo guardado em matriz ou em vetor de arestas, com o grafo ao lado. */
function ComRede({ d, antes, children }: { d: any; antes: any | null; children: ReactNode }) {
  if (!d.rede) return <>{children}</>;
  return (
    <div className="grade-com-rede">
      {children}
      <div className="estrutura-imagem">
        <CenaAnimada cena={d.rede.cena || {}} antes={antes?.rede?.cena} deNos ligasNovas titulo={`${d.nomes?.[0] || d.forma} como grafo: ${d.rede.texto || ''}`} />
      </div>
    </div>
  );
}

function EstruturaDeGrade({ d, antes, montao, montaoAntes, comparou, passo }: { d: DesenhoDeGrade; antes: any | null; montao: Montao; montaoAntes: Montao | null; comparou: boolean; passo: number }) {
  const frase = fraseDaRede(d, antes) || fraseDoPasso(d, montao, montaoAntes, comparou);
  return (
    <figure className="estrutura" data-desenho={d.id} data-forma={d.forma}>
      <figcaption>
        <Nome nomes={d.nomes} titulo={d.forma} />
        <span className="estrutura-forma">{descricao(d, montao) + vistaComoGrafo(d)}</span>
        {frase && <span className="estrutura-passo">{frase}</span>}
      </figcaption>
      <ComRede d={d} antes={antes}>
        <Grade d={d} montao={montao} antes={montaoAntes} passo={passo} />
      </ComRede>
    </figure>
  );
}

/** O que a página desenha sem ser grade: tabela de objetos, texto letra por letra, valores da biblioteca. */
function EstruturaDeColecao({ d, antes, montao, montaoAntes, comparou, passo }: { d: any; antes: any | null; montao: Montao; montaoAntes: Montao | null; comparou: boolean; passo: number }) {
  const partes = partesDaColecao(d, montao, montaoAntes, antes, comparou, passo);
  if (!partes) return null;
  const frase = fraseDaRede(d, antes) || partes.frase;
  return (
    <figure className="estrutura" data-desenho={d.id} data-forma={d.forma}>
      <figcaption>
        <Nome nomes={d.nomes} titulo={d.forma} />
        <span className="estrutura-forma">{partes.descricao + vistaComoGrafo(d)}</span>
        {frase && <span className="estrutura-passo">{frase}</span>}
      </figcaption>
      <ComRede d={d} antes={antes}>{partes.corpo}</ComRede>
    </figure>
  );
}

/** O nome de cada forma, como o aluno fala. */
const FORMAS: Record<string, string> = { lista_dupla: 'lista dupla', fila_circular: 'fila circular', tabela_hash: 'tabela hash', 'união_busca': 'união e busca', floresta: 'floresta' };

function EstruturaDeCena({ d, antes, criada, p, ant }: { d: any; antes: any | null; criada: boolean; p: any; ant: any | null }) {
  const [texto, setTexto] = useState(false);
  const frase = fraseDaCena(d, antes, !!p.comparou, criada, p, ant);
  const forma = FORMAS[d.forma] || d.forma || 'estrutura';
  const classe = String(d.titulo || '').replace(/ #\d+$/, '');
  const area = usePecaVisivel(d);
  return (
    <figure className="estrutura" data-desenho={d.id} data-forma={d.forma} title="Clique duas vezes para ver em texto" onDoubleClick={() => setTexto(!texto)}>
      <figcaption>
        <Nome nomes={d.nomes} titulo={classe || forma} />
        <span className="estrutura-forma" title={d.inferida ? 'Este desenho foi escolhido automaticamente. Para usar outro, marque a classe com @visualizar.' : undefined}>
          {d.nomes?.length && classe && semAcento(classe) !== semAcento(forma) ? `${classe}${classe.startsWith(`${forma} `) ? '' : ', '}` : ''}
          {[classe.startsWith(`${forma} `) ? '' : forma, d.porque].filter(Boolean).join(', ').replace(/`/g, '')}
        </span>
        {(d.campos || []).slice(0, 4).map(([nome, valor]: [string, string]) => (
          <span key={nome} className="estrutura-campos">{`${nome} = ${valor}`}</span>
        ))}
        {frase && <span className="estrutura-passo">{frase}</span>}
      </figcaption>
      {texto ? (
        <pre className="estrutura-texto">{d.texto || ''}</pre>
      ) : (
        <div className="estrutura-imagem" ref={area}>
          <CenaAnimada cena={d.cena || {}} antes={antes?.cena} deNos={DE_NOS.has(d.forma) || DE_CARTOES.has(d.forma)} entrou={quemEntrou(d, antes)} ligasNovas={d.forma === 'grafo'} titulo={`${d.titulo}: ${d.texto || ''}`} />
        </div>
      )}
    </figure>
  );
}

const semAcento = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

/** O nó que já existia solto e que a linha ligou à estrutura. */
function quemEntrou(d: any, antes: any | null): string | undefined {
  const [agora, eram]: [string[], string[]] = [d.ordem || [], antes?.ordem || []];
  if (!eram.length) return undefined;
  const novos = agora.filter((k) => !eram.includes(k));
  return novos.length === 1 && (d.cena?.pecas || []).some((p: any) => p.tipo === 'linha' && p.uso === 'escrita' && String(p.chave).endsWith(`>${novos[0]}`)) ? novos[0] : undefined;
}

/** O centro da peça, da esquerda para a direita; as linhas e os textos não contam. */
function meioDaPeca(p: any): number | null {
  const x = p.tipo === 'circulo' ? p.cx : p.tipo === 'caixa' ? p.x + p.largura / 2 : NaN;
  return Number.isFinite(x) ? x : null;
}

/** Um desenho mais largo que o painel rola até a peça que o passo usou. */
function usePecaVisivel(d: any) {
  const area = useRef<HTMLDivElement>(null);
  const destino = useRef({ left: 0, ate: 0 });
  // de que lado o desenho continua: ali a borda esmaece
  useEffect(() => {
    const el = area.current;
    if (!el) return;
    const medir = () => {
      const lados = [el.scrollLeft > 2 && 'antes', el.scrollLeft + el.clientWidth < el.scrollWidth - 12 && 'depois'].filter(Boolean).join(' ');
      if (lados) el.dataset.sobra = lados;
      else delete el.dataset.sobra;
    };
    medir();
    el.addEventListener('scroll', medir, { passive: true });
    const olho = new ResizeObserver(medir);
    olho.observe(el);
    return () => {
      el.removeEventListener('scroll', medir);
      olho.disconnect();
    };
  }, [d]);
  useEffect(() => {
    const el = area.current;
    if (!el || el.scrollWidth <= el.clientWidth) return;
    const pecas: any[] = (d.cena?.pecas || []).filter((x: any) => meioDaPeca(x) !== null);
    const nomeadas = new Set((d.apontam || []).slice(-1).map((x: [string, string]) => x[1]));
    const p = pecas.find((x) => x.uso === 'escrita') || pecas.find((x) => x.uso === 'lida') || pecas.find((x) => nomeadas.has(x.chave));
    if (!p) return;
    const meio = meioDaPeca(p)!;
    // andando depressa, a rolagem do passo anterior ainda está no caminho: vale o lugar para onde ela vai
    const agora = performance.now() < destino.current.ate ? destino.current.left : el.scrollLeft;
    if (meio - 60 >= agora && meio + 60 <= agora + el.clientWidth) return;
    const novo = Math.max(0, Math.min(meio - el.clientWidth / 2, el.scrollWidth - el.clientWidth));
    destino.current = { left: novo, ate: performance.now() + 600 };
    el.scrollTo({ left: novo, behavior: 'smooth' });
  }, [d]);
  return area;
}

/** O que cada cor diz, só com as que aparecem neste passo. */
function Legenda({ desenhos, antes }: { desenhos: any[]; antes: Map<number, any> }) {
  const tem = (qual: 'lidas' | 'escritas' | 'passadas') => desenhos.some((d) => d.marcas?.[qual]?.length || (qual === 'lidas' && d.marcas?.linhas?.length) || d.tabela?.celulas?.some((c: [number, number, boolean]) => c[2] === (qual === 'escritas') && qual !== 'passadas') || d.cena?.pecas?.some((p: any) => p.uso === qual.slice(0, -1)));
  // a pilha e a fila da biblioteca não têm usos: o que entrou ou mudou sai da comparação com o passo anterior
  const entrou = desenhos.some((d) => {
    const velho = antes.get(d.id);
    if (!velho?.cena || !d.cena || velho.texto === d.texto) return false;
    const m = mudancasDaCena(d.cena, velho.cena, DE_NOS.has(d.forma) || DE_CARTOES.has(d.forma));
    return m.novas.size + m.mudaram.size > 0;
  });
  const itens = [
    tem('lidas') && ['lida', 'em uso agora'],
    (tem('escritas') || entrou) && ['escrita', 'mudou agora'],
    tem('passadas') && ['passada', 'já usada'],
  ].filter(Boolean) as [string, string][];
  if (!itens.length) return null;
  return (
    <span className="legenda-usos">
      {itens.map(([classe, nome]) => (
        <span key={classe}>
          <i className={`casa ${classe}`} aria-hidden /> {nome}
        </span>
      ))}
    </span>
  );
}

/** As estruturas do passo `p`, comparadas com o passo anterior `ant` (nulo no primeiro). */
export function Estruturas({ p, ant, id, titulo = 'Estruturas' }: { p: any; ant: any | null; id: string; titulo?: string }) {
  const [abertas, setAbertas] = useState(false);
  const todos: any[] = Array.isArray(p?.desenhos) ? p.desenhos : [];
  if (!todos.length) return null;
  const montao = p.montao || {};
  const antes = new Map<number, any>((ant && Array.isArray(ant.desenhos) ? ant.desenhos : []).map((d: any) => [d.id, d]));
  const daqui = todos.filter((d) => !d.espera);
  const esperam = todos.filter((d) => d.espera);
  const desenhar = (d: any) => {
    if (d.tabela || d.letras || d.nativo) return <EstruturaDeColecao key={d.id} d={d} antes={antes.get(d.id) ?? null} montao={montao} montaoAntes={ant?.montao ?? null} comparou={!!p.comparou} passo={p.passo ?? 0} />;
    if (d.grade) return <EstruturaDeGrade key={d.id} d={d} antes={antes.get(d.id) ?? null} montao={montao} montaoAntes={ant?.montao ?? null} comparou={!!p.comparou} passo={p.passo ?? 0} />;
    const velho = antes.get(d.id) ?? null;
    return <EstruturaDeCena key={d.id} d={d} antes={velho} criada={!!ant && !velho} p={p} ant={ant} />;
  };
  return (
    <div className="coluna-estruturas" id={id}>
      <h3>
        {titulo}
        <Legenda desenhos={abertas ? todos : daqui} antes={antes} />
      </h3>
      {daqui.map(desenhar)}
      {esperam.length > 0 && (
        <button type="button" className="estruturas-esperam" aria-expanded={abertas} onClick={() => setAbertas(!abertas)}>
          {abertas ? 'Esconder' : 'Mostrar'} {esperam.length === 1 ? 'a estrutura' : `as ${esperam.length} estruturas`} das chamadas em espera
        </button>
      )}
      {abertas && esperam.map(desenhar)}
    </div>
  );
}
