// Avisa que o navegador não está guardando o código do jeito normal, e dá a saída: baixar uma cópia.
import { motion, AnimatePresence } from 'motion/react';
import { Download } from 'lucide-react';
import { useEstado, definir } from '../estado';
import * as c from '../controle';
import { atualizarEditor } from '../offline';
import { Botao } from './ui';

/** Uma faixa, e não uma janela: quem está digitando não perde nenhuma tecla. */
function DuasAbas() {
  const d = useEstado((s) => s.duasAbas);
  return (
    <AnimatePresence>
      {d && (
        <motion.section key="duas" id="faixaDuasAbas" className="faixa-guarda" role="status" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }}>
          <div className="faixa-guarda-texto">
            <strong>
              {d.arquivos.join(', ')} {d.arquivos.length === 1 ? 'foi alterado' : 'foram alterados'} nesta aba e também em outra.
            </strong>
            <span>As duas versões foram guardadas. A desta aba continua aberta com o nome {d.copia}.</span>
          </div>
          <Botao variante="secundario" tamanho="p" id="btOutraVersao" onClick={() => c.abrirProjeto(d.original.id)}>
            Abrir a outra versão
          </Botao>
          <Botao variante="fantasma" tamanho="p" id="btSeguirAqui" onClick={() => definir({ duasAbas: null })}>
            Continuar nesta
          </Botao>
        </motion.section>
      )}
    </AnimatePresence>
  );
}

export function FaixaGuarda() {
  return (
    <>
      <DuasAbas />
      <SemGuarda />
      <VersaoNova />
    </>
  );
}

function VersaoNova() {
  const nova = useEstado((s) => s.versaoNova);
  return (
    <AnimatePresence>
      {nova && (
        <motion.section key="versao" id="faixaVersao" className="faixa-guarda" role="status" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }}>
          <div className="faixa-guarda-texto">
            <strong>Há uma versão nova do editor.</strong>
            <span>A página vai recarregar e o seu código continua guardado. Se deixar para depois, a atualização é feita na próxima vez que você abrir o editor.</span>
          </div>
          <Botao variante="secundario" tamanho="p" id="btAtualizarEditor" onClick={() => { c.salvarAgora(); atualizarEditor(); }}>
            Atualizar
          </Botao>
          <Botao variante="fantasma" tamanho="p" onClick={() => definir({ versaoNova: false })}>
            Depois
          </Botao>
        </motion.section>
      )}
    </AnimatePresence>
  );
}

function SemGuarda() {
  const situacao = useEstado((s) => s.situacaoDaGuarda);
  const bloqueada = useEstado((s) => s.guardaBloqueada);
  const perdendo = situacao === 'perdendo';
  return (
    <AnimatePresence>
      {situacao !== 'ok' && (
        <motion.section
          key="guarda"
          id="faixaGuarda"
          className={`faixa-guarda ${perdendo ? 'perdendo' : ''}`}
          role="alert"
          initial={{ height: 0, opacity: 0 }}
          animate={{ height: 'auto', opacity: 1 }}
          exit={{ height: 0, opacity: 0 }}
        >
          <div className="faixa-guarda-texto">
            <strong>{perdendo ? 'Seu código não está sendo guardado.' : 'O navegador está sem espaço.'}</strong>
            <span>
              {perdendo
                ? bloqueada
                  ? 'Este navegador bloqueou o armazenamento. Isso acontece em janelas anônimas. Baixe uma cópia antes de fechar a aba.'
                  : 'O navegador está sem espaço. Baixe uma cópia antes de fechar a aba, ou apague projetos que não usa.'
                : 'Seu código continua guardado, mas o espaço está acabando. Baixe uma cópia por garantia e apague projetos que não usa.'}
            </span>
          </div>
          {!bloqueada && (
            <Botao variante="fantasma" tamanho="p" onClick={() => definir({ dialogo: { tipo: 'projetos' } })}>
              Ver projetos
            </Botao>
          )}
          <Botao variante="primario" tamanho="p" id="btBaixarCopia" icone={<Download size={14} />} onClick={c.baixarTudo}>
            Baixar cópia
          </Botao>
        </motion.section>
      )}
    </AnimatePresence>
  );
}
