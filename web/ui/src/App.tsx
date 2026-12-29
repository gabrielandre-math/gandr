import { useEffect, useSyncExternalStore } from 'react';
import { useAreaVisivel, useTelefone, useToque } from './telefone';
import { BarraTelefone, GRUPOS } from './componentes/BarraTelefone';
import { TeclasDeCodigo } from './componentes/TeclasDeCodigo';
import * as Tooltip from '@radix-ui/react-tooltip';
import { Group, Panel, Separator, useDefaultLayout } from 'react-resizable-panels';
import { Toaster, toast } from 'sonner';
import { motion, AnimatePresence, MotionConfig } from 'motion/react';
import { useEstado, ler, definir } from './estado';
import * as c from './controle';
import { iaDisponivel } from './ia';
import { MascoteAqui } from './explicar/mascotes/Aqui';
import { temFirme } from './explicar/mascotes/frente';
import { Topo } from './componentes/Topo';
import { Botao } from './componentes/ui';
import { AreaEditor } from './componentes/AreaEditor';
import { Paineis } from './paineis/Paineis';
import { Rodape } from './componentes/Rodape';
import { Dialogos } from './componentes/Dialogos';
import { Paleta } from './componentes/Paleta';
import { Simbolos } from './componentes/Simbolos';
import { Guia } from './componentes/Guia';
import { CascaAprender } from './aprender/Casca';
import { FaixaProva } from './componentes/FaixaProva';
import { FaixaGuarda } from './componentes/FaixaGuarda';

function emCampo(el: EventTarget | null) {
  const e = el as HTMLElement | null;
  if (!e || typeof e.closest !== 'function') return false;
  return !!e.closest('input, textarea, select, [contenteditable="true"], .cm-editor, [role="slider"], [role="dialog"]');
}

function useAtalhos() {
  useEffect(() => {
    const aoTeclar = (e: KeyboardEvent) => {
      // a tela cheia tem os atalhos dela
      if (ler().assistindo) return;
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (mod && k === 'k') {
        e.preventDefault();
        // por cima de um diálogo a paleta ficaria empilhada nele
        if (ler().paleta || (!ler().dialogo && !ler().confirmacao)) definir({ paleta: !ler().paleta });
        return;
      }
      if (ler().dialogo || ler().confirmacao || ler().paleta || ler().simbolos) return;
      // Ctrl/Cmd+F12: a estrutura do arquivo aberto
      if (mod && e.key === 'F12' && !e.shiftKey && !e.altKey) {
        e.preventDefault();
        c.abrirSimbolos('arquivo');
        return;
      }
      // Ctrl/Cmd+Alt+Shift+N: símbolo do projeto (o mesmo do Shift duas vezes)
      if (mod && e.altKey && e.shiftKey && e.code === 'KeyN') {
        e.preventDefault();
        c.abrirSimbolos('projeto');
        return;
      }
      if (mod && e.key === 'Enter') {
        e.preventDefault();
        if (e.shiftKey) c.passoAPasso();
        else c.executar();
        return;
      }
      if (e.key === 'F7' && !mod && !e.altKey && !e.shiftKey) {
        e.preventDefault();
        void c.assistir();
        return;
      }
      if (mod && k === ',') {
        e.preventDefault();
        definir({ dialogo: { tipo: 'preferencias' } });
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
      // Alt+E explica com a IA o trecho selecionado (só com a ajuda ligada)
      if (e.altKey && !mod && !e.shiftKey && e.code === 'KeyE' && iaDisponivel()) {
        e.preventDefault();
        void c.explicarTrechoComIa();
        return;
      }
      if (e.key === 'Escape' && ler().rodando) {
        c.parar();
        return;
      }
      // F8 vai à próxima parada (Shift+F8, à anterior) de qualquer lugar
      if (e.key === 'F8' && ler().rastro && !mod && !e.altKey) {
        e.preventDefault();
        void c.irParaParada(e.shiftKey);
        return;
      }
      // setas da linha do tempo quando a Memória ou o Fluxo está aberto e o
      // foco não está num campo
      const painel = ler().painel;
      if ((painel === 'Memoria' || painel === 'Fluxo') && ler().rastro && !emCampo(e.target) && !mod && !e.altKey) {
        const n = ler().rastro!.total;
        if (e.key === 'ArrowRight') c.andarPasso(1);
        else if (e.key === 'ArrowLeft') c.andarPasso(-1);
        else if (e.key === 'Home') c.irParaPasso(ler().rastro?.primeiro ?? 0);
        else if (e.key === 'End') c.irParaPasso(n - 1);
        else if (e.key === ' ') c.alternarReproducao();
        else return;
        e.preventDefault();
      }
    };
    // Shift duas vezes, sozinho e rápido, procura um símbolo no projeto inteiro (como no Rider)
    let ultimoShift = 0;
    let outraTecla = false;
    const aoApertar = (e: KeyboardEvent) => {
      if (e.key !== 'Shift') outraTecla = true;
      else if (!e.repeat) outraTecla = false;
    };
    const aoSoltar = (e: KeyboardEvent) => {
      if (e.key !== 'Shift' || outraTecla) return;
      const agora = performance.now();
      if (agora - ultimoShift < 380) {
        ultimoShift = 0;
        if (!ler().dialogo && !ler().confirmacao && !ler().paleta) c.abrirSimbolos('projeto');
      } else ultimoShift = agora;
    };
    window.addEventListener('keydown', aoTeclar);
    window.addEventListener('keydown', aoApertar, true);
    window.addEventListener('keyup', aoSoltar, true);
    return () => {
      window.removeEventListener('keydown', aoTeclar);
      window.removeEventListener('keydown', aoApertar, true);
      window.removeEventListener('keyup', aoSoltar, true);
    };
  }, []);
}

/**
 * Abertura da primeira visita: as partes do editor sobem e aparecem em sequência (cerca de 1,3 s), o ponto do
 * logo dá um pulo e o botão Executar ganha um anel. Qualquer tecla ou clique encerra na hora. Depois vem o
 * convite para o guia. Com movimento reduzido fica só um esmaecer curto.
 */
function useAbertura() {
  useEffect(() => {
    const raiz = document.documentElement;
    const p = ler().preferencias;
    if (p.guiaVisto || new URLSearchParams(location.search).has('atividade') || new URLSearchParams(location.search).has('exercicio')) {
      raiz.classList.remove('abertura', 'abertura-curta');
      return;
    }
    // a classe já vem do index.html, antes do primeiro desenho, para nada piscar
    const reduzido = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    if (!raiz.classList.contains('abertura') && !raiz.classList.contains('abertura-curta')) raiz.classList.add(reduzido ? 'abertura-curta' : 'abertura');
    let acabou = false;
    const acabar = () => {
      if (acabou) return;
      acabou = true;
      raiz.classList.remove('abertura', 'abertura-curta');
      window.removeEventListener('keydown', acabar, true);
      window.removeEventListener('pointerdown', acabar, true);
      c.convidarParaGuia();
    };
    window.addEventListener('keydown', acabar, true);
    window.addEventListener('pointerdown', acabar, true);
    const t = window.setTimeout(acabar, reduzido ? 200 : 1400);
    return () => {
      window.clearTimeout(t);
      window.removeEventListener('keydown', acabar, true);
      window.removeEventListener('pointerdown', acabar, true);
      raiz.classList.remove('abertura', 'abertura-curta');
    };
  }, []);
}

/** Caiu a internet com o editor aberto: diz o que continua funcionando. Durante a prova fica só o aviso do rodapé. */
function useAvisoSemInternet() {
  const sem = useEstado((s) => s.semInternet) && !c.noApp;
  useEffect(() => {
    const p = ler();
    if (!sem || p.exercicio?.modo_prova || (p.prova && p.prova.situacao !== 'terminou')) return;
    toast('Você está sem internet', {
      id: 'sem-internet',
      className: 'torrada torrada-mascote',
      description: 'O editor continua funcionando, menos a ajuda da IA e as turmas.',
      icon: temFirme() ? undefined : <MascoteAqui lado={54} humor="preocupado" />,
      duration: 9000,
    });
    return () => void toast.dismiss('sem-internet');
  }, [sem]);
}

const ESTREITA = window.matchMedia('(max-width: 860px)');

function useLargura() {
  // avisa quando a janela passa do limite: sem isso o editor só empilhava ao redesenhar por outro motivo
  return useSyncExternalStore(
    (avisar) => {
      ESTREITA.addEventListener('change', avisar);
      return () => ESTREITA.removeEventListener('change', avisar);
    },
    () => ESTREITA.matches,
  );
}

export function App() {
  useAtalhos();
  useAbertura();
  useAvisoSemInternet();
  const tema = useEstado((s) => s.tema);
  const carga = useEstado((s) => s.carga);
  const erroCarga = useEstado((s) => s.erroCarga);
  const estreito = useLargura();
  const telefone = useTelefone();
  const toque = useToque();
  const noCodigo = useEstado((s) => s.noCodigo);
  const visao = useEstado((s) => s.visao);
  // no passo a passo o telefone mostra o código em cima e a memória embaixo
  const andando = useEstado((s) => s.rastro !== null && GRUPOS.passos.includes(s.painel));
  useAreaVisivel(telefone || toque);
  const reduzir = useEstado((s) => s.preferencias.reduzirAnimacoes);
  // A divisão entre o editor e os painéis volta como o aluno deixou, uma para cada orientação.
  const disposicao = useDefaultLayout({ id: estreito ? 'gandr-principal-empilhado' : 'gandr-principal', onlySaveAfterUserInteractions: true });
  return (
    <MotionConfig reducedMotion={reduzir ? 'always' : 'user'}>
    <Tooltip.Provider delayDuration={450} skipDelayDuration={250}>
      <div className="app" data-visao={telefone ? (visao === 'painel' && andando ? 'passos' : visao) : undefined} data-digitando={(telefone || toque) && noCodigo ? 'sim' : undefined}>
        <Topo />
        <FaixaProva />
        <AnimatePresence>
          {carga === 'falhou' && (
            <motion.div className="faixa-erro" role="alert" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }}>
              <span>{erroCarga}</span>
              <Botao tamanho="p" onClick={() => location.reload()}>Tentar de novo</Botao>
            </motion.div>
          )}
        </AnimatePresence>
        <FaixaGuarda />
        <main className="principal">
          {telefone ? (
            <>
              <AreaEditor telefone />
              <Paineis telefone />
            </>
          ) : (
          <Group key={estreito ? 'v' : 'h'} orientation={estreito ? 'vertical' : 'horizontal'} id={estreito ? 'gandr-principal-empilhado' : 'gandr-principal'} defaultLayout={disposicao.defaultLayout} onLayoutChanged={disposicao.onLayoutChanged}>
            <Panel id="editor" defaultSize="56%" minSize="280px">
              <AreaEditor />
            </Panel>
            <Separator className={`divisor ${estreito ? 'divisor-h' : 'divisor-v'}`} />
            <Panel id="paineis" defaultSize="44%" minSize="300px">
              <Paineis />
            </Panel>
          </Group>
          )}
        </main>
        <Rodape />
        {(telefone || toque) && noCodigo && <TeclasDeCodigo />}
        {telefone && <BarraTelefone />}
      </div>
      <Dialogos />
      <Paleta />
      <Simbolos />
      <Guia />
      <CascaAprender />
      <Toaster theme={tema === 'escuro' ? 'dark' : 'light'} position={telefone ? 'top-center' : 'bottom-right'} offset={44} mobileOffset={{ top: 'calc(64px + env(safe-area-inset-top))' }} toastOptions={{ className: 'torrada' }} />
    </Tooltip.Provider>
    </MotionConfig>
  );
}
