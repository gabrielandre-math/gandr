import { useEffect, useRef, useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { Eraser, Send, TerminalSquare } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { teclaCtrl } from '../util';
import { Botao, BotaoIcone } from '../componentes/ui';
import { CaixaErro, Figura, Vazio } from './comum';

function PerguntaLeia() {
  const [valor, setValor] = useState('');
  const campo = useRef<HTMLInputElement>(null);
  useEffect(() => {
    campo.current?.focus();
    campo.current?.scrollIntoView({ block: 'nearest' });
  }, []);
  const enviar = () => {
    const v = valor;
    setValor('');
    c.responderAoPrograma(v);
  };
  return (
    <motion.form
      id="formLeia"
      className="form-leia"
      initial={{ opacity: 0, y: 10, height: 0 }}
      animate={{ opacity: 1, y: 0, height: 'auto' }}
      exit={{ opacity: 0, y: 6, height: 0 }}
      transition={{ type: 'spring', stiffness: 420, damping: 34 }}
      onSubmit={(e) => {
        e.preventDefault();
        enviar();
      }}
    >
      <label htmlFor="campoLeia">
        <span className="pulso" aria-hidden />
        O programa está esperando uma linha:
      </label>
      <div className="linha-leia">
        <span className="prompt-leia" aria-hidden>›</span>
        <input
          id="campoLeia"
          ref={campo}
          autoComplete="off"
          spellCheck={false}
          value={valor}
          onChange={(e) => setValor(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'd' && e.ctrlKey) {
              e.preventDefault();
              c.responderAoPrograma(null);
            }
          }}
        />
        <Botao type="submit" variante="primario" tamanho="p" icone={<Send size={13} />}>Enviar</Botao>
        <Botao tamanho="p" variante="fantasma" id="btFimEntrada" onClick={() => c.responderAoPrograma(null)} title="Ctrl+D">Encerrar entrada</Botao>
      </div>
    </motion.form>
  );
}

export function Saida() {
  const saida = useEstado((s) => s.saida);
  const caixa = useEstado((s) => s.caixaErro);
  const pedindo = useEstado((s) => s.pedindoEntrada);
  const id = useEstado((s) => s.execucaoId);
  const rodando = useEstado((s) => s.rodando);
  const rolagem = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = rolagem.current;
    if (el) el.scrollTo({ top: el.scrollHeight, behavior: 'smooth' });
  }, [saida.length, caixa, pedindo]);

  const vazio = !saida.length && !caixa && !pedindo;
  return (
    <div className="painel-saida">
      <div className="barra-painel">
        <span className="barra-titulo">Saída do programa</span>
        <BotaoIcone rotulo="Limpar a saída" id="btLimparSaida" icone={<Eraser size={15} />} onClick={c.limparSaida} disabled={vazio} />
      </div>
      <div className="rolagem" ref={rolagem}>
        {vazio ? (
          rodando ? (
            <div className="esqueleto" aria-label="Executando">
              <span style={{ width: '62%' }} />
              <span style={{ width: '40%' }} />
              <span style={{ width: '74%' }} />
            </div>
          ) : (
            <Vazio icone={<TerminalSquare size={22} />} titulo="Nada escrito ainda">
              <p>
                Rode o programa com <kbd>{teclaCtrl}</kbd> <kbd>Enter</kbd>. O que ele escrever aparece aqui, e o <code>leia()</code> pergunta aqui quando a entrada acaba.
              </p>
            </Vazio>
          )
        ) : (
          <pre className="saida" id="saida" aria-live="polite" key={id}>
            {saida.map((t, i) =>
              t.tipo === 'figura' ? (
                <motion.span key={i} initial={{ opacity: 0, scale: 0.96 }} animate={{ opacity: 1, scale: 1 }} transition={{ duration: 0.3 }} className="trecho">
                  <Figura trecho={t} />
                </motion.span>
              ) : (
                <motion.span
                  key={i}
                  className={`trecho ${t.tipo === 'entrada' ? 'eco-entrada' : ''}`}
                  initial={{ opacity: 0, y: 4, filter: 'blur(2px)' }}
                  animate={{ opacity: 1, y: 0, filter: 'blur(0px)' }}
                  transition={{ duration: 0.28, delay: Math.min(i, 12) * 0.025, ease: [0.2, 0.7, 0.2, 1] }}
                >
                  {t.tipo === 'entrada' ? `${t.texto}\n` : t.texto}
                </motion.span>
              ),
            )}
          </pre>
        )}
        <AnimatePresence>{pedindo && <PerguntaLeia key="leia" />}</AnimatePresence>
        <div id="erroExecucao">{caixa && <CaixaErro caixa={caixa} />}</div>
      </div>
    </div>
  );
}
