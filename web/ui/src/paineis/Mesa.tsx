// Teste de mesa: a tabela que o aluno faz no papel. Cada linha é uma linha de
// código que mudou alguma variável ou escreveu algo; o valor aparece só onde
// mudou. No modo conferir, o aluno preenche a tabela antes e o editor aponta a
// primeira célula diferente e a linha de código que a mudou.
import { useEffect, useMemo, useRef, useState } from 'react';
import * as Switch from '@radix-ui/react-switch';
import { Table2, Download, CheckCheck, TriangleAlert, ChevronUp, ChevronDown, ArrowRight } from 'lucide-react';
import { useEstado, type CelulaMesa, type LinhaMesa } from '../estado';
import * as c from '../controle';
import { Botao, BotaoIcone } from '../componentes/ui';
import { Vazio } from './comum';
import { Estruturas } from './Estruturas';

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

/** "f.x" é a variável x dentro da função f. */
function partes(coluna: string) {
  const ponto = coluna.lastIndexOf('.');
  return ponto < 0 ? { nome: coluna, funcao: '' } : { nome: coluna.slice(ponto + 1), funcao: coluna.slice(0, ponto) };
}

/** O texto da linha de código, sem o recuo. */
function codigoDaLinha(arquivo: string, linha: number) {
  const nome = arquivo || c.atual()?.principal;
  const texto = nome ? c.textoDe(nome) : '';
  return (texto.split('\n')[linha - 1] ?? '').trim();
}

/** As mudanças de uma linha da tabela, uma por variável (ou por casa do vetor). */
type Mudanca = { alvo: string; funcao: string; antes: string | null; depois: string };
function mudancas(l: LinhaMesa, antes: Map<string, CelulaMesa>): Mudanca[] {
  const lista: Mudanca[] = [];
  for (const v of l.valores) {
    const { nome, funcao } = partes(v.coluna);
    const a = antes.get(v.coluna);
    const g = v.grade;
    const ga = a?.grade;
    if (g && ga && g.tipo === 'vetor' && ga.tipo === 'vetor' && g.itens.length === ga.itens.length) {
      const trocas = g.itens.map((x, k) => (x !== ga.itens[k] ? k : -1)).filter((k) => k >= 0);
      if (trocas.length && trocas.length <= 3) {
        for (const k of trocas) lista.push({ alvo: `${nome}[${k}]`, funcao, antes: ga.itens[k], depois: g.itens[k] });
        continue;
      }
    }
    if (g && ga && g.tipo === 'matriz' && ga.tipo === 'matriz' && g.linhas.length === ga.linhas.length) {
      const trocas: [number, number][] = [];
      g.linhas.forEach((li, i) => li.forEach((x, j) => { if (ga.linhas[i]?.[j] !== x) trocas.push([i, j]); }));
      if (trocas.length && trocas.length <= 3) {
        for (const [i, j] of trocas) lista.push({ alvo: `${nome}[${i}][${j}]`, funcao, antes: ga.linhas[i]?.[j] ?? null, depois: g.linhas[i][j] });
        continue;
      }
    }
    lista.push({ alvo: nome, funcao, antes: a ? a.texto : null, depois: v.texto });
  }
  return lista;
}

/** O passo em foco: a linha de código, o que ela mudou (de quanto para quanto) e o que escreveu. */
function PassoAtual({ linhas, atual, antes, variosArquivos }: { linhas: LinhaMesa[]; atual: number; antes: Map<string, CelulaMesa>[]; variosArquivos: boolean }) {
  const foco = Math.max(0, atual);
  const l = linhas[foco];
  if (!l) return null;
  const lista = mudancas(l, antes[foco]);
  const codigo = codigoDaLinha(l.arquivo, l.linha);
  const ir = (k: number) => linhas[k] && c.irParaLinhaDaMesa(linhas[k]);
  return (
    <section className="mesa-foco" id="mesaFoco" aria-live="polite">
      <div className="mesa-foco-topo">
        <span className="mesa-foco-onde">
          Linha <strong>{l.linha}</strong>
          {variosArquivos && <> de {l.arquivo.replace(/^.*\//, '')}</>}
        </span>
        <span className="mesa-foco-conta" id="mesaFocoConta">
          mudança {(foco + 1).toLocaleString('pt-BR')} de {linhas.length.toLocaleString('pt-BR')}
        </span>
        <BotaoIcone rotulo="Mudança anterior" teclas={['↑']} icone={<ChevronUp size={15} />} onClick={() => ir(foco - 1)} disabled={atual <= 0} id="mesaAnterior" />
        <BotaoIcone rotulo="Próxima mudança" teclas={['↓']} icone={<ChevronDown size={15} />} onClick={() => ir(atual < 0 ? 0 : foco + 1)} disabled={atual >= linhas.length - 1} id="mesaProxima" />
      </div>
      <pre className="mesa-foco-codigo"><code>{codigo || ' '}</code></pre>
      <ul className="mesa-foco-mudancas">
        {lista.map((m) => (
          <li key={m.alvo + m.funcao}>
            <code className="mesa-foco-alvo">{m.alvo}</code>
            {m.funcao && <span className="mesa-funcao-inline">em {m.funcao}</span>}
            {m.antes === null ? (
              <span className="mesa-foco-novo">passa a existir com</span>
            ) : (
              <>
                <code className="mesa-foco-antes">{m.antes}</code>
                <ArrowRight size={13} className="mesa-foco-seta" aria-label="vira" />
              </>
            )}
            <code className="mesa-foco-depois">{m.depois}</code>
          </li>
        ))}
        {l.saida && (
          <li>
            <span className="mesa-foco-novo">escreve</span>
            <code className="mesa-foco-depois">{saidaDaLinha(l)}</code>
          </li>
        )}
      </ul>
    </section>
  );
}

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
  const visto = useEstado((s) => s.passoVisto);
  const vistoAntes = useEstado((s) => s.passoAntes);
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

  // o valor de cada coluna depois de cada linha: a tabela repete o valor que
  // continua (mais claro) e destaca só o que mudou
  const vigentes = useMemo(() => {
    const agora = new Map<string, CelulaMesa>();
    return linhas.map((l) => {
      for (const v of l.valores) agora.set(v.coluna, v);
      return new Map(agora);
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
      if (!esperado) {
        const mantido = i > 0 ? vigentes[i - 1].get(coluna) : undefined;
        if (!mantido) return <td key={coluna} className="mesa-vazia" />;
        return (
          <td key={coluna} className="mesa-mantido" title="não mudou nesta linha">
            {mantido.grade ? <Grade cel={mantido} /> : <code>{mantido.texto}</code>}
          </td>
        );
      }
      const antigo = anteriores[i].get(coluna);
      return (
        <td key={coluna} className="mesa-valor" title={antigo ? `antes: ${antigo.texto}` : 'primeiro valor'}>
          {esperado.grade ? (
            <Grade cel={esperado} antes={antigo} />
          ) : (
            <span className="mesa-troca">
              {antigo && <s className="mesa-antigo">{antigo.texto}</s>}
              <code>{textoEsperado}</code>
            </span>
          )}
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
    <div
      className="painel-mesa"
      id="mesaConteudo"
      onKeyDown={(e) => {
        if (conferindo || (e.target as HTMLElement).closest('input, [role="switch"]')) return;
        const d = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0;
        const alvo = linhas[atual < 0 ? 0 : atual + d];
        if (!d || !alvo) return;
        e.preventDefault();
        e.stopPropagation();
        c.irParaLinhaDaMesa(alvo);
      }}
    >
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

      {!conferindo && linhas.length > 0 && (
        <PassoAtual linhas={linhas} atual={atual} antes={anteriores} variosArquivos={variosArquivos} />
      )}

      {/* as estruturas no passo da linha do tempo, com o que entrou e o que mudou marcado;
          ao conferir ficam escondidas, porque mostrariam as respostas */}
      {!conferindo && Array.isArray(visto?.desenhos) && visto.desenhos.length > 0 && (
        <div className="mesa-estruturas">
          <Estruturas p={visto} ant={vistoAntes} id="mesaEstruturas" titulo="Estruturas neste passo" />
        </div>
      )}

      <div className="mesa-rolagem">
        <table className="mesa-tabela" id="mesaTabela">
          <thead>
            <tr>
              <th scope="col" className="mesa-num">linha</th>
              <th scope="col" className="mesa-codigo">código</th>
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
                  className={`${i === atual && !conferindo ? 'atual' : ''} ${!conferindo && atual >= 0 && i > atual ? 'futura' : ''} ${erro?.passo === l.passo ? 'com-erro' : ''}`}
                  aria-current={i === atual && !conferindo ? 'step' : undefined}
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
                  <td className="mesa-codigo">
                    <code>{codigoDaLinha(l.arquivo, l.linha)}</code>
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
