// O botão "Explicar" que aparece junto da seleção do editor e o balão com a
// explicação ao lado do trecho. O editor mede onde ficam (editor/selecao.ts);
// aqui só se decide se aparecem: nada existe com a IA desligada ou no modo
// prova, porque os dois saem antes de montar qualquer coisa.
import { AnimatePresence, motion } from 'motion/react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { RespostaIa, useIaDisponivel } from '../paineis/RespostaIa';
import { ehMac } from '../util';

const LARGURA_BOTAO = 112;
const LARGURA_BALAO = 460;
const MARGEM = 10;

const limitar = (v: number, min: number, max: number) => Math.max(min, Math.min(v, max));

function BotaoExplicar() {
  const f = useEstado((s) => s.flutuante);
  const pensando = useEstado((s) => s.iaResposta?.estado === 'pensando');
  const b = f?.botao;
  return (
    <AnimatePresence>
      {b && !pensando && (
        <motion.button
          key="explicar"
          type="button"
          id="btExplicarSelecao"
          className="explicar-selecao"
          data-lado={b.acima ? 'acima' : 'abaixo'}
          style={{
            left: limitar(b.x - 4, MARGEM, f.visivel.largura - LARGURA_BOTAO - MARGEM),
            top: b.acima ? b.y - 34 : b.y + 6,
          }}
          initial={{ opacity: 0, y: b.acima ? 4 : -4, scale: 0.96 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={{ opacity: 0, scale: 0.96, transition: { duration: 0.1 } }}
          transition={{ type: 'spring', stiffness: 520, damping: 36 }}
          // o clique não tira o foco do editor nem desfaz a seleção
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => void c.explicarTrechoComIa()}
        >
          Explicar
          <kbd aria-hidden>{ehMac ? '⌥E' : 'Alt E'}</kbd>
        </motion.button>
      )}
    </AnimatePresence>
  );
}

function Balao() {
  const f = useEstado((s) => s.flutuante);
  const aqui = useEstado((s) => s.iaResposta?.lugar === 'Editor');
  const a = f?.ancora;
  if (!aqui || !f || !a) return null;
  const { visivel } = f;
  const largura = Math.min(LARGURA_BALAO, visivel.largura - 2 * MARGEM);
  const left = limitar(a.x, MARGEM, visivel.largura - largura - MARGEM);
  const abaixo = visivel.base - a.base;
  const acima = a.topo - visivel.topo;
  // embaixo do trecho quando cabe; senão em cima; o balão nunca sai da parte visível
  const emBaixo = abaixo >= 200 || abaixo >= acima;
  const estilo = emBaixo
    ? (() => {
        const top = limitar(a.base + 8, visivel.topo + MARGEM, visivel.base - 120);
        return { left, width: largura, top, maxHeight: visivel.base - top - MARGEM };
      })()
    : (() => {
        const fundo = limitar(a.topo - 8, visivel.topo + 120, visivel.base - MARGEM);
        return { left, width: largura, top: fundo, maxHeight: fundo - visivel.topo - MARGEM, transform: 'translateY(-100%)' };
      })();
  return (
    <div className="balao-explicacao" id="balaoExplicacao" data-lado={emBaixo ? 'abaixo' : 'acima'} style={estilo}>
      <RespostaIa lugar="Editor" />
    </div>
  );
}

/** Fica por cima do editor, na mesma caixa. */
export function ExplicarSelecao() {
  const pode = useIaDisponivel();
  if (!pode) return null;
  return (
    <>
      <BotaoExplicar />
      <Balao />
    </>
  );
}
