import { motion, AnimatePresence, LayoutGroup } from 'motion/react';
import { useEstado, ABAS, type Aba } from '../estado';
import * as c from '../controle';
import { Saida } from './Saida';
import { Problemas } from './Problemas';
import { Memoria } from './Memoria';
import { Fluxo } from './Fluxo';
import { Mesa } from './Mesa';
import { Complexidade } from './Complexidade';
import { Diagramas } from './Diagramas';
import { Terminal } from './Terminal';
import { Testes } from './Testes';
import { Exercicio } from './Exercicio';
import { Protecao } from './comum';

const ROTULOS: Record<Aba, string> = {
  Saida: 'Saída',
  Problemas: 'Problemas',
  Memoria: 'Memória',
  Fluxo: 'Fluxo',
  Mesa: 'Teste de mesa',
  Complexidade: 'Big O',
  Diagramas: 'Diagramas',
  Terminal: 'Terminal',
  Testes: 'Testes',
  Exercicio: 'Exercício',
};

const CONTEUDO: Record<Aba, () => React.ReactNode> = {
  Saida: () => <Saida />,
  Problemas: () => <Problemas />,
  Memoria: () => <Memoria />,
  Fluxo: () => <Fluxo />,
  Mesa: () => <Mesa />,
  Complexidade: () => <Complexidade />,
  Diagramas: () => <Diagramas />,
  Terminal: () => <Terminal />,
  Testes: () => <Testes />,
  Exercicio: () => <Exercicio />,
};

function Contagem({ aba }: { aba: Aba }) {
  const diagnosticos = useEstado((s) => s.diagnosticos);
  const testes = useEstado((s) => s.testesResultado);
  if (aba === 'Problemas') {
    const erros = diagnosticos.filter((d) => d.severidade === 'erro').length;
    const avisos = diagnosticos.filter((d) => d.severidade !== 'dica').length;
    if (!avisos) return null;
    return (
      <motion.span key={`${erros}-${avisos}`} id="contaProblemas" className={`conta ${erros ? '' : 'so-avisos'}`} initial={{ scale: 0.4, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} transition={{ type: 'spring', stiffness: 600, damping: 22 }}>
        {erros || avisos}
      </motion.span>
    );
  }
  if (aba === 'Testes' && testes && (testes.falhou || testes.com_erro)) {
    return <span className="conta" id="contaTestes">{testes.falhou + testes.com_erro}</span>;
  }
  return null;
}

export function Paineis() {
  const painel = useEstado((s) => s.painel);
  const exercicio = useEstado((s) => s.exercicio);
  const visiveis = ABAS.filter((a) => a !== 'Exercicio' || exercicio);
  const atual = visiveis.includes(painel) ? painel : 'Saida';

  const teclas = (e: React.KeyboardEvent, a: Aba) => {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
    const i = visiveis.indexOf(a);
    const prox = visiveis[(i + (e.key === 'ArrowRight' ? 1 : visiveis.length - 1)) % visiveis.length];
    c.mostrarAba(prox);
    requestAnimationFrame(() => document.getElementById(`aba${prox}`)?.focus());
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <section className="paineis" aria-label="Painéis">
      <LayoutGroup id="paineis">
        <div className="abas-paineis" role="tablist" aria-label="Painéis">
          {visiveis.map((a) => {
            const ativa = a === atual;
            return (
              <button
                key={a}
                type="button"
                role="tab"
                id={`aba${a}`}
                aria-selected={ativa}
                aria-controls={`painel${a}`}
                tabIndex={ativa ? 0 : -1}
                className={`aba-painel ${a === 'Exercicio' ? 'aba-exercicio' : ''}`}
                onClick={() => c.mostrarAba(a)}
                onKeyDown={(e) => teclas(e, a)}
              >
                {ativa && <motion.span layoutId="indicador-painel" className="indicador" transition={{ type: 'spring', stiffness: 480, damping: 36 }} />}
                <span className="aba-rotulo">{ROTULOS[a]}</span>
                <Contagem aba={a} />
              </button>
            );
          })}
        </div>
      </LayoutGroup>
      <div className="corpo-painel">
        <AnimatePresence mode="popLayout" initial={false}>
          <motion.div
            key={atual}
            id={`painel${atual}`}
            role="tabpanel"
            aria-labelledby={`aba${atual}`}
            className="painel"
            initial={{ opacity: 0, y: 10, filter: 'blur(4px)' }}
            animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
            exit={{ opacity: 0, y: -6, filter: 'blur(3px)', transition: { duration: 0.12 } }}
            transition={{ type: 'spring', stiffness: 380, damping: 34 }}
          >
            <Protecao nome={atual}>{CONTEUDO[atual]()}</Protecao>
          </motion.div>
        </AnimatePresence>
      </div>
    </section>
  );
}
