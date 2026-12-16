// Diagramas: classes, fluxogramas e árvore de chamadas, com zoom e arrastar.
import { useEffect, useRef, useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import * as Select from '@radix-ui/react-select';
import { ChevronDown, Check, RefreshCw, Download, Minus, Plus, Maximize2, Shapes } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { Botao, BotaoIcone } from '../componentes/ui';
import { Vazio, CaixaErro } from './comum';

export function Diagramas() {
  const opcoes = useEstado((s) => s.diagramaOpcoes);
  const escolha = useEstado((s) => s.diagramaEscolha);
  const svg = useEstado((s) => s.diagramaSvg);
  const nota = useEstado((s) => s.diagramaNota);
  const estado = useEstado((s) => s.diagramaEstado);
  const erro = useEstado((s) => s.diagramaErro);
  const erros = useEstado((s) => s.diagramaErros);
  const [zoom, setZoom] = useState(1);
  const caixa = useRef<HTMLDivElement>(null);

  useEffect(() => setZoom(1), [escolha]);

  const lista = opcoes.length ? opcoes : [{ valor: 'classes', rotulo: 'Diagrama de classes' }];
  const mudarZoom = (f: number) => setZoom((z) => Math.min(3, Math.max(0.3, Math.round(z * f * 100) / 100)));

  return (
    <div className="painel-diagramas">
      <div className="cabeca-painel">
        <Select.Root value={escolha} onValueChange={c.escolherDiagrama}>
          <Select.Trigger className="seletor" id="selDiagrama" aria-label="Diagrama">
            <Select.Value />
            <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
          </Select.Trigger>
          <Select.Portal>
            <Select.Content className="menu menu-select" position="popper" sideOffset={6} collisionPadding={10}>
              <Select.Viewport>
                {lista.map((o) => (
                  <Select.Item key={o.valor} value={o.valor} className="menu-item">
                    <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                    <Select.ItemText>{o.rotulo}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Viewport>
            </Select.Content>
          </Select.Portal>
        </Select.Root>
        <Botao variante="fantasma" tamanho="p" id="btAtualizarDiagrama" icone={<RefreshCw size={14} className={estado === 'carregando' ? 'girando' : ''} />} onClick={c.desenharDiagrama}>
          Atualizar
        </Botao>
        <span className="espaco" />
        {svg && (
          <div className="zoom" role="group" aria-label="Zoom">
            <BotaoIcone rotulo="Diminuir" tamanho="p" icone={<Minus size={14} />} onClick={() => mudarZoom(1 / 1.2)} />
            <button type="button" className="zoom-valor" onClick={() => setZoom(1)} title="Tamanho original">{Math.round(zoom * 100)}%</button>
            <BotaoIcone rotulo="Aumentar" tamanho="p" icone={<Plus size={14} />} onClick={() => mudarZoom(1.2)} />
            <BotaoIcone rotulo="Caber no painel" tamanho="p" icone={<Maximize2 size={14} />} onClick={() => {
              const el = caixa.current;
              const s = el?.querySelector('svg');
              if (!el || !s) return;
              const w = s.viewBox.baseVal?.width || s.getBoundingClientRect().width / zoom;
              setZoom(Math.min(3, Math.max(0.3, Math.round(((el.clientWidth - 32) / w) * 100) / 100)));
            }} />
          </div>
        )}
        <Botao variante="fantasma" tamanho="p" id="btBaixarSvg" icone={<Download size={14} />} onClick={c.baixarSvg} disabled={!svg}>
          Baixar SVG
        </Botao>
      </div>
      <AnimatePresence>
        {nota && (
          <motion.p id="notaDiagrama" className="nota" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
            {nota}
          </motion.p>
        )}
      </AnimatePresence>
      <div
        id="diagrama"
        ref={caixa}
        className={`diagrama ${estado === 'carregando' ? 'carregando' : ''}`}
        onWheel={(e) => {
          if (!e.ctrlKey && !e.metaKey) return;
          e.preventDefault();
          mudarZoom(e.deltaY < 0 ? 1.1 : 1 / 1.1);
        }}
      >
        <AnimatePresence mode="wait">
          {estado === 'erro' ? (
            <motion.div key="erro" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              {erros.length ? <CaixaErro caixa={{ tipo: 'compilacao', erros, titulo: erro }} /> : <p className="nota erro-diagrama">{erro}</p>}
            </motion.div>
          ) : svg ? (
            <motion.div
              key={svg}
              className="diagrama-svg"
              style={{ zoom }}
              initial={{ opacity: 0, scale: 0.97, filter: 'blur(4px)' }}
              animate={{ opacity: 1, scale: 1, filter: 'blur(0px)' }}
              exit={{ opacity: 0 }}
              transition={{ type: 'spring', stiffness: 260, damping: 28 }}
              dangerouslySetInnerHTML={{ __html: svg }}
            />
          ) : estado === 'carregando' ? (
            <motion.div key="esqueleto" className="esqueleto-diagrama" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <i /><i /><i />
            </motion.div>
          ) : (
            <Vazio key="vazio" icone={<Shapes size={22} />} titulo="Desenhe o seu código">
              <p>Classes e heranças, o fluxograma de cada função ou a árvore das chamadas de uma execução.</p>
            </Vazio>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
