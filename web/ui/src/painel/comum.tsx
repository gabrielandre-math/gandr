// Peças do painel: o código com as linhas marcadas, o resumo em números, a
// lista lateral com a seleção que desliza, o bloco que abre com altura
// animada, a célula de tabela que se clica e o estado de carregar ou errar.
// O resto vem do conjunto único de peças (componentes/ui.tsx). Segmentos e
// Interruptor ficam para a página das turmas, que ainda os usa.
import { useEffect, useId, useState, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ChevronDown } from 'lucide-react';
import { Esqueleto, ErroDeCarga, Numero, useAvisos, Vazio } from '../componentes/ui';
import { baixar } from './api';

export const num = (n: number, casas = 1) => n.toLocaleString('pt-BR', { maximumFractionDigits: casas });

/** "há 3 min", "ontem às 14:05", "12/03 às 09:10". */
export function quando(segundos: number | null | undefined, agora = Date.now() / 1000) {
  if (!segundos) return 'nunca';
  const d = agora - segundos;
  if (d < 60) return 'agora há pouco';
  if (d < 3600) return `há ${Math.floor(d / 60)} min`;
  const data = new Date(segundos * 1000);
  const hora = data.toLocaleTimeString('pt-BR', {
    hour: '2-digit',
    minute: '2-digit',
  });
  const hoje = new Date();
  if (data.toDateString() === hoje.toDateString()) return `hoje às ${hora}`;
  const ontem = new Date(hoje.getTime() - 86400000);
  if (data.toDateString() === ontem.toDateString()) return `ontem às ${hora}`;
  return `${data.toLocaleDateString('pt-BR', { day: '2-digit', month: '2-digit' })} às ${hora}`;
}

/** Duração curta: "40 s", "12 min", "2 h 5 min", "3 dias". */
export function duracao(s: number | null | undefined) {
  if (s === null || s === undefined || s < 0) return '';
  if (s < 60) return 'menos de 1 min';
  if (s < 3600) return `${Math.round(s / 60)} min`;
  if (s < 86400) {
    const h = Math.floor(s / 3600);
    const m = Math.round((s % 3600) / 60);
    return m ? `${h} h ${m} min` : `${h} h`;
  }
  const d = Math.round(s / 86400);
  return d === 1 ? '1 dia' : `${d} dias`;
}

export function Segmentos<T extends string>({
  valor,
  opcoes,
  mudar,
  rotulo,
}: {
  valor: T;
  opcoes: { valor: T; rotulo: string }[];
  mudar: (v: T) => void;
  rotulo: string;
}) {
  return (
    <div className="pn-segmentos" role="radiogroup" aria-label={rotulo}>
      {opcoes.map((o) => (
        <button key={o.valor} type="button" role="radio" aria-checked={valor === o.valor} className={valor === o.valor ? 'ativo' : ''} onClick={() => mudar(o.valor)}>
          {valor === o.valor && <motion.span layoutId={`seg-${rotulo}`} className="pn-seg-fundo" transition={{ type: 'spring', stiffness: 500, damping: 38 }} />}
          <span className="pn-seg-texto">{o.rotulo}</span>
        </button>
      ))}
    </div>
  );
}

export function Interruptor({ ligado, mudar, children }: { ligado: boolean; mudar: (v: boolean) => void; children: ReactNode }) {
  return (
    <label className="pn-interruptor">
      <button type="button" role="switch" aria-checked={ligado} className={ligado ? 'ligado' : ''} onClick={() => mudar(!ligado)}>
        <motion.span className="pn-bolinha" layout transition={{ type: 'spring', stiffness: 600, damping: 34 }} />
      </button>
      <span>{children}</span>
    </label>
  );
}

/**
 * O código com número de linha. `calor` dá, por linha, quantos alunos
 * erraram ali (a linha fica mais forte quanto mais alunos); `marcas` pinta
 * trechos (em bytes do texto) como semelhantes.
 */
export function Codigo({
  texto,
  calor,
  maximo,
  marcas,
  destaque,
}: {
  texto: string;
  calor?: Map<number, number>;
  maximo?: number;
  marcas?: [number, number][];
  destaque?: number;
}) {
  const linhas = texto.replace(/\n$/, '').split('\n');
  // posição em bytes do começo de cada linha (os trechos vêm em bytes)
  const enc = new TextEncoder();
  const inicio: number[] = [];
  let b = 0;
  for (const l of linhas) {
    inicio.push(b);
    b += enc.encode(l).length + 1;
  }
  const dentro = (i: number) => {
    if (!marcas) return false;
    const a = inicio[i];
    const z = a + enc.encode(linhas[i]).length;
    return marcas.some(([m0, m1]) => m0 < Math.max(z, a + 1) && m1 > a);
  };
  const max = maximo || Math.max(1, ...(calor ? [...calor.values()] : [1]));
  return (
    <pre className="pn-codigo">
      {linhas.map((l, i) => {
        const n = calor?.get(i + 1) || 0;
        const forca = n ? 0.12 + 0.5 * (n / max) : 0;
        return (
          <div
            key={i}
            className={`pn-linha ${dentro(i) ? 'semelhante' : ''} ${destaque === i + 1 ? 'destaque' : ''}`}
            style={n ? ({ '--calor': forca } as React.CSSProperties) : undefined}
          >
            <span className="pn-num">{i + 1}</span>
            <code>{l || ' '}</code>
            {n > 0 && <span className="pn-quantos">{n === 1 ? '1 aluno' : `${n} alunos`}</span>}
          </div>
        );
      })}
    </pre>
  );
}

/** Um pedido à API com carregando, erro e recarregar. */
export function useDados<T>(buscar: () => Promise<T>, chaves: unknown[]) {
  const [dados, setDados] = useState<T | null>(null);
  const [erro, setErro] = useState('');
  const [carregando, setCarregando] = useState(true);
  const [volta, setVolta] = useState(0);
  useEffect(() => {
    let vivo = true;
    setCarregando(true);
    setErro('');
    buscar()
      .then((d) => vivo && setDados(d))
      .catch((e) => vivo && setErro((e as Error).message))
      .finally(() => vivo && setCarregando(false));
    return () => {
      vivo = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...chaves, volta]);
  return {
    dados,
    erro,
    carregando,
    recarregar: () => setVolta((v) => v + 1),
    setDados,
  };
}

/** Link para o editor com o código no teste de mesa. */
export async function linkDoTesteDeMesa(codigo: string, entrada: string, nome: string) {
  const C = (window as any).GandrCompartilhar;
  if (!C) return null;
  const projeto = {
    nome,
    principal: 'resposta.gandr',
    arquivos: [{ nome: 'resposta.gandr', texto: codigo }],
  };
  const frag = await C.fragmentoDoProjeto(projeto, { entrada });
  return `index.html#${frag}&aba=Mesa`;
}

const MOLA = [0.22, 1, 0.36, 1] as const;

/** Leva a outra parte da mesa (as abas antigas não recebem o `ir` da mesa). */
export function irParaParte(parte: string) {
  history.pushState(null, '', `#parte=${parte}`);
  dispatchEvent(new PopStateEvent('popstate'));
  window.scrollTo({ top: 0 });
}

/** Carregando (esqueleto), erro (com Tentar de novo), vazio ou o conteúdo. */
export function Situacao({
  carregando,
  erro,
  vazio,
  tentar,
  esqueleto,
  children,
}: {
  carregando?: boolean;
  erro?: string;
  vazio?: string | false;
  tentar?: () => void;
  esqueleto?: ReactNode;
  children?: ReactNode;
}) {
  if (erro) return <ErroDeCarga mensagem={erro} tentar={tentar} />;
  if (carregando) return <>{esqueleto ?? <Esqueleto linhas={4} />}</>;
  if (vazio) return <Vazio titulo={vazio} />;
  return (
    <motion.div className="pt-conteudo" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.18 }}>
      {children}
    </motion.div>
  );
}

export interface NumeroDoResumo {
  valor: number | null;
  rotulo: ReactNode;
  casas?: number;
  sufixo?: string;
  /** Texto no lugar do número quando o valor é nulo. */
  sem?: string;
  tom?: 'erro' | 'verde' | 'aviso';
}

/** Os números do alto de uma parte, que contam ao chegar e ao mudar. */
export function Resumo({ itens, rotulo }: { itens: NumeroDoResumo[]; rotulo: string }) {
  return (
    <dl className="pt-resumo" aria-label={rotulo}>
      {itens.map((n, k) => (
        <motion.div key={k} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.28, ease: MOLA, delay: k * 0.04 }}>
          <dt>{n.rotulo}</dt>
          <dd className={n.tom ? `pt-tom-${n.tom}` : ''}>{n.valor === null ? <span className="pt-sem">{n.sem ?? 'sem nota'}</span> : <Numero valor={n.valor} casas={n.casas} sufixo={n.sufixo} />}</dd>
        </motion.div>
      ))}
    </dl>
  );
}

export interface ItemDaLista {
  id: string;
  titulo: ReactNode;
  nota?: ReactNode;
  /** Ponto de cor antes do título: prova em andamento, agendada etc. */
  ponto?: 'vivo' | 'agendado' | 'encerrado';
  antes?: ReactNode;
}

/**
 * Lista de escolha (o banco de exercícios, as provas, os pares parecidos): a
 * linha escolhida tem um fundo que desliza até ela; itens entram e saem com
 * a altura animada ao filtrar.
 */
export function ListaDeEscolha({ itens, escolhido, aoEscolher, rotulo, vazio }: { itens: ItemDaLista[]; escolhido: string | null; aoEscolher: (id: string) => void; rotulo: string; vazio?: ReactNode }) {
  const grupo = useId();
  return (
    <ul className="pt-lista" aria-label={rotulo}>
      <AnimatePresence initial={false}>
        {itens.map((i) => {
          const sel = i.id === escolhido;
          return (
            <motion.li key={i.id} layout="position" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }} transition={{ duration: 0.18, ease: MOLA }}>
              <button type="button" className={sel ? 'sel' : ''} aria-current={sel || undefined} onClick={() => aoEscolher(i.id)}>
                {sel && <motion.span layoutId={`pt-lista-${grupo}`} className="pt-lista-fundo" transition={{ type: 'spring', stiffness: 600, damping: 44 }} />}
                {i.antes}
                <span className="pt-lista-texto">
                  <span className="pt-lista-titulo">
                    {i.ponto && <i className={`pt-ponto pt-ponto-${i.ponto}`} aria-hidden />}
                    {i.titulo}
                  </span>
                  {i.nota && <span className="pt-lista-nota">{i.nota}</span>}
                </span>
              </button>
            </motion.li>
          );
        })}
      </AnimatePresence>
      {!itens.length && vazio && <li className="pt-lista-vazia">{vazio}</li>}
    </ul>
  );
}

/** Conteúdo que abre e fecha com a altura animada. */
export function Abre({ aberto, children, className = '' }: { aberto: boolean; children: ReactNode; className?: string }) {
  return (
    <AnimatePresence initial={false}>
      {aberto && (
        <motion.div
          className={`pt-abre ${className}`}
          initial={{ height: 0, opacity: 0 }}
          animate={{ height: 'auto', opacity: 1 }}
          exit={{ height: 0, opacity: 0 }}
          transition={{ duration: 0.22, ease: MOLA }}
        >
          {children}
        </motion.div>
      )}
    </AnimatePresence>
  );
}

/** Bloco com título que abre e fecha (a seta gira), com o corpo de altura animada. */
export function Recolhivel({ titulo, sub, aberto, aoMudar, children }: { titulo: ReactNode; sub?: ReactNode; aberto: boolean; aoMudar: (v: boolean) => void; children: ReactNode }) {
  const id = useId();
  return (
    <section className={`pt-recolhivel ${aberto ? 'aberto' : ''}`}>
      <button type="button" className="pt-recolhivel-topo" aria-expanded={aberto} aria-controls={id} onClick={() => aoMudar(!aberto)}>
        <span className="pt-recolhivel-texto">
          <strong>{titulo}</strong>
          {sub && <span>{sub}</span>}
        </span>
        <motion.span className="pt-recolhivel-seta" animate={{ rotate: aberto ? 180 : 0 }} transition={{ duration: 0.22, ease: MOLA }} aria-hidden>
          <ChevronDown size={16} />
        </motion.span>
      </button>
      <div id={id}>
        <Abre aberto={aberto}>
          <div className="pt-recolhivel-corpo">{children}</div>
        </Abre>
      </div>
    </section>
  );
}

/**
 * O conteúdo de uma célula de tabela que se clica: ocupa a célula inteira,
 * com hover, clique e foco desenhados. Quando `pulso` passa a ter valor (a
 * nota acabou de mudar), a célula acende em verde por um instante.
 */
export function CelulaClicavel({ children, aoClicar, escolhida, rotulo, pulso, expande }: { children: ReactNode; aoClicar: () => void; escolhida?: boolean; rotulo: string; pulso?: string | number; expande?: boolean }) {
  return (
    <button type="button" className={`pt-celula-bt ${escolhida ? 'escolhida' : ''}`} aria-label={rotulo} aria-expanded={expande === undefined ? undefined : expande} onClick={aoClicar}>
      <motion.span
        key={pulso ?? 'parada'}
        className="pt-celula-dentro"
        initial={pulso === undefined ? false : { backgroundColor: 'var(--verde-borda)' }}
        animate={{ backgroundColor: 'rgba(0, 0, 0, 0)' }}
        transition={{ duration: 1.2, ease: 'easeOut' }}
      >
        {children}
      </motion.span>
    </button>
  );
}

/** Um nome que se clica, sublinhado no hover, como os links da mesa. */
export function Link({ children, aoClicar, className = '' }: { children: ReactNode; aoClicar: () => void; className?: string }) {
  return (
    <button type="button" className={`ms-link ${className}`} onClick={aoClicar}>
      {children}
    </button>
  );
}

/** Esqueleto de tabela: cabeçalho e linhas do tamanho da que vai chegar. */
export function EsqueletoDeTabela({ linhas = 6, colunas = 4, resumo }: { linhas?: number; colunas?: number; resumo?: boolean }) {
  return (
    <div className="pt-esqueleto">
      {resumo && <Esqueleto linhas={1} colunas={4} alto={38} />}
      <Esqueleto linhas={1} colunas={2} alto={32} />
      <Esqueleto linhas={linhas} colunas={colunas} alto={18} />
    </div>
  );
}

/** Guarda o valor de um campo de busca e diz se algo bate com o termo, sem acento. */
export function useBusca() {
  const [termo, setTermo] = useState('');
  const limpo = semAcento(termo.trim());
  return { termo, setTermo, bate: (...textos: (string | null | undefined)[]) => !limpo || semAcento(textos.filter(Boolean).join(' ')).includes(limpo) };
}

export const semAcento = (t: string) =>
  t
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();

/**
 * Baixa um arquivo do painel com o aviso de andamento, que vira o certo com
 * o nome do arquivo ou o erro. No app, cancelar a janela de salvar não avisa.
 */
export function useBaixar() {
  const avisar = useAvisos();
  return async (rota: string, nome: string) => {
    const id = avisar({ tipo: 'andamento', texto: `Preparando ${nome}` });
    try {
      const r = await baixar(rota, nome);
      if (r === null) avisar.tirar(id);
      else avisar.trocar(id, { tipo: 'certo', texto: `Baixado: ${nome}` });
    } catch (e) {
      avisar.trocar(id, { tipo: 'erro', texto: String((e as Error).message || e) });
    }
  };
}
