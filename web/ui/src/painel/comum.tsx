// Peças do painel: números, barras animadas, o código com as linhas
// marcadas e o seletor em segmentos. Tudo nas variáveis do tema do editor.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { animate, motion, useReducedMotion } from 'motion/react';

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

/** Um número que conta do valor anterior até o novo. */
export function Contador({ valor, casas = 0, sufixo = '' }: { valor: number; casas?: number; sufixo?: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const antes = useRef(0);
  const reduzido = useReducedMotion();
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (reduzido) {
      el.textContent = num(valor, casas) + sufixo;
      antes.current = valor;
      return;
    }
    const c = animate(antes.current, valor, {
      duration: 0.9,
      ease: [0.22, 1, 0.36, 1],
      onUpdate: (v) => (el.textContent = num(v, casas) + sufixo),
    });
    antes.current = valor;
    return () => c.stop();
  }, [valor, casas, sufixo, reduzido]);
  return <span ref={ref}>{num(valor, casas) + sufixo}</span>;
}

/** Barra horizontal que cresce da esquerda, com atraso por posição. */
export function Barra({ fracao, ordem = 0, tom = 'verde' }: { fracao: number; ordem?: number; tom?: 'verde' | 'erro' | 'aviso' | 'neutro' }) {
  const f = Math.max(0, Math.min(1, fracao || 0));
  return (
    <span className={`pn-barra pn-barra-${tom}`} aria-hidden>
      <motion.span
        className="pn-barra-cheia"
        initial={{ scaleX: 0 }}
        animate={{ scaleX: f }}
        transition={{
          duration: 0.8,
          delay: 0.06 * ordem,
          ease: [0.22, 1, 0.36, 1],
        }}
      />
    </span>
  );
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

/** Estado de carregamento, erro ou vazio de uma parte do painel. */
export function Situacao({ carregando, erro, vazio, children }: { carregando?: boolean; erro?: string; vazio?: string | false; children?: ReactNode }) {
  if (erro) return <p className="pn-situacao pn-erro">{erro}</p>;
  if (carregando) return <p className="pn-situacao">Carregando...</p>;
  if (vazio) return <p className="pn-situacao">{vazio}</p>;
  return <>{children}</>;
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
