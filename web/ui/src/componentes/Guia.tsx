// Guia de primeiros passos. Cada passo aponta uma parte real do editor e avança quando a pessoa faz a ação
// de verdade (rodar, abrir a memória, abrir os diagramas, abrir a paleta). O resto da tela fica escurecido
// mas continua clicável. Dá para sair a qualquer hora (botão ou Esc) e reabrir pela paleta de comandos.
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { motion, AnimatePresence, useReducedMotion } from 'motion/react';
import { useEstado, ler, type Estado } from '../estado';
import * as c from '../controle';
import { Botao } from './ui';
import { teclaCtrl } from '../util';
import { useTelefone } from '../telefone';
import { useAprender } from '../aprender/estado';

interface Passo {
  alvo: string;
  titulo: string;
  texto: string;
  /** Diz se a ação do passo já foi feita, comparando com o estado de quando o passo começou. */
  feito: (s: Estado, inicio: Estado) => boolean;
}

const rodouDeNovo = (s: Estado, inicio: Estado) => s.execucaoId > inicio.execucaoId && !s.rodando;

export const PASSOS: Passo[] = [
  {
    alvo: '#btExecutar',
    titulo: 'Rode o programa',
    texto: `O exemplo já está pronto. Clique em Executar ou aperte ${teclaCtrl}+Enter.`,
    feito: rodouDeNovo,
  },
  {
    alvo: '.codigo .cm-editor',
    titulo: 'Mude e rode de novo',
    texto: 'Troque um texto entre aspas no código e rode de novo. A saída aparece no painel ao lado.',
    feito: rodouDeNovo,
  },
  {
    alvo: '#btPasso',
    titulo: 'Acompanhe a memória',
    texto: 'Clique em Passo a passo e avance com as setas do teclado. As variáveis aparecem na aba Memória.',
    feito: (s, inicio) => !!s.rastro && s.passo >= 2 && (s.rastro !== inicio.rastro || s.passo !== inicio.passo),
  },
  {
    alvo: '#abaDiagramas',
    titulo: 'Veja os diagramas',
    texto: 'Abra a aba Diagramas para ver o diagrama de classes, o fluxograma e as chamadas do seu código.',
    feito: (s) => s.painel === 'Diagramas',
  },
  {
    alvo: '.gatilho-paleta',
    titulo: 'Procure comandos',
    texto: `Aperte ${teclaCtrl}+K para procurar comandos, arquivos, exemplos e exercícios. Você também abre este guia por lá.`,
    feito: (s) => s.paleta,
  },
];

/** No telefone são três passos, e os textos falam dos botões que estão na tela. */
export const PASSOS_TELEFONE: Passo[] = [
  {
    alvo: '#btExecutar',
    titulo: 'Rode o programa',
    texto: 'O exemplo já está pronto. Toque em Executar.',
    feito: rodouDeNovo,
  },
  {
    alvo: '#irCodigo',
    titulo: 'Mude e rode de novo',
    texto: 'Volte para a aba Código, troque um texto entre aspas e toque em Executar de novo.',
    feito: rodouDeNovo,
  },
  {
    alvo: '#btPasso',
    titulo: 'Acompanhe a memória',
    texto: 'Toque neste botão e avance com as setas para ver as variáveis mudarem.',
    feito: (s, inicio) => !!s.rastro && s.passo >= 2 && (s.rastro !== inicio.rastro || s.passo !== inicio.passo),
  },
];

const LARGURA = 300;
const FOLGA = 6;

type Caixa = { top: number; left: number; width: number; height: number };

function caixaDo(seletor: string): Caixa | null {
  const el = document.querySelector(seletor) as HTMLElement | null;
  if (!el) return null;
  const r = el.getBoundingClientRect();
  if (r.width === 0 && r.height === 0) return null;
  return { top: r.top - FOLGA, left: r.left - FOLGA, width: r.width + FOLGA * 2, height: r.height + FOLGA * 2 };
}

/** Acompanha a posição do alvo enquanto a janela muda de tamanho ou os painéis se mexem. */
function useCaixa(seletor: string | null) {
  const [caixa, setCaixa] = useState<Caixa | null>(null);
  useLayoutEffect(() => {
    if (!seletor) return;
    const medir = () => {
      const nova = caixaDo(seletor);
      setCaixa((v) => (v && nova && v.top === nova.top && v.left === nova.left && v.width === nova.width && v.height === nova.height ? v : nova));
    };
    medir();
    const t = window.setInterval(medir, 250);
    window.addEventListener('resize', medir);
    return () => {
      window.clearInterval(t);
      window.removeEventListener('resize', medir);
    };
  }, [seletor]);
  return caixa;
}

function posicaoDoBalao(caixa: Caixa | null, altura: number) {
  const W = window.innerWidth;
  const H = window.innerHeight;
  if (!caixa) return { top: Math.max(16, H / 2 - altura / 2), left: Math.max(12, W / 2 - LARGURA / 2), embaixo: true };
  const cabeEmbaixo = caixa.top + caixa.height + 10 + altura < H - 12;
  const top = cabeEmbaixo ? caixa.top + caixa.height + 10 : Math.max(12, caixa.top - 10 - altura);
  const left = Math.min(Math.max(12, caixa.left + caixa.width / 2 - LARGURA / 2), W - LARGURA - 12);
  return { top, left, embaixo: cabeEmbaixo };
}

export function Guia() {
  const guia = useEstado((s) => s.guia);
  const carga = useEstado((s) => s.carga);
  const ocupada = useEstado((s) => !!s.dialogo || !!s.confirmacao || s.paleta || !!s.simbolos || s.assistindo);
  // o Aprender cobre o editor inteiro: o guia some e volta quando ele fecha
  const lendo = useAprender((s) => s.aberto);
  const reduzido = useReducedMotion();
  const telefone = useTelefone();
  const passos = telefone ? PASSOS_TELEFONE : PASSOS;
  const convite = guia === -1;
  const passo = guia !== null && guia >= 0 ? passos[guia] ?? null : null;
  const alvo = convite ? '#btExecutar' : passo?.alvo ?? null;
  const caixa = useCaixa(guia === null ? null : alvo);
  const balao = useRef<HTMLDivElement>(null);
  const [altura, setAltura] = useState(150);
  const [cutucar, setCutucar] = useState(false);

  // avança sozinho quando a ação do passo acontece
  useEffect(() => {
    if (!passo || guia === null) return;
    const inicio = ler();
    const indice = guia;
    const parar = useEstado.subscribe((s) => {
      if (s.guia !== indice || !passo.feito(s, inicio)) return;
      if (indice >= passos.length - 1) c.fecharGuia(true);
      else useEstado.setState({ guia: indice + 1 });
    });
    setCutucar(false);
    const t = window.setTimeout(() => setCutucar(true), 8000);
    return () => {
      parar();
      window.clearTimeout(t);
    };
  }, [guia, passo]);

  // Esc sai do guia (sem atrapalhar o Esc de uma janela, de um menu ou do Aprender)
  useEffect(() => {
    if (guia === null || lendo) return;
    const aoTeclar = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || e.defaultPrevented || ler().dialogo || ler().paleta || ler().rodando) return;
      c.fecharGuia(false);
    };
    window.addEventListener('keydown', aoTeclar);
    return () => window.removeEventListener('keydown', aoTeclar);
  }, [guia, lendo]);

  useLayoutEffect(() => {
    if (balao.current) setAltura(balao.current.offsetHeight);
  }, [guia, caixa?.width]);

  // o guia espera a janela fechar: por cima dela o balão taparia o título
  if (guia === null || lendo || ocupada || (convite && carga !== 'pronto')) return null;
  const pos = posicaoDoBalao(caixa, altura);
  const tempo = reduzido ? { duration: 0 } : { duration: 0.3, ease: [0.23, 1, 0.32, 1] as const };

  return (
    <div className="guia" data-convite={convite || undefined}>
      {!convite && caixa && (
        <motion.div
          className={`guia-foco ${cutucar ? 'cutucar' : ''}`}
          aria-hidden
          initial={false}
          animate={caixa}
          transition={tempo}
        />
      )}
      <AnimatePresence mode="wait">
        <motion.div
          key={guia}
          ref={balao}
          className={`guia-balao ${pos.embaixo ? 'embaixo' : 'em-cima'}`}
          role="dialog"
          aria-label="Guia de primeiros passos"
          style={{ top: pos.top, left: pos.left, width: LARGURA }}
          initial={reduzido ? { opacity: 0 } : { opacity: 0, y: pos.embaixo ? -4 : 4, scale: 0.98 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={{ opacity: 0, transition: { duration: 0.1 } }}
          transition={reduzido ? { duration: 0.12 } : { duration: 0.18, ease: [0.23, 1, 0.32, 1] }}
        >
          {convite ? (
            <>
              <p className="guia-titulo">Primeira vez no Gandr?</p>
              <p className="guia-texto" aria-live="polite">O guia tem {telefone ? 'três' : 'cinco'} passos curtos, feitos aqui no editor. Você pode sair quando quiser.</p>
              <div className="guia-acoes">
                <Botao variante="fantasma" tamanho="p" id="guiaAgoraNao" onClick={() => c.fecharGuia(false)}>Agora não</Botao>
                <Botao variante="primario" tamanho="p" id="guiaComecar" onClick={c.abrirGuia}>Começar</Botao>
              </div>
            </>
          ) : (
            passo && (
              <>
                <div className="guia-topo">
                  <span className="guia-contagem">{guia! + 1} de {passos.length}</span>
                  <Botao variante="fantasma" tamanho="p" id="guiaSair" onClick={() => c.fecharGuia(false)}>Sair do guia</Botao>
                </div>
                <p className="guia-titulo">{passo.titulo}</p>
                <p className="guia-texto" aria-live="polite">{passo.texto}</p>
                <div className="guia-acoes">
                  <span className="guia-trilha" aria-hidden>
                    {passos.map((_, i) => <i key={i} className={i < guia! ? 'feito' : i === guia ? 'agora' : ''} />)}
                  </span>
                  <Botao variante="fantasma" tamanho="p" id="guiaProximo" onClick={() => (guia! >= passos.length - 1 ? c.fecharGuia(true) : useEstado.setState({ guia: guia! + 1 }))}>
                    {guia! >= passos.length - 1 ? 'Concluir' : 'Pular este passo'}
                  </Botao>
                </div>
              </>
            )
          )}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}
