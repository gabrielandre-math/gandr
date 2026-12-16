// Rodapé: verificação, problema da linha do cursor, posição e versão.
import { motion, AnimatePresence } from 'motion/react';
import { CircleCheck, CircleAlert, TriangleAlert, Info, LoaderCircle } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { BotaoIa } from '../paineis/RespostaIa';

const ICONE = { erro: CircleAlert, aviso: TriangleAlert, dica: Info } as const;

export function Rodape() {
  const v = useEstado((s) => s.verificacao);
  const carga = useEstado((s) => s.carga);
  const problema = useEstado((s) => s.problemaDaLinha);
  const cursor = useEstado((s) => s.cursor);
  const versao = useEstado((s) => s.versao);
  const IconeProblema = problema ? ICONE[problema.severidade] : null;
  return (
    <footer className="rodape">
      <span id="situacaoVerificacao" className={`situacao-verificacao ${v.tom}`} aria-live="polite">
        {carga === 'carregando' ? <LoaderCircle size={13} className="girando" /> : v.tom === 'bom' ? <CircleCheck size={13} /> : v.tom === 'ruim' ? <CircleAlert size={13} /> : null}
        <AnimatePresence mode="wait" initial={false}>
          <motion.span key={v.texto || carga} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.14 }}>
            {carga === 'carregando' ? 'Carregando o Gandr...' : v.texto}
          </motion.span>
        </AnimatePresence>
      </span>
      <div id="problemaDaLinha" className="problema-da-linha" aria-live="polite">
        <AnimatePresence mode="wait" initial={false}>
          {problema && IconeProblema && (
            <motion.button
              type="button"
              key={`${problema.codigo}${problema.linha}${problema.coluna}`}
              className={`problema ${problema.severidade}`}
              onClick={() => c.mostrarAba('Problemas')}
              initial={{ opacity: 0, x: -6 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.15 }}
              title="Ver em Problemas"
            >
              <IconeProblema size={13} />
              <span className="texto">{problema.mensagem}</span>
            </motion.button>
          )}
        </AnimatePresence>
      </div>
      <span id="posicaoCursor" className="posicao">
        linha {cursor.linha}, coluna {cursor.coluna}
        {cursor.selecionados ? ` (${cursor.selecionados} selecionados)` : ''}
      </span>
      {cursor.selecionados > 0 && <BotaoIa id="btIaTrecho" aoClicar={() => void c.explicarTrechoComIa()}>Explicar trecho</BotaoIa>}
      {versao && <span className="versao">gandr {versao}</span>}
    </footer>
  );
}
