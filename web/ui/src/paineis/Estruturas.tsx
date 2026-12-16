// As estruturas de um passo (pilha, fila, vetor, árvore, grafo...), cada uma
// com o desenho do passo e, embaixo do nome, o que mudou desde o passo
// anterior em palavras. No desenho, o valor que entrou fica verde e o que
// mudou de valor ou de lugar fica marcado. A Memória e o Teste de mesa usam.
import { useState } from 'react';
import { motion } from 'motion/react';
import { CenaAnimada } from './CenaAnimada';
import { mudancasDaCena } from './mudancasDaCena';

type Estado = '' | 'mudou' | 'nova';

function Estrutura({ d, antes, estado }: { d: any; antes: any | null; estado: Estado }) {
  const [texto, setTexto] = useState(false);
  const resumo = estado === 'nova' ? 'Criada neste passo.' : estado === 'mudou' ? mudancasDaCena(d.cena, antes?.cena).resumo || 'Mudou neste passo.' : '';
  return (
    <motion.figure layout className={`estrutura ${estado}`} data-desenho={d.id} title="Clique para ver em texto" onClick={() => setTexto(!texto)} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }}>
      <figcaption className="cabecalho">
        {d.titulo || d.forma || 'estrutura'}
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

/** As estruturas do passo `p`, comparadas com o passo anterior `ant` (nulo no primeiro). */
export function Estruturas({ p, ant, id, titulo = 'Estruturas' }: { p: any; ant: any | null; id: string; titulo?: string }) {
  const desenhos: any[] = Array.isArray(p?.desenhos) ? p.desenhos : [];
  if (!desenhos.length) return null;
  const antes = new Map<string, any>((ant && Array.isArray(ant.desenhos) ? ant.desenhos : []).map((d: any) => [d.id, d]));
  return (
    <div className="coluna-estruturas" id={id}>
      <h3>{titulo}</h3>
      {desenhos.map((d) => {
        const velho = antes.get(d.id) ?? null;
        const estado: Estado = !ant ? '' : !velho ? 'nova' : velho.texto !== d.texto ? 'mudou' : '';
        return <Estrutura key={d.id} d={d} antes={velho} estado={estado} />;
      })}
    </div>
  );
}
