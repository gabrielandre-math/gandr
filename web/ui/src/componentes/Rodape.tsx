// Rodapé: verificação, problema da linha do cursor, posição e versão.
import { motion, AnimatePresence } from 'motion/react';
import { CircleCheck, CircleAlert, TriangleAlert, Info, LoaderCircle } from 'lucide-react';
import { definir, useEstado } from '../estado';
import * as c from '../controle';
import { BotaoIa } from '../paineis/RespostaIa';
import { ComCodigo } from '../paineis/comum';

const ICONE = { erro: CircleAlert, aviso: TriangleAlert, dica: Info } as const;

export function Rodape() {
  const verificacao = useEstado((s) => s.verificacao);
  // o código pode estar certo e o programa ter parado com um erro (o mesmo que
  // a aba Problemas conta): o rodapé não pode dizer "sem erros"
  const parou = useEstado((s) => s.verificacao.tom === 'bom' && s.diagnosticos.some((d) => d.severidade === 'erro'));
  const v = parou ? { texto: 'parou com um erro', tom: 'ruim' as const } : verificacao;
  const carga = useEstado((s) => s.carga);
  const baixado = useEstado((s) => s.baixado);
  const problema = useEstado((s) => s.problemaDaLinha);
  const cursor = useEstado((s) => s.cursor);
  const versao = useEstado((s) => s.versao);
  const semInternet = useEstado((s) => s.semInternet) && !c.noApp;
  const IconeProblema = problema ? ICONE[problema.severidade] : null;
  return (
    <footer className="rodape">
      <span id="situacaoVerificacao" className={`situacao-verificacao ${v.tom}`} aria-live="polite">
        {carga === 'carregando' ? <LoaderCircle size={13} className="girando" /> : v.tom === 'bom' ? <CircleCheck size={13} /> : v.tom === 'ruim' ? <CircleAlert size={13} /> : null}
        <AnimatePresence mode="wait" initial={false}>
          <motion.span key={v.texto || carga} initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.14 }}>
            {carga === 'carregando' ? 'Carregando o Gandr' : v.texto}
          </motion.span>
        </AnimatePresence>
        {/* sem leitor de tela em cima: falaria a cada número */}
        {carga === 'carregando' && baixado !== null && baixado < 100 && <span id="quantoBaixou" aria-hidden>{baixado}%</span>}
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
              <span className="texto"><ComCodigo texto={problema.mensagem} /></span>
            </motion.button>
          )}
        </AnimatePresence>
      </div>
      <span id="posicaoCursor" className="posicao">
        linha {cursor.linha}, coluna {cursor.coluna}
        {cursor.selecionados ? ` (${cursor.selecionados} selecionados)` : ''}
      </span>
      {cursor.selecionados > 0 && <BotaoIa id="btIaTrecho" aoClicar={() => void c.explicarTrechoComIa()}>Explicar trecho</BotaoIa>}
      {semInternet && <span id="semInternet" className="versao" title="Você está sem internet. O editor continua funcionando, menos a ajuda da IA e as turmas.">sem internet</span>}
      <button type="button" className="relatar" id="btRelatar" onClick={() => definir({ dialogo: { tipo: 'problema' } })}>Relatar um problema</button>
      {versao && <span className="versao">gandr {versao}</span>}
    </footer>
  );
}
