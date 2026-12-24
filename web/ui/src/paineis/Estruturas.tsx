// As estruturas de um passo (vetor, matriz, pilha, lista, árvore, grafo...),
// cada uma com o nome que tem no programa, o desenho do passo e, ao lado do
// nome, o que a linha que acabou de rodar fez nela, em palavras. A Memória e o
// Teste de mesa usam.
import { useState } from 'react';
import { motion } from 'motion/react';
import { CenaAnimada } from './CenaAnimada';
import { Grade, descricao } from './Grade';
import { mudancasDaCena } from './mudancasDaCena';
import { fraseDoPasso, type DesenhoDeGrade, type Montao } from './usosDaGrade';

type Estado = '' | 'mudou' | 'nova';

/** `v e notas`: os nomes que dão na mesma estrutura. */
function Nome({ nomes, titulo }: { nomes?: string[]; titulo: string }) {
  if (!nomes?.length) return <strong className="estrutura-nome">{titulo}</strong>;
  return (
    <strong className="estrutura-nome" title={nomes.length > 1 ? 'Nomes diferentes da mesma estrutura' : undefined}>
      {nomes.join(' e ')}
    </strong>
  );
}

function EstruturaDeGrade({ d, montao, montaoAntes, comparou, passo }: { d: DesenhoDeGrade; montao: Montao; montaoAntes: Montao | null; comparou: boolean; passo: number }) {
  const frase = fraseDoPasso(d, montao, montaoAntes, comparou);
  return (
    <figure className="estrutura" data-desenho={d.id} data-forma={d.forma}>
      <figcaption>
        <Nome nomes={d.nomes} titulo={d.forma} />
        <span className="estrutura-forma">{descricao(d, montao)}</span>
        {frase && <span className="estrutura-passo">{frase}</span>}
      </figcaption>
      <Grade d={d} montao={montao} passo={passo} />
    </figure>
  );
}

function EstruturaDeCena({ d, antes, estado }: { d: any; antes: any | null; estado: Estado }) {
  const [texto, setTexto] = useState(false);
  const resumo = estado === 'nova' ? 'Criada neste passo.' : estado === 'mudou' ? mudancasDaCena(d.cena, antes?.cena).resumo || 'Mudou neste passo.' : '';
  return (
    <motion.figure layout="position" className={`estrutura ${estado}`} data-desenho={d.id} data-forma={d.forma} title="Clique para ver em texto" onClick={() => setTexto(!texto)}>
      <figcaption>
        <Nome nomes={d.nomes} titulo={d.titulo || d.forma || 'estrutura'} />
        {d.nomes?.length > 0 && <span className="estrutura-forma">{d.titulo}</span>}
        {d.inferida && (
          <span className="estrutura-inferida" title={`Desenhada como ${d.forma} pelos nomes dos campos. Para escolher outra forma, marque a classe com @visualizar.`}>
            {d.forma}, pelos nomes dos campos
          </span>
        )}
        {resumo && <span className="estrutura-passo">{resumo}</span>}
      </figcaption>
      {texto ? (
        <pre className="estrutura-texto">{d.texto || ''}</pre>
      ) : (
        <div className="estrutura-imagem">
          <CenaAnimada cena={d.cena || {}} antes={estado === 'mudou' ? antes?.cena : null} titulo={`${d.titulo}: ${d.texto || ''}`} />
        </div>
      )}
    </motion.figure>
  );
}

/** O que cada cor diz, só com as que aparecem neste passo. */
function Legenda({ desenhos }: { desenhos: any[] }) {
  const tem = (qual: 'lidas' | 'escritas' | 'passadas') => desenhos.some((d) => d.marcas?.[qual]?.length || (qual === 'lidas' && d.marcas?.linhas?.length));
  const itens = [
    tem('lidas') && ['lida', 'em uso agora'],
    tem('escritas') && ['escrita', 'mudou agora'],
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
    if (d.grade) return <EstruturaDeGrade key={d.id} d={d} montao={montao} montaoAntes={ant?.montao ?? null} comparou={!!p.comparou} passo={p.passo ?? 0} />;
    const velho = antes.get(d.id) ?? null;
    const estado: Estado = !ant ? '' : !velho ? 'nova' : velho.texto !== d.texto ? 'mudou' : '';
    return <EstruturaDeCena key={d.id} d={d} antes={velho} estado={estado} />;
  };
  return (
    <div className="coluna-estruturas" id={id}>
      <h3>
        {titulo}
        <Legenda desenhos={todos} />
      </h3>
      {daqui.map(desenhar)}
      {esperam.length > 0 && (
        <button type="button" className="estruturas-esperam" aria-expanded={abertas} onClick={() => setAbertas(!abertas)}>
          {abertas ? 'Esconder' : 'Mostrar'} {esperam.length === 1 ? 'a estrutura' : `as ${esperam.length} estruturas`} das chamadas que esperam
        </button>
      )}
      {abertas && esperam.map(desenhar)}
    </div>
  );
}
