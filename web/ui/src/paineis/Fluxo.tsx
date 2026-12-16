// Fluxograma vivo: o desenho da função que está rodando no passo da linha do
// tempo. A caixa do passo fica acesa, cada caixa mostra quantas vezes rodou
// até ali e cada saída de uma escolha quantas vezes foi seguida (as mesmas
// contas da cobertura). O que ainda não rodou fica apagado. A lousa acompanha a caixa
// acesa até a pessoa mexer na vista.
import { useEffect, useLayoutEffect, useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { Footprints, Minus, Plus, Maximize2, Pin, PinOff, TriangleAlert } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { Botao, BotaoIcone } from '../componentes/ui';
import { LinhaDoTempo } from '../componentes/LinhaDoTempo';
import { Vazio } from './comum';
import { useLousa } from './lousa';
import { useMovimentoReduzido } from '../movimento';

const fmt = (x: number) => x.toLocaleString('pt-BR');

export function Fluxo() {
  const rastro = useEstado((s) => s.rastro);
  const passo = useEstado((s) => s.passo);
  const p = useEstado((s) => s.passoVisto);
  const f = useEstado((s) => s.fluxo);
  const fixo = useEstado((s) => s.fluxoFixo);
  const aviso = useEstado((s) => s.avisoRastro);
  const rodando = useEstado((s) => s.rodando);
  const reduzido = useMovimentoReduzido();
  const svg = f && !f.erro ? f.svg : '';
  const { caixa, refMundo, vista, suave, arrastando, fundo, eventos, zoomEm, caber, centro, mostrar, mexeu } = useLousa(!!svg, f?.chave || '');
  // O desenho novo só entra depois que o velho sai (AnimatePresence), então
  // as contas esperam o elemento existir, não só a resposta chegar.
  const [raiz, definirRaiz] = useState<HTMLDivElement | null>(null);

  // as contagens e a caixa acesa vão direto no SVG (o desenho só muda com a função)
  useLayoutEffect(() => {
    if (!raiz || !f || f.erro || raiz.dataset.chave !== f.chave) return;
    raiz.querySelectorAll<SVGTextElement>('[data-conta]').forEach((t) => {
      const k = Number(t.dataset.conta);
      const v = f.nos[k];
      t.textContent = v === null || v === undefined || v === 0 ? '' : `${fmt(v)}×`;
    });
    raiz.querySelectorAll<SVGTextElement>('[data-conta-aresta]').forEach((t) => {
      const k = Number(t.dataset.contaAresta);
      const v = f.arestas[k];
      // só as saídas com rótulo (sim, não, um caso) ganham número, logo
      // depois do rótulo: uma seta sem escolha repete a conta da caixa de onde sai
      const antes = t.previousElementSibling;
      const rotulada = !!antes && !antes.classList.contains('fx-conta-aresta') && antes.getAttribute('y') === t.getAttribute('y');
      t.textContent = !rotulada || v === null || v === undefined || v === 0 ? '' : `(${fmt(v)})`;
    });
    raiz.querySelectorAll<SVGGElement>('g[data-no]').forEach((g) => {
      const k = Number(g.dataset.no);
      const v = f.nos[k];
      g.classList.toggle('atual', f.atual === k);
      g.classList.toggle('nao-rodou', v === 0);
    });
    raiz.querySelectorAll<SVGPathElement>('path[data-aresta]').forEach((e) => {
      const k = Number(e.dataset.aresta);
      const v = f.arestas[k];
      e.classList.toggle('percorrida', !!v);
      e.classList.toggle('nao-percorrida', v === 0);
    });
  }, [f, svg, raiz]);

  // traz a caixa acesa para a vista, a não ser que a pessoa tenha mexido
  useEffect(() => {
    const m = raiz?.parentElement;
    if (!raiz || !m || !f || f.atual === null || mexeu.current || raiz.dataset.chave !== f.chave) return;
    const no = raiz.querySelector(`g[data-no="${f.atual}"]`);
    if (!no) return;
    const r = no.getBoundingClientRect();
    const b = m.getBoundingClientRect();
    mostrar({ x: (r.left - b.left) / vista.z, y: (r.top - b.top) / vista.z, w: r.width / vista.z, h: r.height / vista.z }, !reduzido);
    // a vista entra só como medida; mudar a vista não deve mover de novo
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [f?.atual, f?.chave, f?.passo, raiz]);

  if (!rastro || !rastro.total) {
    return (
      <div className="painel-fluxo" id="fluxoVazio">
        <Vazio icone={<Footprints size={22} />} titulo="Veja o fluxograma andar">
          <p>O passo a passo grava a execução. Aqui a caixa da linha que vai rodar fica acesa e cada caixa e cada seta contam quantas vezes rodaram até o passo.</p>
          <Botao variante="primario" id="btPassoFluxo" icone={<Footprints size={15} />} onClick={c.passoAPasso} disabled={rodando}>
            Rodar passo a passo
          </Botao>
        </Vazio>
      </div>
    );
  }

  const i = Math.max(0, Math.min(passo, rastro.total - 1));
  const carregando = !p || (p.passo ?? i) !== i;
  // na lousa, as setas andam no tempo (como na Memória); o resto é da lousa
  const teclas = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key.startsWith('Arrow') && !e.shiftKey) return;
    eventos.onKeyDown(e);
  };

  return (
    <div className="painel-fluxo" id="fluxoConteudo">
      <LinhaDoTempo prefixo="f" linha={!carregando ? p.linha : undefined} />
      <div className="cabeca-painel">
        <span className="titulo-fluxo" id="fTitulo">
          {f && !f.erro ? f.titulo : ' '}
        </span>
        <BotaoIcone
          rotulo={fixo ? 'Voltar a seguir a execução' : 'Fixar este fluxograma (não troca quando a execução entra em outra função)'}
          tamanho="p"
          id="fFixar"
          aria-pressed={!!fixo}
          className={fixo ? 'ligado' : ''}
          icone={fixo ? <PinOff size={14} /> : <Pin size={14} />}
          onClick={() => c.fixarFluxo(fixo ? '' : f?.chave || '')}
          disabled={!fixo && !(f && f.chave)}
        />
        <span className="espaco" />
        {svg && (
          <div className="zoom" role="group" aria-label="Zoom">
            <BotaoIcone rotulo="Diminuir" teclas={['-']} tamanho="p" icone={<Minus size={14} />} onClick={() => { const q = centro(); zoomEm(q.x, q.y, 1 / 1.2, true); }} />
            <button type="button" className="zoom-valor" onClick={() => { const q = centro(); zoomEm(q.x, q.y, 1 / vista.z, true); }} title="Tamanho original (0)">
              {Math.round(vista.z * 100)}%
            </button>
            <BotaoIcone rotulo="Aumentar" teclas={['+']} tamanho="p" icone={<Plus size={14} />} onClick={() => { const q = centro(); zoomEm(q.x, q.y, 1.2, true); }} />
            <BotaoIcone rotulo="Caber no painel e voltar a acompanhar" teclas={['1']} tamanho="p" icone={<Maximize2 size={14} />} onClick={() => caber()} />
          </div>
        )}
      </div>
      {aviso && (
        <p className="aviso-memoria" id="fAviso">
          <TriangleAlert size={14} /> {aviso}
        </p>
      )}
      <div
        id="fluxoVivo"
        ref={caixa}
        className={`diagrama fluxo-vivo ${svg ? 'lousa' : ''} ${arrastando ? 'arrastando' : ''}`}
        style={fundo}
        tabIndex={svg ? 0 : -1}
        aria-label={svg ? 'Fluxograma do passo. Arraste para mover, Ctrl ou Cmd com a roda para o zoom, 1 para caber no painel' : undefined}
        {...eventos}
        onKeyDown={teclas}
      >
        <AnimatePresence mode="wait" initial={false}>
          {f && f.erro ? (
            <motion.p key="erro" className="nota erro-diagrama" id="fErro" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              Não deu para desenhar esta parte: {f.erro}
            </motion.p>
          ) : svg ? (
            <motion.div key={f!.chave} className="diagrama-camada" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: reduzido ? 0 : 0.16 }}>
              <div ref={refMundo} className={`diagrama-mundo ${suave && !reduzido ? 'suave' : ''}`} style={{ transform: `translate(${vista.x}px, ${vista.y}px) scale(${vista.z})` }}>
                <div ref={definirRaiz} className="diagrama-svg" data-chave={f!.chave} dangerouslySetInnerHTML={{ __html: svg }} />
              </div>
            </motion.div>
          ) : (
            <motion.div key="esqueleto" className="esqueleto-diagrama" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <i /><i /><i />
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
