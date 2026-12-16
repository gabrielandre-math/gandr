import { useEffect } from 'react';
import * as Tooltip from '@radix-ui/react-tooltip';
import { Group, Panel, Separator } from 'react-resizable-panels';
import { Toaster } from 'sonner';
import { motion, AnimatePresence } from 'motion/react';
import { useEstado, ler, definir } from './estado';
import * as c from './controle';
import { Topo } from './componentes/Topo';
import { AreaEditor } from './componentes/AreaEditor';
import { Paineis } from './paineis/Paineis';
import { Rodape } from './componentes/Rodape';
import { Dialogos } from './componentes/Dialogos';
import { Paleta } from './componentes/Paleta';

function emCampo(el: EventTarget | null) {
  const e = el as HTMLElement | null;
  if (!e || typeof e.closest !== 'function') return false;
  return !!e.closest('input, textarea, select, [contenteditable="true"], .cm-editor, [role="slider"], [role="dialog"]');
}

function useAtalhos() {
  useEffect(() => {
    const aoTeclar = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (mod && k === 'k') {
        e.preventDefault();
        definir({ paleta: !ler().paleta });
        return;
      }
      if (ler().dialogo || ler().confirmacao || ler().paleta) return;
      if (mod && e.key === 'Enter') {
        e.preventDefault();
        if (e.shiftKey) c.passoAPasso();
        else c.executar();
        return;
      }
      if (mod && k === 's') {
        e.preventDefault();
        c.salvarOuBaixar();
        return;
      }
      if (e.shiftKey && e.altKey && (k === 'f' || e.code === 'KeyF')) {
        e.preventDefault();
        c.formatar();
        return;
      }
      if (e.key === 'Escape' && ler().rodando) {
        c.parar();
        return;
      }
      // setas da memória quando o painel está aberto e o foco não está num campo
      if (ler().painel === 'Memoria' && ler().rastro && !emCampo(e.target) && !mod && !e.altKey) {
        const n = ler().rastro!.total;
        if (e.key === 'ArrowRight') c.andarPasso(1);
        else if (e.key === 'ArrowLeft') c.andarPasso(-1);
        else if (e.key === 'Home') c.irParaPasso(0);
        else if (e.key === 'End') c.irParaPasso(n - 1);
        else if (e.key === ' ') c.alternarReproducao();
        else return;
        e.preventDefault();
      }
    };
    window.addEventListener('keydown', aoTeclar);
    return () => window.removeEventListener('keydown', aoTeclar);
  }, []);
}

function useLargura() {
  const s = typeof window !== 'undefined' ? window.matchMedia('(max-width: 860px)') : null;
  return s?.matches ?? false;
}

export function App() {
  useAtalhos();
  const tema = useEstado((s) => s.tema);
  const carga = useEstado((s) => s.carga);
  const erroCarga = useEstado((s) => s.erroCarga);
  const estreito = useLargura();
  return (
    <Tooltip.Provider delayDuration={450} skipDelayDuration={250}>
      <div className="app">
        <Topo />
        <AnimatePresence>
          {carga === 'falhou' && (
            <motion.div className="faixa-erro" role="alert" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }}>
              {erroCarga}
            </motion.div>
          )}
        </AnimatePresence>
        <main className="principal">
          <Group orientation={estreito ? 'vertical' : 'horizontal'} id="gandr-principal">
            <Panel id="editor" defaultSize="56%" minSize="280px">
              <AreaEditor />
            </Panel>
            <Separator className={`divisor ${estreito ? 'divisor-h' : 'divisor-v'}`} />
            <Panel id="paineis" defaultSize="44%" minSize="300px">
              <Paineis />
            </Panel>
          </Group>
        </main>
        <Rodape />
      </div>
      <Dialogos />
      <Paleta />
      <Toaster theme={tema === 'escuro' ? 'dark' : 'light'} position="bottom-right" offset={44} toastOptions={{ className: 'torrada' }} />
    </Tooltip.Provider>
  );
}
