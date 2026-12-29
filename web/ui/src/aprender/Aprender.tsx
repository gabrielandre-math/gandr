// Aprender gandr.: os tópicos da linguagem num leitor de tela cheia, por cima do editor. Índice das
// partes à esquerda, o texto no meio, "Nesta página" à direita em telas largas. Busca sem acento com
// "/". Cada programa roda ali mesmo ou abre no editor. O livro inteiro também abre aqui.
import { MascoteAqui } from '../explicar/mascotes/Aqui';
import { Fragment, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { ArrowLeft, ArrowRight, ChevronRight, Search, BookOpen } from 'lucide-react';
import { TOPICOS, carregarLivro } from './fontes';
import { buscar, normalizar, partes, pedacos, type Achado, type Bloco, type Pedaco, type Topico } from './conteudo';
import { useAprender, irPara, fecharAprender } from './estado';
import { TrechoGandr } from './TrechoGandr';
import { Logo } from '../componentes/Topo';
import { useTelefone } from '../telefone';
import { Botao } from '../componentes/ui';
import { ExerciciosDoCapitulo, PaginaExercicios } from './Exercicios';

// ----- texto corrido ---------------------------------------------------------------------------

function destinoInterno(destino: string) {
  const m = destino.match(/^(?:\.\.\/livro\/|\.\/)?([\w-]+)\.md(?:#([\w-]+))?$/);
  if (!m) return null;
  const doLivro = TOPICOS.every((t) => t.id !== m[1]);
  return { pagina: doLivro ? `livro/${m[1]}` : m[1], secao: m[2] ?? '' };
}

function Texto({ s }: { s: string }) {
  const render = (ps: Pedaco[]): ReactNode =>
    ps.map((p, i) => {
      if (p.tipo === 'texto') return <Fragment key={i}>{p.texto}</Fragment>;
      if (p.tipo === 'codigo') return <code key={i} className="ap-cod">{p.texto}</code>;
      if (p.tipo === 'forte') return <strong key={i}>{render(p.filhos)}</strong>;
      if (p.tipo === 'enfase') return <em key={i}>{render(p.filhos)}</em>;
      const interno = destinoInterno(p.destino);
      if (interno)
        return (
          <button key={i} type="button" className="ap-link" onClick={() => irPara(interno.pagina, interno.secao)}>
            {render(p.filhos)}
          </button>
        );
      if (/^https?:\/\//.test(p.destino))
        return (
          <a key={i} className="ap-link" href={p.destino} target="_blank" rel="noopener noreferrer">
            {render(p.filhos)}
          </a>
        );
      return <Fragment key={i}>{render(p.filhos)}</Fragment>;
    });
  return <>{render(pedacos(s))}</>;
}

function Blocos({ topico }: { topico: Topico }) {
  return (
    <>
      {topico.blocos.map((b: Bloco, i) => {
        switch (b.tipo) {
          case 'titulo':
            return b.nivel === 2 ? (
              <h2 key={i} id={`ap-${b.id}`} data-secao={b.id}>
                <Texto s={b.texto} />
              </h2>
            ) : (
              <h3 key={i} id={`ap-${b.id}`}>
                <Texto s={b.texto} />
              </h3>
            );
          case 'paragrafo':
            return (
              <p key={i}>
                <Texto s={b.texto} />
              </p>
            );
          case 'nota':
            return (
              <aside key={i} className="ap-nota">
                <Texto s={b.texto} />
              </aside>
            );
          case 'lista': {
            const Tag = b.ordenada ? 'ol' : 'ul';
            return (
              <Tag key={i} className="ap-lista">
                {b.itens.map((it, j) => (
                  <li key={j}>
                    <Texto s={it} />
                  </li>
                ))}
              </Tag>
            );
          }
          case 'tabela':
            return (
              <div key={i} className="ap-tabela" tabIndex={0}>
                <table>
                  <thead>
                    <tr>
                      {b.cabecalho.map((c, j) => (
                        <th key={j}>
                          <Texto s={c} />
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {b.linhas.map((l, j) => (
                      <tr key={j}>
                        {l.map((c, k) => (
                          <td key={k}>
                            <Texto s={c} />
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            );
          case 'trecho':
            return <TrechoGandr key={i} trecho={b.trecho} titulo={topico.titulo} />;
          case 'codigo':
            return (
              <pre key={i} className="ap-codigo ap-codigo-texto" tabIndex={0}>
                <code>{b.codigo}</code>
              </pre>
            );
        }
      })}
    </>
  );
}

// ----- busca -----------------------------------------------------------------------------------

function Marcado({ texto, termo }: { texto: string; termo: string }) {
  const t = normalizar(termo.trim().split(/\s+/)[0] || '');
  if (!t) return <>{texto}</>;
  const n = normalizar(texto);
  const p = n.indexOf(t);
  if (p < 0) return <>{texto}</>;
  return (
    <>
      {texto.slice(0, p)}
      <mark>{texto.slice(p, p + t.length)}</mark>
      {texto.slice(p + t.length)}
    </>
  );
}

function Busca({ topicos, campo }: { topicos: Topico[]; campo: React.RefObject<HTMLInputElement | null> }) {
  const [consulta, setConsulta] = useState('');
  const telefone = useTelefone();
  const [ativo, setAtivo] = useState(0);
  const [aberta, setAberta] = useState(false);
  const achados = useMemo<Achado[]>(() => buscar(topicos, consulta), [topicos, consulta]);
  const ir = (a: Achado) => {
    irPara(a.topico, a.secao);
    setConsulta('');
    setAberta(false);
    campo.current?.blur();
  };
  const mostrar = aberta && consulta.trim().length > 0;
  return (
    <div className="ap-busca">
      <Search size={15} aria-hidden className="ap-busca-lupa" />
      <input
        ref={campo}
        type="search"
        value={consulta}
        placeholder={telefone ? 'Procurar' : 'Procurar: classe, para, herança, E3007...'}
        aria-label="Procurar no Aprender"
        aria-expanded={mostrar}
        aria-controls="ap-achados"
        aria-activedescendant={mostrar && achados[ativo] ? `ap-achado-${ativo}` : undefined}
        role="combobox"
        onFocus={() => setAberta(true)}
        onBlur={() => setTimeout(() => setAberta(false), 120)}
        onChange={(e) => {
          setConsulta(e.target.value);
          setAtivo(0);
          setAberta(true);
        }}
        onKeyDown={(e) => {
          if (e.key === 'ArrowDown') {
            e.preventDefault();
            setAtivo((a) => Math.min(achados.length - 1, a + 1));
          } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            setAtivo((a) => Math.max(0, a - 1));
          } else if (e.key === 'Enter' && achados[ativo]) {
            e.preventDefault();
            ir(achados[ativo]);
          } else if (e.key === 'Escape') {
            e.stopPropagation();
            if (consulta) setConsulta('');
            else campo.current?.blur();
          }
        }}
      />
      <kbd className="ap-busca-tecla" aria-hidden>/</kbd>
      <AnimatePresence>
        {mostrar && (
          <motion.div
            className="ap-achados"
            id="ap-achados"
            role="listbox"
            initial={{ opacity: 0, y: -4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.14 }}
          >
            {achados.length === 0 ? (
              <p className="ap-achados-vazio"><MascoteAqui lado={76} gesto="confuso" />Nenhum resultado para "{consulta.trim()}". Tente outra palavra ou o código do erro.</p>
            ) : (
              achados.map((a, i) => (
                <button
                  key={`${a.topico}${a.secao}`}
                  id={`ap-achado-${i}`}
                  type="button"
                  role="option"
                  aria-selected={i === ativo}
                  className="ap-achado"
                  onMouseEnter={() => setAtivo(i)}
                  onMouseDown={(e) => e.preventDefault()}
                  onClick={() => ir(a)}
                >
                  <span className="ap-achado-titulo">{a.rotulo}</span>
                  <span className="ap-achado-contexto">
                    <Marcado texto={a.contexto} termo={consulta} />
                  </span>
                </button>
              ))
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

// ----- índice ----------------------------------------------------------------------------------

function Indice({ pagina, livro, aoAbrirLivro }: { pagina: string; livro: Topico[] | null; aoAbrirLivro: () => void }) {
  const grupos = useMemo(() => partes(TOPICOS), []);
  const [livroAberto, setLivroAberto] = useState(pagina.startsWith('livro/'));
  useEffect(() => {
    if (pagina.startsWith('livro/')) setLivroAberto(true);
  }, [pagina]);
  const item = (t: Topico) => (
    <li key={t.id}>
      <button type="button" className="ap-indice-item" aria-current={t.id === pagina ? 'page' : undefined} onClick={() => irPara(t.id)}>
        {t.titulo}
      </button>
    </li>
  );
  return (
    <nav className="ap-indice" aria-label="Tópicos">
      <button type="button" className="ap-indice-item ap-indice-inicio" aria-current={pagina === '' ? 'page' : undefined} onClick={() => irPara('')}>
        Início
      </button>
      <button type="button" className="ap-indice-item" aria-current={pagina === 'exercicios' ? 'page' : undefined} onClick={() => irPara('exercicios')}>
        Exercícios
      </button>
      {grupos.map((g) => (
        <section key={g.parte}>
          <h2 className="ap-grupo">{g.parte}</h2>
          <ul>{g.topicos.map(item)}</ul>
        </section>
      ))}
      <section>
        <button
          type="button"
          className="ap-grupo ap-grupo-livro"
          aria-expanded={livroAberto}
          onClick={() => {
            setLivroAberto(!livroAberto);
            aoAbrirLivro();
          }}
        >
          <ChevronRight size={13} aria-hidden className="ap-seta-livro" />
          Livro completo
        </button>
        {livroAberto && (livro ? partes(livro).map((g) => (
          <Fragment key={g.parte}>
            {g.parte !== 'Livro' && <h3 className="ap-subgrupo">Apêndices</h3>}
            <ul>{g.topicos.map(item)}</ul>
          </Fragment>
        )) : <p className="ap-indice-nota">Carregando os capítulos...</p>)}
      </section>
    </nav>
  );
}

// ----- páginas ---------------------------------------------------------------------------------

function Inicio({ aoAbrirLivro }: { aoAbrirLivro: () => void }) {
  const grupos = useMemo(() => partes(TOPICOS), []);
  const programas = useMemo(() => TOPICOS.reduce((n, t) => n + t.blocos.filter((b) => b.tipo === 'trecho').length, 0), []);
  return (
    <article className="ap-artigo ap-inicio">
      <div className="ap-inicio-topo">
      <div>
      <h1>
        Aprender <Logo />
      </h1>
      <p className="ap-lead">
        {TOPICOS.length} tópicos curtos, do primeiro <code className="ap-cod">escreva</code> até classes, árvores e testes. Os {programas} programas de exemplo rodam aqui na página, e você pode abrir qualquer um no editor para mudar.
      </p>
      </div>
      <MascoteAqui lado={132} gesto="cumprimenta" comNome />
      </div>
      <div className="ap-sumario">
        {grupos.map((g) => (
          <section key={g.parte} className="ap-sumario-parte">
            <h2>{g.parte}</h2>
            <ol>
              {g.topicos.map((t) => (
                <li key={t.id}>
                  <button type="button" onClick={() => irPara(t.id)}>
                    <span className="ap-sumario-titulo">{t.titulo}</span>
                    <span className="ap-sumario-resumo">{t.resumo}</span>
                  </button>
                </li>
              ))}
            </ol>
          </section>
        ))}
      </div>
      <p className="ap-rodape-inicio">
        <BookOpen size={15} aria-hidden />
        O livro explica tudo com mais detalhes e tem exercícios. São 29 capítulos e 8 apêndices.
        <button type="button" className="ap-link" onClick={() => { aoAbrirLivro(); irPara('livro/01-variaveis'); }}>
          Abrir o livro no capítulo 1
        </button>
        <button type="button" className="ap-link" onClick={() => irPara('exercicios')}>
          Ver os exercícios
        </button>
      </p>
    </article>
  );
}

function Artigo({ topico, lista, livro }: { topico: Topico; lista: Topico[]; livro: Topico[] | null }) {
  const i = lista.findIndex((t) => t.id === topico.id);
  const anterior = i > 0 ? lista[i - 1] : null;
  const proximo = i >= 0 && i < lista.length - 1 ? lista[i + 1] : null;
  const capitulo = topico.livro ? livro?.find((c) => c.id === `livro/${topico.livro}`) : null;
  const numero = topico.livro.match(/^(\d+)/)?.[1];
  return (
    <article className="ap-artigo">
      <p className="ap-parte">{topico.parte}</p>
      <h1>{topico.titulo}</h1>
      {topico.resumo && <p className="ap-lead">{topico.resumo}</p>}
      <Blocos topico={topico} />
      {/^livro\/\d/.test(topico.id) && <ExerciciosDoCapitulo livro={topico.id.slice('livro/'.length)} />}
      {topico.livro && (
        <p className="ap-no-livro">
          <BookOpen size={15} aria-hidden />
          Mais detalhes e exercícios no capítulo {numero ? Number(numero) : topico.livro} do livro{capitulo ? `, ${capitulo.titulo.replace(/^\d+\.\s*/, '')}` : ''}.
          <button type="button" className="ap-link" onClick={() => irPara(`livro/${topico.livro}`)}>
            Abrir o capítulo
          </button>
          <button type="button" className="ap-link" onClick={() => irPara('exercicios')}>
            Ver os exercícios
          </button>
        </p>
      )}
      <div className="ap-fim">
        <MascoteAqui lado={104} gesto="orgulhoso" vez={topico.id} />
        <p>
          <strong>{/^livro\/\d/.test(topico.id) ? 'Fim do capítulo' : 'Fim do tópico'}</strong>
          {proximo ? `Depois vem ${proximo.titulo.replace(/^\d+\.\s*/, '')}.` : 'Era o último.'}
        </p>
      </div>
      <nav className="ap-vizinhos" aria-label="Tópico anterior e próximo">
        {anterior ? (
          <button type="button" className="ap-vizinho" onClick={() => irPara(anterior.id)}>
            <span className="ap-vizinho-rotulo">
              <ArrowLeft size={14} aria-hidden /> Anterior
            </span>
            <span className="ap-vizinho-titulo">{anterior.titulo}</span>
          </button>
        ) : (
          <span />
        )}
        {proximo && (
          <button type="button" className="ap-vizinho ap-vizinho-prox" onClick={() => irPara(proximo.id)}>
            <span className="ap-vizinho-rotulo">
              Próximo <ArrowRight size={14} aria-hidden />
            </span>
            <span className="ap-vizinho-titulo">{proximo.titulo}</span>
          </button>
        )}
      </nav>
    </article>
  );
}

function NestaPagina({ topico, rolagem }: { topico: Topico; rolagem: React.RefObject<HTMLElement | null> }) {
  const [atual, setAtual] = useState('');
  useEffect(() => {
    const raiz = rolagem.current;
    if (!raiz || typeof IntersectionObserver === 'undefined') return;
    const titulos = [...raiz.querySelectorAll<HTMLElement>('h2[data-secao]')];
    const vistos = new Map<string, boolean>();
    const o = new IntersectionObserver(
      (es) => {
        for (const e of es) vistos.set((e.target as HTMLElement).dataset.secao!, e.isIntersecting);
        const primeiro = titulos.find((t) => vistos.get(t.dataset.secao!));
        if (primeiro) setAtual(primeiro.dataset.secao!);
      },
      { root: raiz, rootMargin: '0px 0px -60% 0px' },
    );
    titulos.forEach((t) => o.observe(t));
    return () => o.disconnect();
  }, [topico, rolagem]);
  if (topico.secoes.length < 2) return <aside className="ap-nesta" />;
  return (
    <aside className="ap-nesta" aria-label="Nesta página">
      <p className="ap-nesta-titulo">Nesta página</p>
      <ul>
        {topico.secoes.map((s) => (
          <li key={s.id}>
            <button type="button" aria-current={s.id === atual ? 'location' : undefined} onClick={() => irPara(topico.id, s.id)}>
              <Texto s={s.texto} />
            </button>
          </li>
        ))}
      </ul>
    </aside>
  );
}

// ----- a camada --------------------------------------------------------------------------------

export default function Aprender() {
  const pagina = useAprender((s) => s.pagina);
  const secao = useAprender((s) => s.secao);
  const pedido = useAprender((s) => s.pedido);
  const [livro, setLivro] = useState<Topico[] | null>(null);
  const rolagem = useRef<HTMLElement>(null);
  const campo = useRef<HTMLInputElement>(null);
  const camada = useRef<HTMLDivElement>(null);

  const abrirLivro = () => {
    if (!livro) carregarLivro().then(setLivro, () => setLivro([]));
  };
  useEffect(() => {
    if (pagina.startsWith('livro/') || TOPICOS.some((t) => t.id === pagina && t.livro)) abrirLivro();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pagina]);

  const doLivro = pagina.startsWith('livro/');
  const topico = doLivro ? livro?.find((t) => t.id === pagina) : TOPICOS.find((t) => t.id === pagina);
  const lista = doLivro ? livro ?? [] : TOPICOS;
  const buscaveis = useMemo(() => (livro ? [...TOPICOS, ...livro] : TOPICOS), [livro]);

  // rola até a seção pedida, ou ao topo quando a página muda
  useEffect(() => {
    const raiz = rolagem.current;
    if (!raiz) return;
    const alvo = secao ? document.getElementById(`ap-${secao}`) : null;
    requestAnimationFrame(() => {
      if (alvo) alvo.scrollIntoView({ block: 'start' });
      else raiz.scrollTop = 0;
    });
  }, [pagina, secao, pedido, topico]);

  useEffect(() => {
    camada.current?.focus();
    const aoTeclar = (e: KeyboardEvent) => {
      const alvo = e.target as HTMLElement | null;
      const emCampo = !!alvo?.closest?.('input, textarea, [contenteditable="true"]');
      if (e.key === '/' && !emCampo && !e.ctrlKey && !e.metaKey) {
        e.preventDefault();
        campo.current?.focus();
        return;
      }
      if (e.key === 'Escape' && !emCampo && !document.querySelector('[role="dialog"]:not(.aprender)')) {
        e.preventDefault();
        fecharAprender();
      }
    };
    window.addEventListener('keydown', aoTeclar);
    return () => window.removeEventListener('keydown', aoTeclar);
  }, []);

  return (
    <motion.div
      ref={camada}
      className="aprender"
      role="dialog"
      aria-modal="true"
      aria-label="Aprender Gandr"
      tabIndex={-1}
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: 10 }}
      transition={{ duration: 0.24, ease: [0.22, 1, 0.36, 1] }}
    >
      <header className="ap-topo">
        <button type="button" className="ap-marca" onClick={() => irPara('')} aria-label="Início do Aprender">
          <Logo />
          <span className="ap-marca-nome">Aprender</span>
        </button>
        <Busca topicos={buscaveis} campo={campo} />
        <Botao variante="fantasma" icone={<ArrowLeft size={15} />} onClick={fecharAprender} className="ap-voltar">
          Voltar ao editor
          <kbd>Esc</kbd>
        </Botao>
      </header>
      <div className="ap-corpo">
        <Indice pagina={pagina} livro={livro} aoAbrirLivro={abrirLivro} />
        <main className="ap-rolagem" ref={rolagem}>
          <AnimatePresence mode="wait" initial={false}>
            <motion.div key={pagina} className="ap-pagina" initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }}>
              {pagina === '' ? (
                <Inicio aoAbrirLivro={abrirLivro} />
              ) : pagina === 'exercicios' ? (
                <PaginaExercicios />
              ) : topico ? (
                <div className="ap-com-nesta">
                  <Artigo topico={topico} lista={lista} livro={livro} />
                  <NestaPagina topico={topico} rolagem={rolagem} />
                </div>
              ) : doLivro && !livro ? (
                <p className="ap-carregando">Carregando o capítulo...</p>
              ) : (
                <Inicio aoAbrirLivro={abrirLivro} />
              )}
            </motion.div>
          </AnimatePresence>
        </main>
      </div>
    </motion.div>
  );
}
