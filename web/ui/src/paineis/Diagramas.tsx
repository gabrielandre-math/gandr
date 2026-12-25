// Diagramas: os 14 diagramas da UML 2.5 no editor UML (uml/EditorUml.tsx) e, em "Outros desenhos",
// os fluxogramas e a árvore de chamadas, numa lousa com zoom no cursor e arrastar. Esses vêm do núcleo
// com as cores do tema claro; o estilo.css troca essas cores pelas do tema atual, então o "Baixar SVG"
// continua exportando o arquivo claro, que abre igual fora do editor.
import { motion, AnimatePresence } from 'motion/react';
import * as Select from '@radix-ui/react-select';
import { ChevronDown, Check, RefreshCw, Download, Minus, Plus, Maximize2, Shapes } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { Botao, BotaoIcone } from '../componentes/ui';
import { Vazio, CaixaErro } from './comum';
import { useLousa } from './lousa';
import { EditorUml } from '../uml/EditorUml';
import { TIPOS } from '../uml/modelo';

const PADRAO = TIPOS.map((t) => ({ valor: `uml:${t.id}`, rotulo: t.nome, grupo: t.grupo === 'estrutura' ? 'Estrutura' : 'Comportamento' }));

/** O seletor dos diagramas, em grupos: estrutura, comportamento e outros desenhos. */
export function SeletorDiagrama() {
  const opcoes = useEstado((s) => s.diagramaOpcoes);
  const escolha = useEstado((s) => s.diagramaEscolha);
  const lista = opcoes.length ? opcoes : PADRAO;
  const grupos: { nome: string; itens: typeof lista }[] = [];
  for (const o of lista) {
    const nome = o.grupo ?? '';
    let g = grupos.find((x) => x.nome === nome);
    if (!g) grupos.push((g = { nome, itens: [] }));
    g.itens.push(o);
  }
  // um valor fora da lista (o diagrama de classes antigo) ainda aparece no gatilho
  const fora = !lista.some((o) => o.valor === escolha);
  return (
    <Select.Root value={escolha} onValueChange={c.escolherDiagrama}>
      <Select.Trigger className="seletor" id="selDiagrama" aria-label="Diagrama">
        <Select.Value />
        <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Content className="menu menu-select" position="popper" sideOffset={6} collisionPadding={10}>
          <Select.Viewport>
            {fora && (
              <Select.Item value={escolha} className="menu-item">
                <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                <Select.ItemText>{escolha === 'classes' ? 'Diagrama de classes' : escolha}</Select.ItemText>
              </Select.Item>
            )}
            {grupos.map((g, i) => (
              <Select.Group key={g.nome || i}>
                {i > 0 && <Select.Separator className="menu-sep" />}
                {g.nome && <Select.Label className="menu-rotulo">{g.nome}</Select.Label>}
                {g.itens.map((o) => (
                  <Select.Item key={o.valor} value={o.valor} className="menu-item">
                    <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                    <Select.ItemText>{o.rotulo}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Group>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  );
}

export function Diagramas() {
  const escolha = useEstado((s) => s.diagramaEscolha);
  if (escolha.startsWith('uml:')) {
    const tipo = escolha.slice(4);
    return <EditorUml key={tipo} tipo={tipo} seletor={<SeletorDiagrama />} />;
  }
  return <DesenhoDoNucleo />;
}


function DesenhoDoNucleo() {
  const escolha = useEstado((s) => s.diagramaEscolha);
  const svg = useEstado((s) => s.diagramaSvg);
  const nota = useEstado((s) => s.diagramaNota);
  const estado = useEstado((s) => s.diagramaEstado);
  const erro = useEstado((s) => s.diagramaErro);
  const erros = useEstado((s) => s.diagramaErros);
  const { caixa, refMundo, vista, suave, arrastando, fundo, eventos, zoomEm, caber, centro } = useLousa(!!svg, escolha);

  return (
    <div className="painel-diagramas">
      <div className="cabeca-painel">
        <SeletorDiagrama />
        <Botao variante="fantasma" tamanho="p" id="btAtualizarDiagrama" icone={<RefreshCw size={14} className={estado === 'carregando' ? 'girando' : ''} />} onClick={c.desenharDiagrama}>
          Atualizar
        </Botao>
        <span className="espaco" />
        {svg && (
          <div className="zoom" role="group" aria-label="Zoom">
            <BotaoIcone rotulo="Diminuir" teclas={['-']} tamanho="p" icone={<Minus size={14} />} onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1 / 1.2, true); }} />
            <button type="button" className="zoom-valor" onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1 / vista.z, true); }} title="Tamanho original (0)">
              {Math.round(vista.z * 100)}%
            </button>
            <BotaoIcone rotulo="Aumentar" teclas={['+']} tamanho="p" icone={<Plus size={14} />} onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1.2, true); }} />
            <BotaoIcone rotulo="Caber no painel" teclas={['1']} tamanho="p" icone={<Maximize2 size={14} />} onClick={() => caber()} />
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
        className={`diagrama ${svg ? 'lousa' : ''} ${arrastando ? 'arrastando' : ''} ${estado === 'carregando' ? 'carregando' : ''}`}
        style={fundo}
        tabIndex={svg ? 0 : -1}
        aria-label={svg ? 'Diagrama. Arraste para mover, Ctrl ou Cmd com a roda para o zoom, 1 para caber no painel, 0 para o tamanho original' : undefined}
        {...eventos}
      >
        <AnimatePresence mode="wait">
          {estado === 'erro' ? (
            <motion.div key="erro" className="diagrama-aviso" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              {erros.length ? <CaixaErro caixa={{ tipo: 'compilacao', erros, titulo: erro }} /> : <p className="nota erro-diagrama">{erro}</p>}
            </motion.div>
          ) : svg ? (
            <motion.div key="mundo" className="diagrama-camada" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }}>
              <div
                ref={refMundo}
                className={`diagrama-mundo ${suave ? 'suave' : ''}`}
                style={{ transform: `translate(${vista.x}px, ${vista.y}px) scale(${vista.z})` }}
              >
                <motion.div
                  key={svg}
                  className="diagrama-svg"
                  initial={{ opacity: 0, filter: 'blur(4px)' }}
                  animate={{ opacity: 1, filter: 'blur(0px)' }}
                  transition={{ type: 'spring', stiffness: 260, damping: 28 }}
                  dangerouslySetInnerHTML={{ __html: svg }}
                />
              </div>
            </motion.div>
          ) : estado === 'carregando' ? (
            <motion.div key="esqueleto" className="esqueleto-diagrama" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <i /><i /><i />
            </motion.div>
          ) : (
            <Vazio key="vazio" icone={<Shapes size={22} />} titulo="Diagramas do seu código">
              <p>Veja o fluxograma de uma função ou a árvore de chamadas do programa.</p>
            </Vazio>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
