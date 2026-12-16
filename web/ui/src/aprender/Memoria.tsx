// Memória no fim de um programa do Aprender: as variáveis à esquerda e os objetos (vetores, instâncias)
// à direita, com uma seta de cada referência até o objeto. Duas variáveis apontando para o mesmo objeto
// ficam com duas setas no mesmo lugar, que é o que o texto quer mostrar.
import { motion } from 'motion/react';
import { useMovimentoReduzido } from '../movimento';
import type { Retrato, Valor, Objeto } from './trabalho';

const LETRA = 7.4; // largura média de um caractere do mono a 12px
const LINHA = 28;
const VAO = 10;
const COL = 96; // espaço entre as variáveis e os objetos

const larg = (s: string) => s.length * LETRA;
const textoDe = (v: Valor) => (v.ref !== undefined ? '' : v.texto ?? '');

interface Caixa {
  id: string;
  obj: Objeto;
  x: number;
  y: number;
  w: number;
  h: number;
  /** Centro vertical de cada campo (ou célula), pelo nome. */
  saidas: { chave: string; x: number; y: number; ref: number }[];
}

function medir(id: string, obj: Objeto): Omit<Caixa, 'x' | 'y' | 'saidas'> & { celulas?: number[] } {
  if (obj.itens) {
    const celulas = obj.itens.map((v) => Math.max(30, larg(textoDe(v)) + 18));
    return { id, obj, w: Math.max(larg(obj.tipo) + 4, celulas.reduce((a, b) => a + b, 0)), h: 18 + LINHA + 16, celulas };
  }
  const campos = Object.entries(obj.campos ?? {});
  const nomes = Math.max(0, ...campos.map(([n]) => larg(n)));
  const valores = Math.max(24, ...campos.map(([, v]) => larg(textoDe(v))));
  const w = Math.max(larg(obj.classe ?? obj.tipo) + 28, nomes + valores + 44);
  return { id, obj, w, h: LINHA + campos.length * LINHA + 4 };
}

export function DesenhoMemoria({ retrato }: { retrato: Retrato }) {
  const reduzido = useMovimentoReduzido();
  const vars = [...retrato.globais, ...retrato.quadros.flatMap((q) => q.variaveis)];
  const largNome = Math.max(40, ...vars.map((v) => larg(v.nome)));
  const largValor = Math.max(36, ...vars.map((v) => larg(textoDe(v.valor)) + 16));
  const xValor = largNome + 12;
  const larguraVars = xValor + largValor;

  // objetos na ordem em que as variáveis chegam a eles, depois os que só outros objetos alcançam
  const ordem: string[] = [];
  const visitar = (ref: number | undefined) => {
    if (ref === undefined) return;
    const k = String(ref);
    if (ordem.includes(k) || !retrato.montao[k]) return;
    ordem.push(k);
  };
  vars.forEach((v) => visitar(v.valor.ref));
  for (let i = 0; i < ordem.length; i++) {
    const o = retrato.montao[ordem[i]];
    Object.values(o.campos ?? {}).forEach((v) => visitar(v.ref));
    (o.itens ?? []).forEach((v) => visitar(v.ref));
  }

  const x0 = larguraVars + COL;
  const caixas: Caixa[] = [];
  const celulasDe = new Map<string, number[]>();
  let y = 0;
  for (const id of ordem) {
    const m = medir(id, retrato.montao[id]);
    if (m.celulas) celulasDe.set(id, m.celulas);
    const c: Caixa = { id, obj: m.obj, w: m.w, h: m.h, x: x0, y, saidas: [] };
    if (m.obj.itens) {
      let cx = x0;
      m.obj.itens.forEach((v, i) => {
        const cw = m.celulas![i];
        if (v.ref !== undefined) c.saidas.push({ chave: String(i), x: cx + cw / 2, y: y + 18 + LINHA / 2, ref: v.ref });
        cx += cw;
      });
    } else {
      Object.entries(m.obj.campos ?? {}).forEach(([n, v], i) => {
        if (v.ref !== undefined) c.saidas.push({ chave: n, x: x0 + m.w - 18, y: y + LINHA + i * LINHA + LINHA / 2, ref: v.ref });
      });
    }
    caixas.push(c);
    y += m.h + 22;
  }
  const altVars = vars.length * (LINHA + VAO);
  const largura = Math.max(larguraVars, x0 + Math.max(0, ...caixas.map((c) => c.w)) + 70);
  const altura = Math.max(altVars, y) + 8;
  const porId = new Map(caixas.map((c) => [c.id, c]));

  const setas: { d: string; chave: string }[] = [];
  vars.forEach((v, i) => {
    const alvo = v.valor.ref !== undefined ? porId.get(String(v.valor.ref)) : undefined;
    if (!alvo) return;
    const sx = xValor + largValor / 2;
    const sy = i * (LINHA + VAO) + LINHA / 2;
    const ty = alvo.obj.itens ? alvo.y + 18 + LINHA / 2 : alvo.y + LINHA / 2;
    const tx = alvo.x - 3;
    setas.push({ chave: `v${i}`, d: `M ${sx} ${sy} C ${sx + 60} ${sy}, ${tx - 60} ${ty}, ${tx} ${ty}` });
  });
  for (const c of caixas) {
    for (const s of c.saidas) {
      const alvo = porId.get(String(s.ref));
      if (!alvo) continue;
      const tx = alvo.x + alvo.w + 3;
      const ty = alvo.obj.itens ? alvo.y + 18 + LINHA / 2 : alvo.y + LINHA / 2;
      const sx = c.obj.itens ? s.x : s.x;
      const lado = Math.max(c.x + c.w, alvo.x + alvo.w) + 46;
      setas.push({ chave: `${c.id}.${s.chave}`, d: `M ${sx} ${s.y} C ${lado} ${s.y}, ${lado} ${ty}, ${tx} ${ty}` });
    }
  }

  const desenho = (i: number) =>
    reduzido ? {} : { initial: { pathLength: 0, opacity: 0 }, animate: { pathLength: 1, opacity: 1 }, transition: { duration: 0.5, delay: 0.15 + i * 0.08, ease: [0.22, 1, 0.36, 1] as const } };

  return (
    <svg className="ap-memoria" viewBox={`-2 -2 ${largura + 4} ${altura + 4}`} width={largura + 4} height={altura + 4} role="img" aria-label="Memória no fim do programa">
      <defs>
        <marker id="ap-ponta" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
          <path d="M0 0 L10 5 L0 10 z" className="ap-mem-ponta" />
        </marker>
      </defs>
      {vars.map((v, i) => {
        const yy = i * (LINHA + VAO);
        const ref = v.valor.ref !== undefined;
        const nulo = v.valor.tipo === 'nulo';
        return (
          <g key={`${v.nome}${i}`}>
            <text x={largNome} y={yy + LINHA / 2} className="ap-mem-nome" textAnchor="end" dominantBaseline="central">{v.nome}</text>
            <rect x={xValor} y={yy} width={largValor} height={LINHA} rx={6} className="ap-mem-caixa" />
            {ref ? (
              <circle cx={xValor + largValor / 2} cy={yy + LINHA / 2} r={3.5} className="ap-mem-ponto" />
            ) : (
              <text x={xValor + 8} y={yy + LINHA / 2} className={nulo ? 'ap-mem-nulo' : 'ap-mem-valor'} dominantBaseline="central">{textoDe(v.valor)}</text>
            )}
          </g>
        );
      })}
      {caixas.map((c) => {
        if (c.obj.itens) {
          const cel = celulasDe.get(c.id)!;
          let cx = c.x;
          return (
            <g key={c.id}>
              <text x={c.x} y={c.y + 8} className="ap-mem-tipo" dominantBaseline="central">{c.obj.tipo}</text>
              {c.obj.itens.map((v, i) => {
                const x = cx;
                cx += cel[i];
                return (
                  <g key={i}>
                    <rect x={x} y={c.y + 18} width={cel[i]} height={LINHA} className="ap-mem-celula" />
                    {v.ref !== undefined ? (
                      <circle cx={x + cel[i] / 2} cy={c.y + 18 + LINHA / 2} r={3.5} className="ap-mem-ponto" />
                    ) : (
                      <text x={x + cel[i] / 2} y={c.y + 18 + LINHA / 2} className="ap-mem-valor" textAnchor="middle" dominantBaseline="central">{textoDe(v)}</text>
                    )}
                    <text x={x + cel[i] / 2} y={c.y + 18 + LINHA + 9} className="ap-mem-indice" textAnchor="middle" dominantBaseline="central">{i}</text>
                  </g>
                );
              })}
            </g>
          );
        }
        const campos = Object.entries(c.obj.campos ?? {});
        return (
          <g key={c.id}>
            <rect x={c.x} y={c.y} width={c.w} height={c.h} rx={8} className="ap-mem-caixa" />
            <text x={c.x + 12} y={c.y + LINHA / 2 + 1} className="ap-mem-classe" dominantBaseline="central">{c.obj.classe ?? c.obj.tipo}</text>
            {campos.map(([n, v], i) => {
              const yy = c.y + LINHA + i * LINHA;
              return (
                <g key={n}>
                  <line x1={c.x} x2={c.x + c.w} y1={yy} y2={yy} className="ap-mem-divisa" />
                  <text x={c.x + 12} y={yy + LINHA / 2} className="ap-mem-campo" dominantBaseline="central">{n}</text>
                  {v.ref !== undefined ? (
                    <circle cx={c.x + c.w - 18} cy={yy + LINHA / 2} r={3.5} className="ap-mem-ponto" />
                  ) : (
                    <text x={c.x + c.w - 12} y={yy + LINHA / 2} className={v.tipo === 'nulo' ? 'ap-mem-nulo' : 'ap-mem-valor'} textAnchor="end" dominantBaseline="central">{textoDe(v)}</text>
                  )}
                </g>
              );
            })}
          </g>
        );
      })}
      {setas.map((s, i) => (
        <motion.path key={s.chave} d={s.d} className="ap-mem-seta" markerEnd="url(#ap-ponta)" {...desenho(i)} />
      ))}
    </svg>
  );
}
