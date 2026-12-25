// A capa da turma: uma imagem enviada pelo professor ou uma capa da galeria do
// Gandr, desenhada a partir de uma estrutura de verdade (a árvore de busca, a
// ordenação no meio do caminho, a busca em largura num grafo...). As capas da
// galeria usam a cor de destaque da turma. O texto por cima fica sobre uma
// faixa escurecida embaixo, legível com qualquer imagem.
import type { CSSProperties, ReactNode } from 'react';

export interface Aparencia {
  logo: string | null;
  logo_escuro: string | null;
  logo_de: 'turma' | 'instituicao' | null;
  capa: { tipo: 'galeria'; galeria: string } | { tipo: 'imagem'; imagem: string } | null;
  capa_imagem: string | null;
  capa_y: number;
  cor: string | null;
  fotos_colegas: boolean;
}

export const GALERIA: { id: string; nome: string }[] = [
  { id: 'arvore', nome: 'Árvore de busca' },
  { id: 'ordenacao', nome: 'Ordenação' },
  { id: 'grafo', nome: 'Busca em largura' },
  { id: 'pilha', nome: 'Pilha de chamadas' },
  { id: 'matriz', nome: 'Tabela da programação dinâmica' },
  { id: 'fila', nome: 'Fila circular' },
];

export const COR_PADRAO = '#1f9e66';

/** As variáveis de cor da turma, para pôr num elemento em volta. */
export function estiloDaCor(cor: string | null | undefined): CSSProperties {
  const c = cor || COR_PADRAO;
  return { ['--turma-cor' as string]: c } as CSSProperties;
}

export function CapaDaTurma({ aparencia, altura, children, className = '', escura }: { aparencia?: Aparencia | null; altura?: number | string; children?: ReactNode; className?: string; escura?: boolean }) {
  const capa = aparencia?.capa;
  const imagem = capa?.tipo === 'imagem' ? capa.imagem : null;
  return (
    <div className={`capa ${imagem ? 'com-imagem' : 'com-galeria'} ${children ? 'com-texto' : ''} ${escura ? 'escura' : ''} ${className}`} style={{ ...estiloDaCor(aparencia?.cor), height: altura }}>
      {imagem ? <img src={imagem} alt="" style={{ objectPosition: `50% ${Math.round((aparencia?.capa_y ?? 0.5) * 100)}%` }} draggable={false} /> : <DesenhoDaGaleria id={capa?.tipo === 'galeria' ? capa.galeria : 'arvore'} centro={!children} />}
      {children && <div className="capa-texto">{children}</div>}
    </div>
  );
}

/**
 * Uma capa da galeria. O desenho cabe inteiro em qualquer formato: o viewBox é a
 * caixa do próprio desenho, encostada à direita e no meio da altura, e o resto
 * da capa fica com a cor de fundo.
 */
export function DesenhoDaGaleria({ id, centro }: { id: string; centro?: boolean }) {
  const [D, caixa] = DESENHOS[id] ?? DESENHOS.arvore;
  return (
    <svg className="capa-desenho" viewBox={caixa.join(' ')} preserveAspectRatio={centro ? 'xMidYMid meet' : 'xMaxYMid meet'} aria-hidden>
      <D />
    </svg>
  );
}

// ----- os desenhos -------------------------------------------------------------------------

/** Árvore de busca com 50, 30, 70, 20, 40, 60, 80, 10, 35, 45, 65 e 90 inseridos nessa ordem. */
function Arvore() {
  type No = { v: number; x: number; y: number; pai?: No };
  const nos: No[] = [];
  const raiz: No = { v: 50, x: 800, y: 70 };
  nos.push(raiz);
  const inserir = (v: number) => {
    let n = raiz;
    let nivel = 1;
    for (;;) {
      const dir = v > n.v;
      const filho = nos.find((x) => x.pai === n && (x.v > n.v) === dir);
      if (!filho) {
        const dx = 190 / 2 ** (nivel - 1);
        const novo = { v, x: n.x + (dir ? dx : -dx), y: n.y + 86, pai: n };
        nos.push(novo);
        return;
      }
      n = filho;
      nivel++;
    }
  };
  [30, 70, 20, 40, 60, 80, 10, 35, 45, 65, 90].forEach(inserir);
  const caminho = new Set([50, 30, 40, 45]);
  return (
    <g>
      {nos
        .filter((n) => n.pai)
        .map((n) => (
          <line key={`l${n.v}`} x1={n.pai!.x} y1={n.pai!.y} x2={n.x} y2={n.y} className={caminho.has(n.v) && caminho.has(n.pai!.v) ? 'capa-traco forte' : 'capa-traco'} />
        ))}
      {nos.map((n) => (
        <g key={n.v} transform={`translate(${n.x} ${n.y})`}>
          <circle r="27" className={caminho.has(n.v) ? 'capa-no forte' : 'capa-no'} />
          <text className={caminho.has(n.v) ? 'capa-valor forte' : 'capa-valor'} textAnchor="middle" dy="7">
            {n.v}
          </text>
        </g>
      ))}
    </g>
  );
}

/** [12, 31, 8, 44, 19, 52, 27, 60, 35, 71, 49, 83] no meio da ordenação por inserção. */
function Ordenacao() {
  const v = [8, 12, 19, 27, 31, 44, 52, 35, 60, 71, 49, 83];
  const lw = 44;
  return (
    <g transform="translate(560 40)">
      {v.map((n, i) => {
        const h = n * 3.6;
        const cls = i === 6 || i === 7 ? 'capa-barra forte' : i < 6 ? 'capa-barra feita' : 'capa-barra';
        return (
          <g key={i} transform={`translate(${i * (lw + 8)} ${320 - h})`}>
            <rect width={lw} height={h} rx="6" className={cls} />
            <text x={lw / 2} y={h - 12} textAnchor="middle" className={i === 6 || i === 7 ? 'capa-valor claro' : 'capa-valor'}>
              {n}
            </text>
          </g>
        );
      })}
      {/* a troca que está acontecendo: o 35 passa para antes do 52 */}
      <path d={`M ${7 * 52 + 22} ${320 - 35 * 3.6 - 12} Q ${6.5 * 52 + 22} ${320 - 52 * 3.6 - 46} ${6 * 52 + 22} ${320 - 52 * 3.6 - 12}`} className="capa-traco forte" fill="none" strokeLinecap="round" />
    </g>
  );
}

/** Busca em largura saindo do vértice A: a cor diz a distância. */
function Grafo() {
  const v: [string, number, number, number][] = [
    ['A', 700, 200, 0],
    ['B', 820, 110, 1],
    ['C', 830, 290, 1],
    ['D', 950, 60, 2],
    ['E', 960, 190, 2],
    ['F', 950, 330, 2],
    ['G', 1080, 120, 3],
    ['H', 1090, 270, 3],
    ['I', 600, 90, 1],
    ['J', 590, 320, 1],
  ];
  const a: [string, string][] = [['A', 'B'], ['A', 'C'], ['A', 'I'], ['A', 'J'], ['B', 'D'], ['B', 'E'], ['C', 'E'], ['C', 'F'], ['D', 'G'], ['E', 'G'], ['E', 'H'], ['F', 'H'], ['I', 'B'], ['J', 'C']];
  const p = Object.fromEntries(v.map(([n, x, y, d]) => [n, { x, y, d }]));
  return (
    <g>
      {a.map(([x, y]) => (
        <line key={x + y} x1={p[x].x} y1={p[x].y} x2={p[y].x} y2={p[y].y} className={p[y].d === p[x].d + 1 ? 'capa-traco forte' : 'capa-traco'} />
      ))}
      {v.map(([n, x, y, d]) => (
        <g key={n} transform={`translate(${x} ${y})`}>
          <circle r="24" className={`capa-no nivel-${d}`} />
          <text textAnchor="middle" dy="7" className={d === 0 ? 'capa-valor claro' : 'capa-valor'}>
            {n}
          </text>
        </g>
      ))}
    </g>
  );
}

/** A pilha de chamadas de fatorial(5) quando chega em fatorial(1). */
function Pilha() {
  const q = ['fatorial(1)', 'fatorial(2)', 'fatorial(3)', 'fatorial(4)', 'fatorial(5)', 'principal()'];
  return (
    <g transform="translate(760 26)">
      {q.map((t, i) => (
        <g key={t} transform={`translate(${i * 10} ${i * 58})`}>
          <rect width="300" height="48" rx="10" className={i === 0 ? 'capa-barra forte' : 'capa-caixa'} />
          <text x="20" y="31" className={i === 0 ? 'capa-valor claro' : 'capa-valor'}>
            {t}
          </text>
          <text x="280" y="31" textAnchor="end" className={i === 0 ? 'capa-valor claro' : 'capa-valor fraco'}>
            {i === 0 ? 'devolve 1' : i < 5 ? `n = ${i + 1}` : ''}
          </text>
        </g>
      ))}
    </g>
  );
}

/** A tabela da maior subsequência comum de GANDR e GRANDE, com o caminho de volta. */
function Matriz() {
  const a = 'GANDR';
  const b = 'GRANDE';
  const t = Array.from({ length: a.length + 1 }, () => Array(b.length + 1).fill(0));
  for (let i = 1; i <= a.length; i++) for (let j = 1; j <= b.length; j++) t[i][j] = a[i - 1] === b[j - 1] ? t[i - 1][j - 1] + 1 : Math.max(t[i - 1][j], t[i][j - 1]);
  const volta = new Set<string>();
  let i = a.length,
    j = b.length;
  while (i > 0 && j > 0) {
    volta.add(`${i},${j}`);
    if (a[i - 1] === b[j - 1]) (i--, j--);
    else if (t[i - 1][j] >= t[i][j - 1]) i--;
    else j--;
  }
  const c = 50;
  return (
    <g transform="translate(720 34)">
      {b.split('').map((l, k) => (
        <text key={`b${k}`} x={(k + 2) * c + c / 2} y={c / 2 + 8} textAnchor="middle" className="capa-valor fraco">
          {l}
        </text>
      ))}
      {a.split('').map((l, k) => (
        <text key={`a${k}`} x={c / 2} y={(k + 2) * c + c / 2 + 8} textAnchor="middle" className="capa-valor fraco">
          {l}
        </text>
      ))}
      {t.map((linha, x) =>
        linha.map((v, y) => (
          <g key={`${x},${y}`} transform={`translate(${(y + 1) * c} ${(x + 1) * c})`}>
            <rect width={c - 4} height={c - 4} rx="7" className={volta.has(`${x},${y}`) ? 'capa-barra forte' : 'capa-caixa'} />
            <text x={(c - 4) / 2} y={(c - 4) / 2 + 7} textAnchor="middle" className={volta.has(`${x},${y}`) ? 'capa-valor claro' : 'capa-valor'}>
              {v}
            </text>
          </g>
        )),
      )}
    </g>
  );
}

/** Fila circular de 8 posições com início em 2 e fim em 6. */
function Fila() {
  const cx = 930,
    cy = 200,
    r = 130;
  const vals = ['', '', '14', '23', '7', '41', '', ''];
  return (
    <g>
      {vals.map((v, k) => {
        const a0 = (k / 8) * Math.PI * 2 - Math.PI / 2;
        const a1 = ((k + 1) / 8) * Math.PI * 2 - Math.PI / 2 - 0.05;
        const p = (a: number, rr: number) => `${cx + Math.cos(a) * rr} ${cy + Math.sin(a) * rr}`;
        const d = `M ${p(a0, r)} A ${r} ${r} 0 0 1 ${p(a1, r)} L ${p(a1, r - 62)} A ${r - 62} ${r - 62} 0 0 0 ${p(a0, r - 62)} Z`;
        const meio = (a0 + a1) / 2;
        return (
          <g key={k}>
            <path d={d} className={v ? (k === 2 ? 'capa-barra forte' : 'capa-barra') : 'capa-caixa'} />
            {v && (
              <text x={cx + Math.cos(meio) * (r - 31)} y={cy + Math.sin(meio) * (r - 31) + 7} textAnchor="middle" className={k === 2 ? 'capa-valor claro' : 'capa-valor'}>
                {v}
              </text>
            )}
          </g>
        );
      })}
      <text x={cx} y={cy - 6} textAnchor="middle" className="capa-valor fraco">
        início 2
      </text>
      <text x={cx} y={cy + 22} textAnchor="middle" className="capa-valor fraco">
        fim 6
      </text>
    </g>
  );
}

/** Cada desenho com a sua caixa (x, y, largura, altura), já com a margem. */
const DESENHOS: Record<string, [() => ReactNode, [number, number, number, number]]> = {
  arvore: [Arvore, [420, 28, 760, 342]],
  ordenacao: [Ordenacao, [540, 46, 656, 326]],
  grafo: [Grafo, [546, 22, 588, 346]],
  pilha: [Pilha, [740, 12, 390, 366]],
  matriz: [Matriz, [700, 14, 436, 380]],
  fila: [Fila, [776, 46, 308, 308]],
};

/** A logo da turma no tema da página: a versão escura no tema escuro, quando há. */
export function LogoDaTurma({ aparencia, altura = 28, className = '' }: { aparencia?: Aparencia | null; altura?: number; className?: string }) {
  if (!aparencia?.logo) return null;
  return (
    <span className={`logo-turma ${className}`} style={{ height: altura }}>
      <img className="logo-claro" src={aparencia.logo} alt="" draggable={false} />
      <img className="logo-escuro" src={aparencia.logo_escuro ?? aparencia.logo} alt="" draggable={false} />
    </span>
  );
}
