// Teste de mesa: a tabela que o aluno faz no papel. Cada linha é uma linha de
// código que mudou alguma variável ou escreveu algo; o valor aparece só onde
// mudou. No modo conferir, o aluno preenche a tabela antes e o editor aponta a
// primeira célula diferente e a linha de código que a mudou.
import { useEffect, useMemo, useRef, useState } from 'react';
import * as Switch from '@radix-ui/react-switch';
import { Table2, Download, CheckCheck, TriangleAlert } from 'lucide-react';
import { useEstado, type CelulaMesa, type LinhaMesa } from '../estado';
import * as c from '../controle';
import { Botao } from '../componentes/ui';
import { Vazio } from './comum';

/** Linhas que o modo conferir pede para preencher. */
const LINHAS_CONFERIR = 40;
const SAIDA = '\u0000saida';

type Erro = { chave: string; passo: number; coluna: string; vazio: boolean };

function semAspas(t: string) {
  return /^(".*"|'.*')$/s.test(t) ? t.slice(1, -1) : t;
}

/** A resposta do aluno vale se só mudam espaços, aspas ou a forma do número. */
export function mesmoValor(esperado: string, digitado: string) {
  const a = semAspas(esperado.trim()).replace(/\s+/g, '');
  const b = semAspas(digitado.trim()).replace(/\s+/g, '');
  if (a === b) return true;
  if (a.toLowerCase() === b.toLowerCase() && /^(verdadeiro|falso|nulo)$/i.test(a)) return true;
  const na = Number(a.replace(',', '.'));
  const nb = Number(b.replace(',', '.'));
  return a !== '' && b !== '' && Number.isFinite(na) && Number.isFinite(nb) && na === nb;
}

const chaveDe = (passo: number, coluna: string) => `${passo}|${coluna}`;
const saidaDaLinha = (l: LinhaMesa) => l.saida.replace(/\n$/, '');

function Cabecalho({ coluna }: { coluna: string }) {
  const ponto = coluna.lastIndexOf('.');
  if (ponto < 0) return <th scope="col">{coluna}</th>;
  return (
    <th scope="col">
      {coluna.slice(ponto + 1)}
      <span className="mesa-funcao">em {coluna.slice(0, ponto)}</span>
    </th>
  );
}

function Grade({ cel, antes }: { cel: CelulaMesa; antes?: CelulaMesa }) {
  const g = cel.grade!;
  if (g.tipo === 'vetor') {
    const velhos = antes?.grade?.tipo === 'vetor' ? antes.grade.itens : null;
    return (
      <span className="mesa-vetor" aria-label={cel.texto}>
        {g.itens.map((x, k) => (
          <span key={k} className={`mesa-casa ${velhos && velhos[k] !== x ? 'mudou' : ''}`}>
            <span className="mesa-indice">{k}</span>
            {x}
          </span>
        ))}
      </span>
    );
  }
  const velhas = antes?.grade?.tipo === 'matriz' ? antes.grade.linhas : null;
  const largura = Math.max(1, ...g.linhas.map((l) => l.length));
  return (
    <span className="mesa-matriz" style={{ gridTemplateColumns: `repeat(${largura}, auto)` }} aria-label={cel.texto}>
      {g.linhas.flatMap((l, i) =>
        Array.from({ length: largura }, (_, j) => (
          <span key={`${i}:${j}`} className={`mesa-casa ${velhas && velhas[i]?.[j] !== l[j] ? 'mudou' : ''}`}>
            {l[j] ?? ''}
          </span>
        )),
      )}
    </span>
  );
}

export function Mesa() {
  const rastro = useEstado((s) => s.rastro);
  const mesa = useEstado((s) => s.mesa);
  const passo = useEstado((s) => s.passo);
  const rodando = useEstado((s) => s.rodando);
  const aviso = useEstado((s) => s.avisoRastro);
  const [conferindo, setConferindo] = useState(false);
  const [respostas, setRespostas] = useState<Record<string, string>>({});
  const [erro, setErro] = useState<Erro | null>(null);
  const [certo, setCerto] = useState(false);
  const [revelar, setRevelar] = useState(false);
  const fim = useRef<HTMLDivElement>(null);
  const corpo = useRef<HTMLTableSectionElement>(null);

  // gravação nova: o que o aluno preencheu era de outro programa
  const id = rastro?.id;
  useEffect(() => {
    setRespostas({});
    setErro(null);
    setCerto(false);
    setRevelar(false);
  }, [id]);

  useEffect(() => {
    if (rastro && (!mesa || mesa.rastro !== rastro.id)) void c.carregarMesa();
  }, [rastro, mesa]);

  // carrega mais linhas quando o fim da tabela aparece
  useEffect(() => {
    const el = fim.current;
    if (!el || conferindo || typeof IntersectionObserver !== 'function') return;
    const io = new IntersectionObserver((es) => {
      if (es.some((e) => e.isIntersecting)) void c.carregarMesa(true);
    });
    io.observe(el);
    return () => io.disconnect();
  }, [mesa?.linhas.length, conferindo]);

  const linhas = mesa && rastro && mesa.rastro === rastro.id ? mesa.linhas : [];
  const visiveis = conferindo ? linhas.slice(0, LINHAS_CONFERIR) : linhas;

  // o valor anterior de cada coluna, para destacar a casa do vetor que mudou
  const anteriores = useMemo(() => {
    const ultimo = new Map<string, CelulaMesa>();
    return linhas.map((l) => {
      const antes = new Map<string, CelulaMesa>();
      for (const v of l.valores) {
        const a = ultimo.get(v.coluna);
        if (a) antes.set(v.coluna, a);
        ultimo.set(v.coluna, v);
      }
      return antes;
    });
  }, [linhas]);

  // a linha da tabela do passo atual da linha do tempo
  const atual = useMemo(() => {
    let k = -1;
    for (let i = 0; i < linhas.length && linhas[i].passo <= passo; i++) k = i;
    return k;
  }, [linhas, passo]);

  useEffect(() => {
    if (conferindo || atual < 0) return;
    corpo.current?.querySelector<HTMLElement>(`tr[data-i="${atual}"]`)?.scrollIntoView?.({ block: 'nearest' });
  }, [atual, conferindo]);

  if (!rastro || !rastro.gravados) {
    return (
      <div className="painel-mesa" id="mesaVazia">
        <Vazio icone={<Table2 size={22} />} titulo="Faça o teste de mesa do programa">
          <p>Cada linha da tabela mostra o que uma linha de código mudou. No modo conferir, você preenche antes e o editor aponta o primeiro valor diferente.</p>
          <Botao variante="primario" id="btMesaVazia" icone={<Table2 size={15} />} onClick={c.passoAPasso} disabled={rodando}>
            Gravar e montar a tabela
          </Botao>
        </Vazio>
      </div>
    );
  }

  const colunas = mesa?.colunas || [];
  // com passos em mais de um arquivo (a biblioteca, um módulo do projeto),
  // cada linha diz de que arquivo é
  const variosArquivos = new Set(linhas.map((l) => l.arquivo)).size > 1;
  const nomeCurto = (a: string) => a.replace(/^.*\//, '').replace(/\.gandr$/, '');
  const temSaida = linhas.some((l) => l.saida);

  const conferir = () => {
    setRevelar(false);
    for (const l of visiveis) {
      const celulas: [string, string][] = l.valores.map((v) => [v.coluna, v.texto]);
      if (l.saida) celulas.push([SAIDA, saidaDaLinha(l)]);
      for (const [coluna, esperado] of celulas) {
        const chave = chaveDe(l.passo, coluna);
        const digitado = respostas[chave] ?? '';
        if (!digitado.trim() || !mesmoValor(esperado, digitado)) {
          setErro({ chave, passo: l.passo, coluna, vazio: !digitado.trim() });
          setCerto(false);
          c.irParaLinhaDaMesa(l);
          return;
        }
      }
    }
    setErro(null);
    setCerto(true);
  };

  const linhaDoErro = erro ? visiveis.find((l) => l.passo === erro.passo) : null;
  const nomeDoErro = erro ? (erro.coluna === SAIDA ? 'a saída' : erro.coluna) : '';
  const fmt = (x: number) => x.toLocaleString('pt-BR');

  const celula = (l: LinhaMesa, i: number, coluna: string, esperado: CelulaMesa | null, textoEsperado: string) => {
    const chave = chaveDe(l.passo, coluna);
    if (!conferindo) {
      if (!esperado) return <td key={coluna} className="mesa-vazia" />;
      return (
        <td key={coluna} className="mesa-valor">
          {esperado.grade ? <Grade cel={esperado} antes={anteriores[i].get(coluna)} /> : <code>{textoEsperado}</code>}
        </td>
      );
    }
    if (!esperado && coluna !== SAIDA) return <td key={coluna} className="mesa-vazia" />;
    if (coluna === SAIDA && !l.saida) return <td key={coluna} className="mesa-vazia" />;
    const errado = erro?.chave === chave;
    const conferido = erro ? visiveis.indexOf(l) < visiveis.findIndex((x) => x.passo === erro.passo) : certo;
    return (
      <td key={coluna} className={`mesa-entrada ${errado ? 'errada' : ''} ${conferido && !errado ? 'conferida' : ''}`}>
        <input
          aria-label={`${coluna === SAIDA ? 'saída' : coluna} depois da linha ${l.linha}`}
          value={respostas[chave] ?? ''}
          spellCheck={false}
          onChange={(e) => {
            setRespostas({ ...respostas, [chave]: e.target.value });
            if (certo) setCerto(false);
          }}
        />
        {errado && revelar && <code className="mesa-resposta">{textoEsperado}</code>}
      </td>
    );
  };

  return (
    <div className="painel-mesa" id="mesaConteudo">
      <div className="mesa-barra">
        <span className="mesa-conta" id="mesaConta">
          {conferindo
            ? `Preencha as ${fmt(visiveis.length)} primeiras linhas`
            : `${fmt(linhas.length)}${mesa?.proximo !== null ? '+' : ''} ${linhas.length === 1 ? 'linha' : 'linhas'} em ${fmt(rastro.gravados)} passos`}
        </span>
        <label className="mesa-modo">
          <Switch.Root
            className="chave"
            id="mesaConferir"
            checked={conferindo}
            onCheckedChange={(v) => {
              setConferindo(v);
              setErro(null);
              setCerto(false);
            }}
          >
            <Switch.Thumb className="chave-bola" />
          </Switch.Root>
          Conferir
        </label>
        {conferindo ? (
          <Botao variante="primario" tamanho="p" id="btConferir" icone={<CheckCheck size={14} />} onClick={conferir}>
            Conferir respostas
          </Botao>
        ) : (
          <Botao tamanho="p" id="btExportarMesa" icone={<Download size={14} />} onClick={c.exportarMesa}>
            Exportar CSV
          </Botao>
        )}
      </div>

      {aviso && (
        <p className="aviso-memoria" id="mesaAviso">
          <TriangleAlert size={14} /> {aviso}
        </p>
      )}
      {conferindo && erro && linhaDoErro && (
        <div className="mesa-veredito errado" id="mesaVeredito" role="status">
          <span>
            {erro.vazio ? `Falta ${nomeDoErro} depois da linha ${linhaDoErro.linha}.` : `Linha ${linhaDoErro.linha} do código: ${nomeDoErro} não fica com esse valor.`} A linha está marcada no editor.
          </span>
          {!erro.vazio && (
            <button type="button" className="mesa-revelar" onClick={() => setRevelar(!revelar)}>
              {revelar ? 'Esconder resposta' : 'Mostrar resposta'}
            </button>
          )}
        </div>
      )}
      {conferindo && certo && (
        <div className="mesa-veredito certo" id="mesaVeredito" role="status">
          Tudo certo nas {fmt(visiveis.length)} linhas.
        </div>
      )}

      <div className="mesa-rolagem">
        <table className="mesa-tabela" id="mesaTabela">
          <thead>
            <tr>
              <th scope="col" className="mesa-num">linha</th>
              {colunas.map((col) => (
                <Cabecalho key={col} coluna={col} />
              ))}
              {temSaida && <th scope="col">saída</th>}
            </tr>
          </thead>
          <tbody ref={corpo}>
            {visiveis.map((l, i) => {
              const porColuna = new Map(l.valores.map((v) => [v.coluna, v]));
              return (
                <tr
                  key={l.passo}
                  data-i={i}
                  className={`${i === atual && !conferindo ? 'atual' : ''} ${erro?.passo === l.passo ? 'com-erro' : ''}`}
                  onClick={(e) => {
                    if ((e.target as HTMLElement).closest('input, button')) return;
                    c.irParaLinhaDaMesa(l);
                  }}
                >
                  <td className="mesa-num">
                    <button type="button" className="mesa-ir" onClick={() => c.irParaLinhaDaMesa(l)} aria-label={`Ir para a linha ${l.linha}${variosArquivos ? ` de ${l.arquivo}` : ''}, passo ${l.passo}`}>
                      {l.linha}
                      {variosArquivos && <span className="mesa-arquivo">{nomeCurto(l.arquivo)}</span>}
                    </button>
                  </td>
                  {colunas.map((col) => {
                    const v = porColuna.get(col) ?? null;
                    return celula(l, i, col, v, v?.texto ?? '');
                  })}
                  {temSaida && (conferindo ? celula(l, i, SAIDA, null, saidaDaLinha(l)) : <td className="mesa-saida">{l.saida ? <pre>{saidaDaLinha(l)}</pre> : null}</td>)}
                </tr>
              );
            })}
          </tbody>
        </table>
        {!conferindo && mesa && mesa.proximo !== null && linhas.length < c.MAXIMO_LINHAS_MESA && (
          <div ref={fim} className="mesa-mais">
            <Botao tamanho="p" carregando={mesa.carregando} onClick={() => c.carregarMesa(true)}>
              Carregar mais linhas
            </Botao>
          </div>
        )}
        {!conferindo && linhas.length >= c.MAXIMO_LINHAS_MESA && (
          <p className="mesa-nota">A tabela mostra as primeiras {fmt(c.MAXIMO_LINHAS_MESA)} linhas. O CSV traz o resto.</p>
        )}
        {!linhas.length && mesa && !mesa.carregando && mesa.proximo === null && <p className="mesa-nota">Nenhuma variável mudou e nada foi escrito.</p>}
      </div>
    </div>
  );
}
